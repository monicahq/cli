// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A mock Monica, an empty configuration directory, and the `monica` command pointed at both.

#![expect(
    dead_code,
    reason = "each test file uses some of these helpers, never all"
)]

use std::path::Path;

use assert_cmd::Command;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The key every test signs in with; it must appear in no output.
pub(crate) const CANARY: &str = "sk-canary-dunder-mifflin";

/// The variables the CLI reads, removed so the developer's own never reach a test.
const VARIABLES: [&str; 7] = [
    "MONICA_URL",
    "MONICA_API_KEY",
    "MONICA_PROFILE",
    "MONICA_VAULT",
    "MONICA_CONFIG_DIR",
    "NO_COLOR",
    "COLUMNS",
];

/// A mock Monica and a configuration directory of its own.
pub(crate) struct Monica {
    pub(crate) server: MockServer,
    pub(crate) directory: tempfile::TempDir,
}

impl Monica {
    pub(crate) async fn start() -> Self {
        Self {
            server: MockServer::start().await,
            directory: tempfile::tempdir().unwrap(),
        }
    }

    /// Answers `GET /api/v1/{route}` with a fixture of `tests/fixtures`, to the canary key only.
    pub(crate) async fn answers(&self, route: &str, fixture: &str) {
        let body = self::fixture(fixture);
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
            .mount(&self.server)
            .await;
    }

    /// Answers `{verb} /api/v1/{route}` with `status` and a fixture, or no body, to the canary key
    /// only, and fails the test unless it is called exactly `times` times.
    pub(crate) async fn accepts(
        &self,
        verb: &str,
        route: &str,
        status: u16,
        fixture: Option<&str>,
        times: u64,
    ) {
        let mut answer = ResponseTemplate::new(status);
        if let Some(fixture) = fixture {
            answer = answer.set_body_raw(self::fixture(fixture), "application/json");
        }
        Mock::given(method(verb))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(answer)
            .expect(times)
            .mount(&self.server)
            .await;
    }

    /// Answers `{verb} /api/v1/{route}` with `status` and a fixture, or no body, to the canary key
    /// only, however often it is called.
    pub(crate) async fn serves(&self, verb: &str, route: &str, status: u16, fixture: Option<&str>) {
        let mut answer = ResponseTemplate::new(status);
        if let Some(fixture) = fixture {
            answer = answer.set_body_raw(self::fixture(fixture), "application/json");
        }
        Mock::given(method(verb))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(answer)
            .mount(&self.server)
            .await;
    }

    /// Answers every request of [`EVERY_COMMAND`] as Monica does, and writes the two profiles
    /// `profiles switch` needs.
    pub(crate) async fn serves_every_command(&self) {
        for (verb, route, status, fixture) in EVERY_ROUTE {
            self.serves(verb, route, status, fixture).await;
        }
        self.configure(PROFILES);
    }

    /// Answers every request with `status` and a body Monica could send with it.
    pub(crate) async fn fails_with(&self, status: u16) {
        let mut answer = ResponseTemplate::new(status);
        if status == 422 {
            answer = answer.set_body_raw(fixture("validation-error.json"), "application/json");
        }
        Mock::given(wiremock::matchers::any())
            .respond_with(answer)
            .mount(&self.server)
            .await;
        self.configure(PROFILES);
    }

    /// Every file the command left in the configuration directory, with its content.
    pub(crate) fn configuration_files(&self) -> Vec<(std::path::PathBuf, Vec<u8>)> {
        let mut files = Vec::new();
        let mut directories = vec![self.directory.path().to_path_buf()];
        while let Some(directory) = directories.pop() {
            for entry in std::fs::read_dir(&directory).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_dir() {
                    directories.push(entry.path());
                } else {
                    files.push((entry.path(), std::fs::read(entry.path()).unwrap()));
                }
            }
        }

