// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge`.

use std::path::PathBuf;

use clap::{Args, Subcommand};

/// Folders and Markdown notes of a vault.
#[derive(Debug, Subcommand)]
pub(crate) enum KnowledgeCommand {
    /// List and create the folders notes are kept in
    #[command(subcommand)]
    Folders(FoldersCommand),
    /// List, search, read, create and update notes
    #[command(subcommand)]
    Notes(NotesCommand),
}

/// `monica knowledge folders`.
#[derive(Debug, Subcommand)]
pub(crate) enum FoldersCommand {
    /// List the folders of the vault
    #[command(
        long_about = "List the folders of the vault, with how many notes and lists each holds.\n\n\
        Example:\n  monica knowledge folders list"
    )]
    List,
    /// Create a folder
    #[command(long_about = "Create a folder in the vault.\n\n\
        Example:\n  monica knowledge folders create --name Warehouse")]
    Create {
        /// The name of the folder
        #[arg(long)]
        name: String,
    },
}

/// `monica knowledge notes`.
#[derive(Debug, Subcommand)]
pub(crate) enum NotesCommand {
    /// List the notes of the vault
    #[command(
        long_about = "List the notes of the vault by title, or those of one folder.\n\n\
        Example:\n  monica knowledge notes list --folder 2b7e4c91-0d5a-4f38-9c16-8e3a7f1b5d24"
    )]
    List {
        /// The id of a folder
        #[arg(long, value_name = "ID")]
        folder: Option<String>,
    },
    /// Search the notes and lists of the vault
    #[command(
        long_about = "Search the titles and the text of the notes and lists of the vault.\n\n\
        Example:\n  monica knowledge notes search \"Dundies\""
    )]
    Search {
        /// What to look for, two characters at least
        query: String,
    },
    /// Print the text of a note
    #[command(
        long_about = "Print the Markdown text of a note, exactly as Monica holds it, so it can be \
        saved to a file and sent back. --json prints the whole note.\n\n\
        Example:\n  monica knowledge notes show 7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92 > dundies.md"
    )]
    Show {
        /// The id of the note
        id: String,
    },
    /// Create a note
    #[command(
        long_about = "Create a note. Its text comes from --file or --stdin and is sent byte for \
        byte.\n\n\
        Example:\n  monica knowledge notes create --title \"Dundies speech\" --file dundies.md"
    )]
    Create(NoteOptions),
    /// Change a note
    #[command(
        long_about = "Change the title, the text or the folder of a note. What you do not name \
        is kept.\n\n\
        Example:\n  cat dundies.md | monica knowledge notes update \
        7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92 --stdin"
    )]
    Update {
        /// The id of the note
        id: String,
        /// What to change.
        #[command(flatten)]
        note: NoteOptions,
    },
}

/// The fields of a note.
#[derive(Debug, Args)]
pub(crate) struct NoteOptions {
    /// The id of the folder to keep the note in
    #[arg(long, value_name = "ID")]
    pub(crate) folder: Option<String>,
    /// The title of the note
    #[arg(long)]
    pub(crate) title: Option<String>,
    /// Read the Markdown text from this file
    #[arg(long, value_name = "FILE", conflicts_with = "stdin")]
    pub(crate) file: Option<PathBuf>,
    /// Read the Markdown text from stdin
    #[arg(long)]
    pub(crate) stdin: bool,
}
