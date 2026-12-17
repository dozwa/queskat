//! Usage figures for the editor's maker, and only with the author's consent: a sign of use at each
//! start, and (asked for separately) the figures of a session when the editor closes.
//!
//! Nothing here is derived from who the author is: an installation is a random number made when
//! they agreed, and deleted when they take both consents back. What is sent is built in this file
//! and nowhere else, from counts the editor keeps in memory; the same text is shown in Settings.
//! On its way it is sealed for the server (`crate::sealed`), so nothing in between can read it.
//! Without a server's address, or while the privacy statement still has parts to fill in, the
//! editor does not ask and does not send.

use crate::diagnostics::name_only;
use crate::preferences::Preferences;
use queskat_core::said;
use queskat_core::said::Said;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

/// Where the figures go: the maker's service on its server at Hetzner, behind Cloudflare. Empty: the editor asks for nothing and sends nothing.
pub const SERVER: &str = "https://usage-queskat.dorianzwanzig.de/usage";

const STATEMENT_EN: &str = include_str!("../../../docs/PRIVACY.md");
const STATEMENT_DE: &str = include_str!("../../../docs/DATENSCHUTZ.md");

/// The privacy statement, in German or in English.
pub fn statement(language: &str) -> &'static str {
    if language == "de" {
        STATEMENT_DE
    } else {
        STATEMENT_EN
    }
}

/// A statement with a part still to fill in (`[[…]]`) is a draft: nobody is asked to agree to it.
pub fn is_complete(statement: &str) -> bool {
    !statement.contains("[[")
}

/// The server the figures go to, if there is one and the statement is in force. `trial` is an
/// address for tests and trials (`QUESKAT_USAGE_SERVER`); only this computer is accepted there.
pub fn server(trial: Option<&str>) -> Option<String> {
    match trial.map(str::trim) {
        Some(address) if address.starts_with("http://127.0.0.1:") || address.starts_with("http://localhost:") => Some(address.to_string()),
        Some(_) => None,
        None if !SERVER.is_empty() && is_complete(STATEMENT_EN) && is_complete(STATEMENT_DE) => Some(SERVER.to_string()),
        None => None,
    }
}

fn read(file: &Path) -> Value {
    crate::preferences::read_json(file, &queskat_core::stored::STATE)
}

fn write(file: &Path, json: &Value) {
    let _ = crate::preferences::write_json(file, &queskat_core::stored::STATE, json);
}

/// How many kinds of consent the question has: the sign of use, a session's figures, the functions
/// used. Who answered while there were fewer is asked once more, for the new one.
pub const ASKED_FOR: u64 = 3;

/// The author was asked whether figures may be sent, with every kind of consent there is now;
/// they are not asked by a dialog again.
pub fn was_asked(state: &Path) -> bool {
    let usage = &read(state)["usage"];
    usage["asked"] == json!(true) && usage["askedFor"].as_u64().unwrap_or(2) >= ASKED_FOR
}

/// The installation's number, while a consent stands.
pub fn installation(state: &Path) -> Option<String> {
    read(state)["usage"]["installation"].as_str().filter(|id| !id.is_empty()).map(String::from)
}

/// What the author decided holds from now on. A consent makes the installation's number if there
/// is none (`new_id` gives random characters); with both taken back the number, and figures that
/// still waited to be sent, are deleted.
pub fn decided(state: &Path, preferences: &Preferences, new_id: &dyn Fn() -> String) {
    let _one = crate::preferences::changing();
    let mut json = read(state);
    let mut usage = json["usage"].as_object().cloned().unwrap_or_default();
    usage.insert("asked".into(), json!(true));
    usage.insert("askedFor".into(), json!(ASKED_FOR));
    if preferences.usage_ping || preferences.usage_figures || preferences.usage_features {
        if !usage.get("installation").and_then(Value::as_str).is_some_and(|id| !id.is_empty()) {
            usage.insert("installation".into(), json!(new_id()));
        }
    } else {
        usage.remove("installation");
    }
    if !preferences.usage_figures {
        usage.remove("waiting");
    }
    if !preferences.usage_features {
        usage.remove("waitingFeatures");
    }
    json["usage"] = Value::Object(usage);
    write(state, &json);
}

