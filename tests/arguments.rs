// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! How the `monica` command answers its arguments before it does anything else.

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

#[test]
fn it_prints_its_name_and_version() {
    let expected = format!("monica {}\n", env!("CARGO_PKG_VERSION"));

    cargo_bin_cmd!("monica")
        .arg("--version")
        .assert()
        .success()
        .stdout(expected)
        .stderr("");
}

#[test]
fn it_prints_the_help_on_request() {
    cargo_bin_cmd!("monica")
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("Command line client for Monica"))
        .stdout(contains("Usage: monica"));
}

#[test]
fn it_prints_the_help_and_fails_without_arguments() {
    cargo_bin_cmd!("monica")
        .assert()
        .code(2)
        .stdout("")
        .stderr(contains("Usage: monica"));
}

#[test]
fn it_refuses_an_unknown_argument_with_the_usage_error_code() {
    cargo_bin_cmd!("monica")
        .arg("--unknown")
        .assert()
        .code(2)
        .stdout("")
        .stderr(contains("unexpected argument '--unknown'"));
}
