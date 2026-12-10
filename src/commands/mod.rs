// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One module per command: build the request, call the client, hand the answer to the output.

mod auth;
mod completions;
mod contacts;
mod keep_in_touch;
mod knowledge;
mod life_events;
mod profiles;
mod relationships;
mod reminders;
mod vaults;

use serde::Serialize;
use serde_json::Value;

use crate::api::{self, LARGEST_PAGE, Paging, has_more_pages};
use crate::cli::{Arguments, Command, Context, Environment};
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

/// Runs the command the arguments name.
pub(crate) fn run(
    arguments: Arguments,
    environment: Environment,
    output: &mut Output,
) -> Result<(), Error> {
    if let Command::Completions { shell } = arguments.command {
        return completions::run(shell, output);
    }
    let context = Context::load(arguments.global, environment)?;

    match arguments.command {
        Command::Auth(command) => auth::run(command, context, output),
        Command::Profiles(command) => profiles::run(command, context, output),
        Command::Vaults(command) => vaults::run(command, context, output),
        Command::Contacts(command) => contacts::run(command, &context, output),
        Command::Relationships(command) => relationships::run(command, &context, output),
        Command::Knowledge(command) => knowledge::run(command, &context, output),
        Command::LifeEvents(command) => life_events::run(command, &context, output),
        Command::Reminders(command) => reminders::run(command, &context, output),
        Command::KeepInTouch(command) => keep_in_touch::run(command, &context, output),
        Command::Completions { shell } => completions::run(shell, output),
    }
}

/// Runs the network part of a command, ending it with exit code 130 on Ctrl+C.
pub(crate) fn block_on<T>(work: impl Future<Output = Result<T, Error>>) -> Result<T, Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Error::Runtime)?;

    runtime.block_on(async {
        tokio::select! {
            result = work => result,
            _ = tokio::signal::ctrl_c() => Err(Error::Interrupted),
        }
    })
}

/// Prints a paged list: one page as the API answered it, or every page with `--all`, as they arrive.
pub(crate) async fn list(
    output: &mut Output,
    paging: Paging,
    columns: &[Column],
    mut fetch: impl AsyncFnMut(u32, Option<u32>) -> Result<Value, api::Error>,
) -> Result<(), Error> {
    let json = output.mode().json;
    let mut page = paging.page.unwrap_or(1);

    if !paging.all {
        let body = fetch(page, paging.limit).await?;
        return print_records(output, &body, columns);
    }

    let limit = paging.limit.or(Some(LARGEST_PAGE));
    let mut printed = 0;
    if json {
        output.begin_array()?;
    }
    loop {
        let body = fetch(page, limit).await?;
        let records = records(&body);
        for record in records {
            if json {
                output.array_item(record)?;
            }
        }
        if !json {
            output.table(records, columns, printed == 0)?;
        }
        printed += records.len();
        output.flush()?;

        if !has_more_pages(&body, page) {
            break;
        }
        page += 1;
    }
    if json {
        output.end_array()?;
    } else if printed == 0 {
        output.confirm(messages::NOTHING_FOUND);
    }

    Ok(())
}

/// Prints one list answer: as the API answered with `--json`, otherwise as a table.
pub(crate) fn print_records(
    output: &mut Output,
    body: &Value,
    columns: &[Column],
) -> Result<(), Error> {
    if output.mode().json {
        return Ok(output.document(body)?);
    }
    let records = records(body);
    if records.is_empty() {
        output.confirm(messages::NOTHING_FOUND);
    }

    Ok(output.table(records, columns, true)?)
}

/// Prints the record an answer holds: as the API answered with `--json`, otherwise one labelled
/// value per line, then the confirmation, if any.
pub(crate) fn print_record(
    output: &mut Output,
    body: Value,
    columns: &[Column],
    confirmation: Option<&str>,
) -> Result<(), Error> {
    let record = without_lone_data(body);
    if output.mode().json {
        return Ok(output.document(&record)?);
    }
    output.record(&record, columns)?;
    output.flush()?;
    if let Some(confirmation) = confirmation {
        output.confirm(confirmation);
    }

    Ok(())
}

/// The JSON body of a request the flags describe.
fn request_body(request: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(request).unwrap_or_default()
}

/// The records of a list answer.
fn records(body: &Value) -> &[Value] {
    body.get("data")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
