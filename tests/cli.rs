// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_validates_and_matches_cron_expressions() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-cron");

    // Act
    let ok = Command::new(bin)
        .args(["validate", "*/15 8-17 * * 1-5"])
        .output()
        .expect("validate ok");
    let shortcut = Command::new(bin)
        .args(["validate", "@daily"])
        .output()
        .expect("validate shortcut");
    let bad = Command::new(bin)
        .args(["validate", "99 * * * *"])
        .output()
        .expect("validate bad");
    let hit = Command::new(bin)
        .args(["match", "*/15 9 * * 7", "30", "9", "1", "6", "0"])
        .output()
        .expect("match hit");
    let miss = Command::new(bin)
        .args(["match", "0 0 * * *", "5", "0", "1", "6", "0"])
        .output()
        .expect("match miss");

    // Assert
    assert!(ok.status.success());
    assert!(shortcut.status.success());
    assert!(!bad.status.success());
    assert!(hit.status.success(), "Sunday 7 should match 0");
    assert!(!miss.status.success());
}

#[test]
fn cli_parses_crontab_file_and_fails_on_invalid_line() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-cron");
    let dir = std::env::temp_dir().join(format!(
        "sigmaos-cron-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let good_file = dir.join("good.cron");
    let bad_file = dir.join("bad.cron");
    std::fs::write(
        &good_file,
        "# header\nSHELL=/bin/sh\n@daily /usr/bin/sigma-backup\n0 4 * * * /usr/bin/sigma-clean\n",
    )
    .unwrap();
    std::fs::write(&bad_file, "61 0 * * * /bin/true\n").unwrap();

    // Act
    let good = Command::new(bin)
        .args(["parse", good_file.to_str().unwrap()])
        .output()
        .expect("parse good");
    let bad = Command::new(bin)
        .args(["parse", bad_file.to_str().unwrap()])
        .output()
        .expect("parse bad");

    // Assert
    assert!(
        good.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&good.stderr)
    );
    assert!(String::from_utf8_lossy(&good.stdout).contains("/usr/bin/sigma-backup"));
    assert!(!bad.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}
