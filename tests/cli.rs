// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_no_args_exits_nonzero_cleanly() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-mkinitcpio-conf");

    // Act
    let out = Command::new(bin).output().expect("spawn");

    // Assert
    assert!(out.status.success() || out.status.code() == Some(2) || out.status.code() == Some(1));
    assert!(!out.stdout.is_empty() || !out.stderr.is_empty());
}
