//! UBT's compilation database for clangd in Unreal Engine projects.
//!
//! UnrealBuildTool knows the engine include paths, UHT generated directories and target macros that
//! clangd needs to resolve Unreal headers. Its `GenerateClangDatabase` mode writes a
//! `compile_commands.json` for one target. We run it in the background and point clangd at the
//! resulting directory, so the language server sees the project's real C++ model instead of a
//! fallback command.

use super::{detect, project_file};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DATABASE_SUBDIR: &str = "unreal-clangd";
const OUTPUT_FILENAME: &str = "compile_commands.json";
const GENERATE_TIMEOUT: Duration = Duration::from_secs(120);
const TARGET_SUFFIX: &str = ".target.cs";

/// The cache directory clangd reads with `--compile-commands-dir`.
pub fn database_dir_for(build_cache: &Path) -> PathBuf {
    build_cache.join(DATABASE_SUBDIR)
}

/// Whether the root already uses a database the user chose (root `compile_commands.json` or
/// `.clangd` with `CompilationDatabase`). Such a choice takes precedence over the UBT database.
pub fn user_database_chosen(root: &Path) -> bool {
    root.join(OUTPUT_FILENAME).is_file()
        || std::fs::read_to_string(root.join(".clangd")).is_ok_and(|text| text.contains("CompilationDatabase"))
}

/// Whether `dir` holds a non-empty compilation database with real `file` and `command` entries.
pub fn has_usable_database(dir: &Path) -> bool {
    let Some(text) = std::fs::read_to_string(dir.join(OUTPUT_FILENAME)).ok() else { return false };
    let Ok(entries) = serde_json::from_str::<Vec<serde_json::Value>>(&text) else { return false };
    entries.iter().any(|entry| {
        entry.get("file").and_then(serde_json::Value::as_str).is_some_and(|v| !v.is_empty())
            && entry.get("command").and_then(serde_json::Value::as_str).is_some_and(|v| !v.is_empty())
    })
}

/// The Unreal target to ask UBT for. The project's editor target is the useful default for IDE
/// navigation; projects without one fall back to their project target or the first target found.
pub fn target_name(root: &Path) -> Option<String> {
    let project = project_file(root)?;
    let project_name = project.file_stem()?.to_string_lossy().into_owned();
    let source = root.join("Source");
    let mut targets: Vec<String> = std::fs::read_dir(&source)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_ascii_lowercase();
            lower.strip_suffix(TARGET_SUFFIX).map(|_| name[..name.len() - TARGET_SUFFIX.len()].to_owned())
        })
        .collect();
    targets.sort();
    let editor = format!("{project_name}Editor");
    targets
        .iter()
        .find(|target| target.eq_ignore_ascii_case(&editor))
        .or_else(|| targets.iter().find(|target| target.to_ascii_lowercase().ends_with("editor")))
        .or_else(|| targets.iter().find(|target| target.eq_ignore_ascii_case(&project_name)))
        .or_else(|| targets.first())
        .cloned()
}

fn target_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "Win64"
    } else if cfg!(target_os = "macos") {
        "Mac"
    } else {
        "Linux"
    }
}

fn build_tool(engine_root: &Path) -> Option<PathBuf> {
    let folder = engine_root.join("Engine/Binaries/DotNET/UnrealBuildTool");
    let names: &[&str] = if cfg!(target_os = "windows") {
        &["UnrealBuildTool.exe"]
    } else {
        &["UnrealBuildTool", "UnrealBuildTool.exe"]
    };
    names.iter().map(|name| folder.join(name)).find(|path| path.is_file())
}

fn generation_args(project: &Path, target: &str, output_dir: &Path) -> Vec<OsString> {
    let mut args = vec![
        "-Mode=GenerateClangDatabase".into(),
        format!("-Project={}", project.display()).into(),
        target.into(),
        target_platform().into(),
        "Development".into(),
        format!("-OutputDir={}", output_dir.display()).into(),
        format!("-OutputFilename={OUTPUT_FILENAME}").into(),
    ];
    // Windows UE installs usually ship the Visual Studio toolchain, not clang. UBT can still
    // generate the database from the VS compiler; clangd reads the response files in MSVC mode.
    if cfg!(target_os = "windows") {
        args.push("-Compiler=VisualStudio".into());
    }
    args
}

fn run_with_timeout(program: &Path, cwd: &Path, args: &[OsString], timeout: Duration) -> Result<(), String> {
    let mut command = Command::new(program);
    command.current_dir(cwd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    ide_core::process::prepare(&mut command);
    let mut child = command.spawn().map_err(|e| format!("could not start UnrealBuildTool: {e}"))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("UnrealBuildTool exited with {status}")),
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("UnrealBuildTool did not finish within {} seconds", timeout.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => return Err(format!("could not wait for UnrealBuildTool: {error}")),
        }
    }
}

