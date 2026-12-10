// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every sentence the CLI shows to a person, in one place, so translating it is filling this file.

pub(crate) const NOT_SIGNED_IN: &str =
    "You are not signed in. Run monica auth login, or set MONICA_URL and MONICA_API_KEY.";
pub(crate) const KEY_REFUSED: &str = "The API key was refused. Create a new one in Monica, under Security, then run monica auth login.";
pub(crate) const PERMISSION_DENIED: &str = "This API key is not allowed to do that.";
pub(crate) const NOT_FOUND: &str = "Nothing was found at that address. Check the identifier and the vault, which may belong to another account.";
pub(crate) const VALIDATION_FAILED: &str = "Monica refused the request:";
pub(crate) const RATE_LIMITED: &str =
    "Monica received too many requests from this key. Wait a minute, then try again.";
pub(crate) const BODY_TOO_LARGE: &str =
    "The answer from Monica is larger than 32 MiB, so it was not read.";
pub(crate) const NETWORK_TIMEOUT: &str = "the request took too long";
pub(crate) const NETWORK_CONNECTION: &str = "the connection failed";
pub(crate) const UNREADABLE_ANSWER: &str = "The answer from Monica could not be read as JSON. Check that the URL points at a Monica instance.";
pub(crate) const NO_VAULT: &str =
    "No vault is selected. Pass --vault, set MONICA_VAULT, or run monica vaults use <id>.";
pub(crate) const NO_TERMINAL_FOR_LOGIN: &str = "Signing in needs a terminal to ask for the key. Without one, set MONICA_URL and MONICA_API_KEY instead.";
pub(crate) const KEYCHAIN_UNAVAILABLE: &str = "The keychain of this system cannot be reached, so the key cannot be stored. Set MONICA_API_KEY instead.";
pub(crate) const CONFIGURATION_UNREADABLE: &str = "The configuration file could not be read:";
pub(crate) const CONFIGURATION_UNWRITABLE: &str = "The configuration file could not be written:";
pub(crate) const NO_CONFIGURATION_DIRECTORY: &str =
    "No configuration directory was found for this user. Set MONICA_CONFIG_DIR.";
pub(crate) const PROMPT_CLOUD_OR_SELF_HOSTED: &str = "Where is your Monica?";
pub(crate) const CHOICE_CLOUD: &str = "Monica Cloud (my.monicahq.com)";
pub(crate) const CHOICE_SELF_HOSTED: &str = "Self hosted";
pub(crate) const PROMPT_URL: &str = "Address of your Monica";
pub(crate) const PROMPT_KEY: &str = "API key (it will not be shown)";
pub(crate) const PROMPT_FAILED: &str = "The question could not be asked in this terminal.";
pub(crate) const SIGNED_OUT: &str = "Signed out. The key was removed from this computer and still works in Monica, where you can revoke it.";
pub(crate) const NOTHING_TO_SIGN_OUT: &str = "No key is stored for this profile.";
pub(crate) const RUNTIME_FAILED: &str = "The CLI could not start its network runtime.";
pub(crate) const UNEXPECTED_PANIC: &str = "The CLI stopped because of a bug. Please report it with the command you ran, without its data.";
pub(crate) const LABEL_PROFILE: &str = "Profile";
pub(crate) const LABEL_INSTANCE: &str = "Instance";
pub(crate) const LABEL_VAULT: &str = "Vault";
pub(crate) const LABEL_NAME: &str = "Name";
pub(crate) const LABEL_EMAIL: &str = "Email";
pub(crate) const LABEL_KEY_SOURCE: &str = "Key";
pub(crate) const LABEL_ACTIVE: &str = "Active";
pub(crate) const LABEL_ID: &str = "Id";
pub(crate) const LABEL_DESCRIPTION: &str = "Description";
pub(crate) const LABEL_CONTACTS: &str = "Contacts";
pub(crate) const LABEL_DEFAULT: &str = "Default";
pub(crate) const LABEL_LINK: &str = "Link";
pub(crate) const KEY_FROM_ENVIRONMENT: &str = "from MONICA_API_KEY";
pub(crate) const KEY_FROM_KEYCHAIN: &str = "from the keychain";
pub(crate) const NONE: &str = "none";
pub(crate) const YES: &str = "yes";
pub(crate) const NO: &str = "no";
pub(crate) const NO_PROFILES: &str = "No profile yet. Run monica auth login.";
pub(crate) const NOTHING_FOUND: &str = "Nothing found.";
pub(crate) const NOT_CONFIRMED: &str =
    "This deletes data, so it needs confirmation. Pass --yes to go ahead without a question.";