/// A session's figures that could not be sent when the editor closed: they wait for the next start.
pub fn keep_waiting(state: &Path, figures: &Value) {
    let _one = crate::preferences::changing();
    let mut json = read(state);
    if json["usage"].is_object() {
        json["usage"]["waiting"] = figures.clone();
        write(state, &json);
    }
}

/// The figures that waited, taken out of the file.
pub fn take_waiting(state: &Path) -> Option<Value> {
    let _one = crate::preferences::changing();
    let mut json = read(state);
    let waiting = json["usage"].as_object_mut()?.remove("waiting")?;
    write(state, &json);
    Some(waiting).filter(Value::is_object)
}

/// Counts of functions used that could not be sent when the editor closed: they wait for the next
/// start, added to what waits already.
pub fn keep_features_waiting(state: &Path, message: &Value) {
    let _one = crate::preferences::changing();
    let mut json = read(state);
    if !json["usage"].is_object() {
        return;
    }
    let mut used: BTreeMap<String, u64> =
        json["usage"]["waitingFeatures"]["used"].as_object().into_iter().flatten().filter_map(|(name, count)| Some((name.clone(), count.as_u64()?))).collect();
    for (name, count) in message["used"].as_object().into_iter().flatten() {
        *used.entry(name.clone()).or_default() += count.as_u64().unwrap_or(0);
    }
    let mut waiting = message.clone();
    waiting["used"] = json!(used);
    json["usage"]["waitingFeatures"] = waiting;
    write(state, &json);
}

/// The counts that waited, taken out of the file.
pub fn take_features_waiting(state: &Path) -> Option<Value> {
    let _one = crate::preferences::changing();
    let mut json = read(state);
    let waiting = json["usage"].as_object_mut()?.remove("waitingFeatures")?;
    write(state, &json);
    Some(waiting).filter(Value::is_object)
}

/// The functions whose use is counted: names the editor gave them, and nothing that is not on
/// this list is ever counted or sent. `format:` is a button of the format bar (or its shortcut),
/// `look:` a switch of the view turned on, `tab:` and `dialog:` one that was shown, `did:` a
/// command of the window that ended well. The window has the same list (`ui/src/features.ts`).
pub const FEATURES: &[&str] = &[
    "format:title",
    "format:heading",
    "format:subheading",
    "format:bold",
    "format:italic",
    "format:bullets",
    "format:numbers",
    "format:quote",
    "format:link",
    "format:image",
    "format:table",
    "format:citation",
    "format:footnote",
    "format:comment",
    "look:lineNumbers",
    "look:source",
    "look:exportMarks",
    "look:buttons",
    "look:calm",
    "tab:ask",
    "tab:experts",
    "tab:live",
    "tab:scope",
    "tab:project",
    "tab:sources",
    "tab:log",
    "dialog:settings",
    "dialog:new",
    "dialog:disclosure",
    "dialog:export",
    "dialog:build",
    "dialog:latex",
    "dialog:markdown",
    "dialog:feedback",
    "dialog:bug",
    "dialog:states",
    "dialog:outside",
    "dialog:sync",
    "dialog:sidecar",
    "did:ask",
    "did:annotate",
    "did:setPoints",
    "did:saveDocument",
    "did:openDocument",
    "did:beginWork",
    "did:moveDocument",
    "did:exportDocument",
    "did:previewDocument",
    "did:buildPdf",
    "did:exportDisclosure",
    "did:stateExternal",
    "did:liveReview",
    "did:checkPoints",
    "did:setScopePlan",
    "did:searchSources",
    "did:checkReferencesPart",
    "did:addBibliography",
    "did:restoreState",
    "did:commentAiText",
    "did:pastePicture",
    "did:copyPicture",
    "did:linkFile",
    "did:makeProject",
    "did:addProjectFile",
    "did:addExpert",
    "did:setBrief",
    "did:setPrompt",
    "did:gitCommit",
    "did:gitPull",
    "did:gitPush",
    "did:sendFeedback",
    "did:openGuide",
    "did:checkForUpdate",
];

