use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn failed_sidecar_build_removes_stale_executable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let unique = tempfile::tempdir().unwrap();
    let token = unique.path().file_name().unwrap().to_string_lossy();
    let triple = format!("prologue-{token}-windows-msvc");
    let staged = root
        .join("src-tauri/binaries")
        .join(format!("prologue-cli-{triple}.exe"));
    fs::create_dir_all(staged.parent().unwrap()).unwrap();
    fs::write(&staged, b"stale").unwrap();

    #[cfg(windows)]
    let bash = {
        let git = Command::new("git").arg("--exec-path").output().unwrap();
        assert!(git.status.success());
        Path::new(String::from_utf8(git.stdout).unwrap().trim())
            .join("../../../usr/bin/bash.exe")
    };
    #[cfg(not(windows))]
    let bash = Path::new("bash").to_path_buf();

    let output = Command::new(bash)
        .arg("scripts/build-sidecar.sh")
        .current_dir(&root)
        .env("TAURI_ENV_TARGET_TRIPLE", &triple)
        .output()
        .expect("sidecar build script runs");
    let remains = staged.exists();
    if remains {
        fs::remove_file(&staged).unwrap();
    }

    assert!(!output.status.success());
    assert!(
        !remains,
        "failed build left the stale sidecar in place: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(&triple),
        "Cargo should report the invalid target: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