        files
    }

    /// The process of one command of [`EVERY_COMMAND`], with its document on stdin when it reads
    /// one, and `extra` arguments after its own.
    pub(crate) fn run(&self, invocation: &Invocation, extra: &[&str]) -> std::process::Output {
        let mut command = self.command();
        command
            .args(invocation.args)
            .args(["--vault", "dunder-mifflin"])
            .args(extra)
            .write_stdin(invocation.stdin.unwrap_or(""));

        command.output().unwrap()
    }

    /// The body of the first request Monica received, empty when it received none.
    pub(crate) async fn received_body(&self) -> Vec<u8> {
        self.server
            .received_requests()
            .await
            .unwrap_or_default()
            .into_iter()
            .next()
            .map(|request| request.body)
            .unwrap_or_default()
    }

    /// The query of the first request Monica received, as `key=value` pairs in order.
    pub(crate) async fn received_query(&self) -> Vec<(String, String)> {
        self.server
            .received_requests()
            .await
            .unwrap_or_default()
            .into_iter()
            .next()
            .map(|request| request.url.query_pairs().into_owned().collect())
            .unwrap_or_default()
    }

    /// The process, with the canary key, this instance and this directory. The rest of the
    /// environment stays: Windows needs it to open a socket, and coverage to record the run.
    pub(crate) fn process(&self) -> std::process::Command {
        let mut process = std::process::Command::new(env!("CARGO_BIN_EXE_monica"));
        for variable in VARIABLES {
            process.env_remove(variable);
        }
        process
            .env("MONICA_URL", self.server.uri())
            .env("MONICA_API_KEY", CANARY)
            .env("MONICA_CONFIG_DIR", self.directory.path());

        process
    }

    /// [`Self::process`], ready for assertions.
    pub(crate) fn command(&self) -> Command {
        Command::from_std(self.process())
    }

    /// Writes a configuration file, as `monica` itself would.
    pub(crate) fn configure(&self, toml: &str) {
        std::fs::write(self.directory.path().join("config.toml"), toml).unwrap();
    }

    /// The configuration file the command left behind, empty when there is none.
    pub(crate) fn configuration(&self) -> String {
        std::fs::read_to_string(self.directory.path().join("config.toml")).unwrap_or_default()
    }
}

const PROFILES: &str = "active_profile = \"work\"\n\n[profiles.work]\nurl = \"https://monica.dundermifflin.com\"\n\n[profiles.home]\nurl = \"https://my.monicahq.com\"\n";

const PAM: &str = "vaults/dunder-mifflin/contacts/pam-beesly";
const NOTE: &str = "7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92";
const RELATIONSHIP: &str = "7c1e9a42-5b3d-4f60-a8e2-0d94b6c3f185";
const PARTNER: &str = "b52f0d7e-1c84-4a39-9e6b-3f7a20c5d816";
const MEAL: &str = "b2f4d6a8-1c3e-4a5b-8d7f-0e9c2b4a6d81";
const LUNCH: &str = "7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857";
const REMINDER: &str = "4e7b2c90-3d15-4a86-9f21-8b0c6e5d7a13";