/// Generate (or refresh) UBT's compilation database in `build_cache/unreal-clangd`, returning the
/// directory clangd should read. Blocking: call from a worker thread. Returns `None` when the
/// project is not an Unreal project, no engine/target is available, or generation failed and no
/// usable database was left behind.
pub fn prepare(root: &Path, build_cache: &Path) -> Option<PathBuf> {
    if user_database_chosen(root) {
        return None;
    }
    let info = detect(root)?;
    let engine = info.engine?;
    let project = project_file(root)?;
    let target = target_name(root)?;
    let engine_root = Path::new(&engine.root);
    let tool = build_tool(engine_root)?;
    let output_dir = database_dir_for(build_cache);
    if is_fresh(&output_dir, root) {
        return Some(output_dir);
    }
    if let Err(error) = std::fs::create_dir_all(&output_dir) {
        tracing::warn!(path = %output_dir.display(), %error, "could not create Unreal clangd database directory");
        return None;
    }
    let args = generation_args(&project, &target, &output_dir);
    if let Err(error) = run_with_timeout(&tool, engine_root, &args, GENERATE_TIMEOUT) {
        tracing::warn!(project = %project.display(), target, %error, "Unreal clangd database generation failed");
    }
    has_usable_database(&output_dir).then_some(output_dir)
}

/// A database at least as new as every source file in the project. A fresh cache is reused to
/// avoid running UBT on every project open; any source change asks for a new compile database.
fn is_fresh(dir: &Path, root: &Path) -> bool {
    if !has_usable_database(dir) {
        return false;
    }
    let Some(database_time) = std::fs::metadata(dir.join(OUTPUT_FILENAME)).and_then(|meta| meta.modified()).ok() else {
        return false;
    };
    let newest = newest_input(root);
    newest.is_none_or(|time| database_time >= time)
}

fn newest_input(root: &Path) -> Option<std::time::SystemTime> {
    let mut newest: Option<std::time::SystemTime> = None;
    let mut consider = |path: &Path| {
        if let Ok(time) = std::fs::metadata(path).and_then(|meta| meta.modified())
            && newest.is_none_or(|current| time > current)
        {
            newest = Some(time);
        }
    };
    if let Some(project) = project_file(root) {
        consider(&project);
    }
    // UHT-generated headers and module definitions are inputs to clangd too; a regenerated
    // generated.h can change declarations without touching a hand-written source file.
    let source = root.join("Source");
    let generated = root.join("Intermediate/Build/Win64/UnrealEditor/Inc");
    let mut pending = vec![source, generated];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                pending.push(path);
            } else if path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
                matches!(ext.to_ascii_lowercase().as_str(), "cpp" | "cc" | "cxx" | "c" | "h" | "hh" | "hpp" | "hxx")
            }) {
                consider(&path);
            }
        }
    }
    newest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn picks_the_project_editor_target_first() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        write(&root.join("Game.uproject"), "{}");
        write(&root.join("Source/Game.Target.cs"), "");
        write(&root.join("Source/GameEditor.Target.cs"), "");
        write(&root.join("Source/OtherEditor.Target.cs"), "");
        assert_eq!(target_name(root).as_deref(), Some("GameEditor"));
    }

    #[test]
    fn falls_back_to_the_project_target() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        write(&root.join("Game.uproject"), "{}");
        write(&root.join("Source/Game.Target.cs"), "");
        write(&root.join("Source/Other.Target.cs"), "");
        assert_eq!(target_name(root).as_deref(), Some("Game"));
    }

    #[test]
    fn recognizes_a_non_empty_compilation_database() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(&dir.join(OUTPUT_FILENAME), "[]");
        assert!(!has_usable_database(dir));
        write(&dir.join(OUTPUT_FILENAME), r#"[{"file":"F:/Game/Source/Game/Game.cpp","command":"cl.exe @Game.rsp"}]"#);
        assert!(has_usable_database(dir));
    }

    #[test]
    fn arguments_use_the_official_ubt_mode() {
        let args =
            generation_args(Path::new("/project/Game.uproject"), "GameEditor", Path::new("/cache/unreal-clangd"));
        let strings: Vec<String> = args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert!(strings.contains(&"-Mode=GenerateClangDatabase".to_owned()));
        assert!(strings.iter().any(|arg| arg == "-Project=/project/Game.uproject"));
        assert!(strings.iter().any(|arg| arg == "GameEditor"));
        assert!(strings.iter().any(|arg| arg == "-OutputFilename=compile_commands.json"));
        assert_eq!(strings.iter().any(|arg| arg == "-Compiler=VisualStudio"), cfg!(target_os = "windows"));
    }

    #[test]
    fn the_database_lives_in_the_projects_build_cache() {
        assert_eq!(
            database_dir_for(Path::new("cache/project/build")),
            PathBuf::from("cache/project/build/unreal-clangd")
        );
    }

    #[test]
    fn a_database_older_than_a_source_file_is_refreshed() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("project");
        let cache = temp.path().join("cache");
        write(&root.join("Game.uproject"), "{}");
        write(&root.join("Source/Game/Game.cpp"), "int main() { return 0; }\n");
        write(
            &cache.join(OUTPUT_FILENAME),
            r#"[{"file":"F:/Game/Source/Game/Game.cpp","command":"cl.exe @Game.rsp"}]"#,
        );
        let database = cache.join(OUTPUT_FILENAME);
        let old = std::time::SystemTime::now() - Duration::from_secs(3600);
        let _ = std::fs::File::options().write(true).open(&database).and_then(|file| file.set_modified(old));
        assert!(!is_fresh(&cache, &root));
        let newer = std::time::SystemTime::now() + Duration::from_secs(3600);
        let _ = std::fs::File::options().write(true).open(&database).and_then(|file| file.set_modified(newer));
        assert!(is_fresh(&cache, &root));
    }
}