pub(crate) const DECLINED: &str = "Nothing was deleted.";
pub(crate) const NOTHING_TO_CHANGE: &str =
    "Name at least one field to change, or pass --input with a JSON document.";
pub(crate) const CONTACT_CREATED: &str = "The contact was created.";
pub(crate) const CONTACT_UPDATED: &str = "The contact was updated.";
pub(crate) const RELATIONSHIP_CREATED: &str = "The relationship was created.";
pub(crate) const LABEL_NICKNAME: &str = "Nickname";
pub(crate) const LABEL_FAVOURITE: &str = "Favourite";
pub(crate) const LABEL_TEMPLATE: &str = "Template";
pub(crate) const LABEL_PAGE: &str = "Page";
pub(crate) const LABEL_SECTION: &str = "Section";
pub(crate) const LABEL_SECTION_ID: &str = "Section id";
pub(crate) const LABEL_FIELD: &str = "Field";
pub(crate) const LABEL_FIELD_ID: &str = "Field id";
pub(crate) const LABEL_VALUE: &str = "Value";
pub(crate) const LABEL_TYPE: &str = "Type";
pub(crate) const LABEL_ROLE_A: &str = "Role A";
pub(crate) const LABEL_ROLE_B: &str = "Role B";
pub(crate) const LABEL_CONTACT: &str = "Contact";
pub(crate) const LABEL_CONTACT_A: &str = "Contact A";
pub(crate) const LABEL_CONTACT_B: &str = "Contact B";
pub(crate) const LABEL_STATUS: &str = "Status";
pub(crate) const LABEL_TITLE: &str = "Title";
pub(crate) const LABEL_FOLDER: &str = "Folder";
pub(crate) const LABEL_NOTES: &str = "Notes";
pub(crate) const LABEL_LISTS: &str = "Lists";
pub(crate) const FOLDER_CREATED: &str = "The folder was created.";
pub(crate) const NOTE_CREATED: &str = "The note was created.";
pub(crate) const NOTE_UPDATED: &str = "The note was updated.";
pub(crate) const LIFE_EVENT_CREATED: &str = "The life event was recorded.";
pub(crate) const LIFE_EVENT_UPDATED: &str = "The life event was updated.";
pub(crate) const REMINDER_CREATED: &str = "The reminder was set.";
pub(crate) const REMINDER_UPDATED: &str = "The reminder was updated.";
pub(crate) const CONTACT_SNOOZED: &str = "The keep in touch rhythm was snoozed.";
pub(crate) const LABEL_DATE: &str = "Date";
pub(crate) const LABEL_LOCATION: &str = "Location";
pub(crate) const LABEL_NARRATIVE: &str = "What happened";
pub(crate) const LABEL_KEY: &str = "Key";
pub(crate) const LABEL_LABEL: &str = "Label";
pub(crate) const LABEL_REQUIRED: &str = "Required";
pub(crate) const LABEL_STARTS_ON: &str = "Starts on";
pub(crate) const LABEL_CADENCE: &str = "Cadence";
pub(crate) const LABEL_INTERVAL: &str = "Interval";
pub(crate) const LABEL_TIME: &str = "Time";
pub(crate) const LABEL_TIMEZONE: &str = "Timezone";
pub(crate) const LABEL_NEXT_DATE: &str = "Next date";
pub(crate) const LABEL_SUBJECT: &str = "About";
pub(crate) const LABEL_CATEGORY: &str = "Category";
pub(crate) const LABEL_NEXT_ON: &str = "Next";
pub(crate) const LABEL_SNOOZED_UNTIL: &str = "Snoozed until";

/// The sentence for a server error, naming the request so it can be found in Monica.
pub(crate) fn server_failed(status: u16, request: Option<&str>) -> String {
    match request {
        Some(request) => format!(
            "Monica answered with an error ({status}). The request is {request} in Monica's integration activity."
        ),
        None => format!("Monica answered with an error ({status})."),
    }
}

/// The sentence for a refusal the CLI has no specific wording for.
pub(crate) fn request_refused(status: u16) -> String {
    format!("Monica refused the request ({status}).")
}

/// The sentence for a redirect, which is never followed.
pub(crate) fn redirected(location: &str) -> String {
    format!(
        "Monica answered with a redirect to {location}, which the CLI does not follow. Check the address of the instance."
    )
}

/// The sentence for a request that never got an answer.
pub(crate) fn network_failed(reason: &str) -> String {
    format!("Monica could not be reached: {reason}.")
}

/// The sentence for an instance address that is not accepted.
pub(crate) fn invalid_url(url: &str, reason: &str) -> String {
    format!("The address {url} cannot be used: {reason}.")
}