/// What [`EVERY_COMMAND`] asks of Monica: verb, route, status and answer.
const EVERY_ROUTE: [(&str, &str, u16, Option<&str>); 32] = [
    ("GET", "me", 200, Some("me.json")),
    ("GET", "vaults", 200, Some("vaults.json")),
    ("GET", "vaults/dunder-mifflin", 200, Some("vault.json")),
    (
        "GET",
        "vaults/dunder-mifflin/contacts",
        200,
        Some("contacts.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/contacts",
        201,
        Some("contact.json"),
    ),
    ("GET", PAM, 200, Some("contact.json")),
    (
        "PUT",
        "vaults/dunder-mifflin/contacts/pam-beesly/name",
        200,
        Some("contact.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/contacts/pam-beesly/pages",
        200,
        Some("contact-pages.json"),
    ),
    (
        "PUT",
        "vaults/dunder-mifflin/contacts/pam-beesly/sections/31",
        200,
        Some("contact.json"),
    ),
    (
        "GET",
        "relationship-types",
        200,
        Some("relationship-types.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/contacts/pam-beesly/relationships",
        200,
        Some("relationships.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/contacts/pam-beesly/relationships",
        201,
        Some("relationship.json"),
    ),
    (
        "DELETE",
        "vaults/dunder-mifflin/contacts/pam-beesly/relationships/7c1e9a42-5b3d-4f60-a8e2-0d94b6c3f185",
        204,
        None,
    ),
    (
        "GET",
        "vaults/dunder-mifflin/knowledge/folders",
        200,
        Some("knowledge-folders.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/knowledge/folders",
        201,
        Some("knowledge-folder.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/knowledge/notes",
        200,
        Some("knowledge-notes.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/knowledge/notes",
        201,
        Some("knowledge-note.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/knowledge/notes/7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92",
        200,
        Some("knowledge-note.json"),
    ),
    (
        "PUT",
        "vaults/dunder-mifflin/knowledge/notes/7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92",
        200,
        Some("knowledge-note.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/knowledge/search",
        200,
        Some("knowledge-search.json"),
    ),
    (
        "GET",
        "life-event-types",
        200,
        Some("life-event-types.json"),
    ),
    (
        "GET",
        "life-event-types/b2f4d6a8-1c3e-4a5b-8d7f-0e9c2b4a6d81/fields",
        200,
        Some("life-event-type-fields.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/life-events",
        200,
        Some("life-events.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/life-events",
        201,
        Some("life-event-created.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/life-events/7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857",
        200,
        Some("life-event.json"),
    ),
    (
        "PUT",
        "vaults/dunder-mifflin/life-events/7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857",
        200,
        Some("life-event.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/reminders",
        200,
        Some("reminders.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/reminder-occurrences",
        200,
        Some("reminder-occurrences.json"),
    ),
    (
        "POST",
        "vaults/dunder-mifflin/contacts/pam-beesly/reminders",
        201,
        Some("reminder.json"),
    ),
    (
        "PUT",
        "vaults/dunder-mifflin/contacts/pam-beesly/reminders/4e7b2c90-3d15-4a86-9f21-8b0c6e5d7a13",
        200,
        Some("reminder.json"),
    ),
    (
        "GET",
        "vaults/dunder-mifflin/keep-in-touch",
        200,
        Some("keep-in-touch.json"),
    ),
    (
        "PUT",
        "vaults/dunder-mifflin/contacts/jim-halpert/rhythm/snooze",
        200,
        Some("rhythm-snoozed.json"),
    ),
];

/// One command of the MVP, as a script would run it.
pub(crate) struct Invocation {
    /// The arguments, without the global options.
    pub(crate) args: &'static [&'static str],
    /// The document the command reads on stdin, if any.
    pub(crate) stdin: Option<&'static str>,
    /// Whether the command prints data on stdout; the others print nothing there.
    pub(crate) prints: bool,
}

const fn prints(args: &'static [&'static str]) -> Invocation {
    Invocation {
        args,
        stdin: None,
        prints: true,
    }
}

/// Every command of the MVP except `auth login` and `auth logout`, which write to the system
/// keychain: their own suite covers them through the refusals that touch nothing.
pub(crate) const EVERY_COMMAND: [Invocation; 39] = [
    prints(&["auth", "status"]),
    prints(&["profiles", "list"]),
    Invocation {
        args: &["profiles", "switch", "home"],
        stdin: None,
        prints: false,
    },
    prints(&["vaults", "list"]),
    prints(&["vaults", "show", "dunder-mifflin"]),
    prints(&["vaults", "use", "dunder-mifflin"]),
    prints(&["contacts", "list"]),
    prints(&["contacts", "search", "Scranton"]),
    prints(&["contacts", "show", "pam-beesly"]),
    prints(&[
        "contacts",
        "create",
        "--first-name",
        "Michael",
        "--last-name",
        "Scott",
    ]),
    prints(&["contacts", "update", "pam-beesly", "--first-name", "Pam"]),
    prints(&["contacts", "pages", "pam-beesly"]),
    Invocation {
        args: &[
            "contacts",
            "sections",
            "update",
            "pam-beesly",
            "31",
            "--input",
            "-",
        ],
        stdin: Some("{\"fields\": {\"118\": \"Pammy\"}}"),
        prints: true,
    },
    prints(&["relationships", "types", "list"]),
    prints(&["relationships", "list", "pam-beesly"]),
    prints(&[
        "relationships",
        "create",
        "--contact",
        "pam-beesly",
        "--related-contact",
        "jim-halpert",
        "--type",
        PARTNER,
    ]),
    Invocation {
        args: &[
            "relationships",
            "delete",
            RELATIONSHIP,
            "--contact",
            "pam-beesly",
            "--yes",
        ],
        stdin: None,
        prints: false,
    },
    prints(&["knowledge", "folders", "list"]),
    prints(&["knowledge", "folders", "create", "--name", "Dundies"]),
    prints(&["knowledge", "notes", "list"]),
    prints(&["knowledge", "notes", "search", "Dundies"]),
    prints(&["knowledge", "notes", "show", NOTE]),
    Invocation {
        args: &[
            "knowledge",
            "notes",
            "create",
            "--title",
            "Dundies",
            "--stdin",
        ],
        stdin: Some("# Dundies\n"),
        prints: true,
    },
    prints(&[
        "knowledge",
        "notes",
        "update",
        NOTE,
        "--title",
        "Dundies 2026",
    ]),
    prints(&["life-events", "types", "list"]),
    prints(&["life-events", "types", "fields", MEAL]),
    prints(&["life-events", "list"]),
    prints(&["life-events", "show", LUNCH]),
    prints(&[
        "life-events",
        "create",
        "--type",
        MEAL,
        "--contact",
        "pam-beesly",
        "--date",
        "2026-12-01",
    ]),
    prints(&["life-events", "update", LUNCH, "--clear-location"]),
    prints(&["reminders", "list"]),
    prints(&["reminders", "list", "--upcoming"]),
    prints(&[
        "reminders",
        "create",
        "--contact",
        "pam-beesly",
        "--name",
        "Call Pam",
        "--starts-on",
        "2026-12-14",
        "--cadence",
        "once",
        "--time",
        "09:00",
    ]),
    prints(&[
        "reminders",
        "update",
        REMINDER,
        "--contact",
        "pam-beesly",
        "--time",
        "10:00",
    ]),
    prints(&["keep-in-touch", "list"]),
    prints(&[
        "keep-in-touch",
        "snooze",
        "jim-halpert",
        "--until",
        "2026-12-14",
    ]),
    prints(&["contacts", "list", "--all"]),
    prints(&["vaults", "list", "--all"]),
    prints(&["reminders", "list", "--all"]),
];

/// The lists of [`EVERY_COMMAND`] that answer `{data, meta}`.
pub(crate) const EVERY_PAGED_LIST: [&[&str]; 9] = [
    &["vaults", "list"],
    &["contacts", "list"],
    &["contacts", "search", "Scranton"],
    &["relationships", "types", "list"],
    &["relationships", "list", "pam-beesly"],
    &["life-events", "types", "list"],
    &["life-events", "list"],
    &["reminders", "list"],
    &["keep-in-touch", "list"],
];

/// A fixture of `tests/fixtures`, a real answer of Monica.
pub(crate) fn fixture(name: &str) -> String {
    std::fs::read_to_string(Path::new("tests/fixtures").join(name)).unwrap()
}

/// Fails when the canary key appears in what the command printed.
pub(crate) fn assert_no_key(output: &std::process::Output) {
    let printed = [output.stdout.as_slice(), output.stderr.as_slice()].concat();

    assert!(
        !String::from_utf8_lossy(&printed).contains(CANARY),
        "the key was printed"
    );
}
