// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica completions`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::Monica;

#[tokio::test]
async fn it_writes_a_script_naming_every_group_for_each_shell() {
    let monica = Monica::start().await;

    for shell in ["bash", "zsh", "fish"] {
        let output = monica
            .command()
            .args(["completions", shell])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(0), "{shell}");
        let script = String::from_utf8(output.stdout).unwrap();
        for group in ["contacts", "life-events", "keep-in-touch", "completions"] {
            assert!(script.contains(group), "the {shell} script misses {group}");
        }
        assert_eq!(String::from_utf8_lossy(&output.stderr), "", "{shell}");
    }
}

#[tokio::test]
async fn it_reads_no_configuration_and_asks_monica_nothing() {
    let monica = Monica::start().await;
    monica.configure("active_profile = [");

    let output = monica
        .command()
        .args(["completions", "zsh"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(monica.server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn it_refuses_a_shell_it_does_not_support() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .args(["completions", "powershell"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("bash, zsh, fish"));
}