/// The sentence for a profile name that is not accepted.
pub(crate) fn invalid_profile_name(name: &str) -> String {
    format!(
        "The profile name {name} cannot be used. Use 1 to 32 lowercase letters, digits, - or _."
    )
}

/// The sentence for a profile that does not exist.
pub(crate) fn unknown_profile(name: &str) -> String {
    format!("There is no profile named {name}. Run monica profiles list.")
}

/// The sentence for a configuration path others can write to.
#[cfg(unix)]
pub(crate) fn configuration_too_open(path: &str) -> String {
    format!(
        "{path} can be changed by other users, so it is not read. Run chmod go-w on it, then try again."
    )
}

/// The sentence for a keychain failure.
pub(crate) fn keychain_failed(reason: &str) -> String {
    format!("The keychain refused the operation: {reason}.")
}

/// The sentence confirming a sign in.
pub(crate) fn signed_in(name: &str, instance: &str, profile: &str) -> String {
    format!("Signed in to {instance} as {name}, in the profile {profile}.")
}

/// The sentence confirming the active profile changed.
pub(crate) fn profile_switched(name: &str) -> String {
    format!("The active profile is now {name}.")
}

/// The sentence confirming the default vault changed.
pub(crate) fn vault_selected(name: &str, profile: &str) -> String {
    format!("The vault {name} is now the default of the profile {profile}.")
}

/// The diagnostic line `--verbose` prints for each request.
pub(crate) fn request_trace(
    method: &str,
    path: &str,
    status: u16,
    milliseconds: u128,
    request: Option<&str>,
) -> String {
    match request {
        Some(request) => format!("{method} {path} {status} {milliseconds} ms, request {request}"),
        None => format!("{method} {path} {status} {milliseconds} ms"),
    }
}

/// The question asked before a relationship is deleted.
pub(crate) fn delete_relationship_question(id: &str) -> String {
    format!("Delete the relationship {id}?")
}

/// The sentence confirming a relationship was deleted.
pub(crate) fn relationship_deleted(id: &str) -> String {
    format!("The relationship {id} was deleted.")
}

/// The sentence for an `--input` document that cannot be read.
pub(crate) fn input_unreadable(name: &str, reason: &str) -> String {
    format!("{name} could not be read: {reason}.")
}

/// The sentence for an `--input` document that is not a JSON object.
pub(crate) fn input_not_an_object(name: &str) -> String {
    format!(
        "{name} is not a JSON object. Write the request body as one object, such as {{\"first_name\": \"Dwight\"}}."
    )
}

/// The sentence for a note text that is not UTF-8.
pub(crate) fn input_not_text(name: &str) -> String {
    format!("{name} is not UTF-8 text, so it cannot be sent as a note.")
}

/// The sentence for an `--input` document above the cap.
pub(crate) fn input_too_large(name: &str) -> String {
    format!("{name} is larger than 32 MiB, so it was not read.")
}

/// The sentence for a failure to write the output.
pub(crate) fn output_failed(reason: &str) -> String {
    format!("The output could not be written: {reason}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_what_failed_in_every_sentence() {
        assert!(request_refused(418).contains("418"));
        assert!(network_failed("the connection failed").contains("the connection failed"));
        assert!(invalid_url("http://sabre.example", "only https").contains("http://sabre.example"));
        assert!(invalid_url("http://sabre.example", "only https").contains("only https"));
        assert!(invalid_profile_name("Michael Scott").contains("Michael Scott"));
        assert!(keychain_failed("locked").contains("locked"));
        assert!(profile_switched("work").contains("work"));
        assert!(output_failed("No space left").contains("No space left"));
        assert!(delete_relationship_question("7c1e").contains("7c1e"));
        assert!(relationship_deleted("7c1e").contains("7c1e"));
        assert!(input_unreadable("pam.json", "denied").contains("pam.json"));
        assert!(input_unreadable("pam.json", "denied").contains("denied"));
        assert!(input_not_an_object("pam.json").contains("pam.json"));
        assert!(input_too_large("pam.json").contains("pam.json"));
        assert!(input_not_text("dundies.md").contains("dundies.md"));
    }

    #[test]
    fn it_names_the_user_the_instance_and_the_profile_after_signing_in() {
        let sentence = signed_in("Michael Scott", "https://monica.dundermifflin.com", "work");

        assert!(sentence.contains("Michael Scott"));
        assert!(sentence.contains("https://monica.dundermifflin.com"));
        assert!(sentence.contains("work"));
    }

    #[cfg(unix)]
    #[test]
    fn it_names_the_path_others_can_write_to() {
        assert!(
            configuration_too_open("/home/dwight/.config/monica")
                .contains("/home/dwight/.config/monica")
        );
    }
}