/// What the editor counts while it is open. Counts and the editor's own names only.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Counted {
    /// Requests to an AI: kind of provider → model → how many.
    requests: BTreeMap<String, BTreeMap<String, u64>>,
    /// The documents that were open, to count them; never sent.
    documents: BTreeSet<String>,
    /// The open document's words when last counted.
    words_now: Option<usize>,
    words_added: u64,
    /// How often each function on the list was used.
    used: BTreeMap<String, u64>,
}

impl Counted {
    /// A function was used this many times. A name that is not on the list is not counted.
    pub fn used(&mut self, name: &str, times: u64) {
        if let Some(known) = FEATURES.iter().find(|known| **known == name) {
            *self.used.entry((*known).to_string()).or_default() += times;
        }
    }

    /// What the window saw (see `diagnostics::Seen`): a function used, a tab or dialog shown, a command that ended well.
    pub fn seen(&mut self, seen: &[crate::diagnostics::Seen]) {
        for entry in seen {
            let times = u64::from(entry.count.max(1));
            match entry.kind.as_str() {
                "use" | "view" => self.used(&entry.name, times),
                "call" if entry.ok => self.used(&format!("did:{}", entry.name), times),
                _ => {}
            }
        }
    }

    /// A request went to an AI. The provider's address is not part of it: 'anthropic', 'openai-compatible', …
    pub fn request(&mut self, backend: &str, model: &str) {
        let backend = if backend.starts_with("fake:") { "scripted".to_string() } else { name_only(backend) };
        *self.requests.entry(backend).or_default().entry(name_only(model)).or_default() += 1;
    }

    /// A document was opened, with this many words.
    pub fn opened(&mut self, path: &str, words: usize) {
        self.documents.insert(path.to_string());
        self.words_now = Some(words);
    }

    /// The open document was saved with this many words: what came on top since the last count is added.
    pub fn saved(&mut self, words: usize) {
        if let Some(before) = self.words_now {
            self.words_added += words.saturating_sub(before) as u64;
        }
        self.words_now = Some(words);
    }
}

/// Who sends: the installation's number, the editor's version and the kind of system.
#[derive(Debug, Clone, Serialize)]
pub struct Sender {
    pub installation: String,
    pub version: String,
    pub system: String,
}

/// The sign of use at start, exactly as it is sent.
pub fn start_message(sender: &Sender) -> Value {
    json!({ "kind": "start", "installation": sender.installation, "version": sender.version, "system": sender.system })
}

/// A session's figures, exactly as they are sent.
pub fn session_message(sender: &Sender, counted: &Counted, open_for: Duration) -> Value {
    json!({
        "kind": "session",
        "installation": sender.installation,
        "version": sender.version,
        "system": sender.system,
        "minutes": open_for.as_secs() / 60,
        "aiRequests": counted.requests.values().flat_map(BTreeMap::values).sum::<u64>(),
        "aiRequestsBy": counted.requests,
        "documents": counted.documents.len(),
        "wordsAdded": counted.words_added,
    })
}

/// The counts of the functions used, exactly as they are sent: names from `FEATURES` and how often.
pub fn features_message(sender: &Sender, counted: &Counted) -> Value {
    json!({ "kind": "features", "installation": sender.installation, "version": sender.version, "system": sender.system, "used": counted.used })
}

/// Hands a message to the server, sealed for the server's key (see `sealed`): what leaves the
/// computer is the sealed message, never the plain one. It waits a few seconds at most, since the editor is starting or closing.
pub async fn send(server: &str, message: &Value) -> Result<(), Said> {
    send_for(server, message, &crate::sealed::KEY.public_key()?).await
}

/// `send` for a given key; the built-in one everywhere but in tests.
pub async fn send_for(server: &str, message: &Value, key: &crypto_box::PublicKey) -> Result<(), Said> {
    let sealed = crate::sealed::seal(message, key).map_err(|e| said!("usage.not-sent", "The figures could not be sent: {why}", why = e))?;
    let client = reqwest::Client::builder().timeout(Duration::from_secs(4)).build().map_err(|e| e.to_string())?;
    let reply = client.post(server).json(&sealed).send().await.map_err(|e| said!("usage.not-sent", "The figures could not be sent: {why}", why = e.without_url().to_string()))?;
    if reply.status().is_success() {
        Ok(())
    } else {
        Err(said!("server.answered", "The server answered {status}.", status = reply.status().as_u16().to_string()))
    }
}
