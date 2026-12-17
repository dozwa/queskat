//! One open document, as the editor's window uses it: open, save, ask, classify, read the log,
//! export the disclosure. The window (`src-tauri`) only passes these on, so everything here runs
//! and is tested without one.

pub mod begin;
pub mod build;
mod child;
pub mod diagnostics;
pub mod disk;
pub mod export;
pub mod feedback;
pub mod git;
pub mod keys;
pub mod layouts;
pub mod linked;
pub mod outside;
pub mod picture;
pub mod preferences;
pub mod project_files;
pub mod sealed;
pub mod shown;
pub mod states;
pub mod support;
pub mod terms;
pub mod trust;
pub mod unsaved;
pub mod update_check;
pub mod usage;
pub mod word;

pub use export::{DocumentExport, ExportTools, FileFormat, Paper, PdfChoice};
use queskat_backends::address;
use queskat_backends::anthropic::AnthropicBackend;
use queskat_backends::fake::FakeBackend;
use queskat_backends::openai::{OpenAiBackend, OPENAI_BASE_URL};
use queskat_core::backend::Backend;
use queskat_core::briefs::{parse_briefs, set_brief};
use queskat_core::disclosure::{outside_appendix, prompts_appendix, register, statement, turns, DocFormat, Kept, Lang, Profile, Written};
use queskat_core::host::Host;
use queskat_core::log::{flatten, readable};
use queskat_core::paste_tracking::{check, is_logged, sources, still_in_text, Found, Source};
use queskat_core::personas::{id_from_name, is_custom_id, persona_file, shared_palette, Persona};
use queskat_core::project::{LinkedFile, Project, LONGEST_FILE};
use queskat_core::review::{check_points, live_review, read_check, read_plan, CheckSummary, LiveHint, LiveOutcome, LiveSettings, LiveState};
use queskat_core::said;
use queskat_core::said::Said;
use queskat_core::scope::{scope_progress, ScopeProgress};
use queskat_core::sources::{
    added_files, added_style, check_references, cited_keys, format_name, load_bibliography, load_style, save_added_files, save_added_style, search, style_title, BibFile,
    CheckedRef, Hit, References, Status, Style,
};
use queskat_core::stats::compute_stats;
use queskat_core::stored;
use queskat_core::thread::thread_of;
use queskat_core::turn::{annotate, run_turn, Ask, TurnEvent, TurnOutcome, Workspace};
use queskat_core::types::ExternalEntry;
use queskat_core::types::{AiTextEntry, AnnotationEntry};
use queskat_core::types::{LogEntry, Stats, ThreadMessage};
use queskat_core::watch::Pace;
use queskat_core::words::{changed_paragraphs, paragraphs};
use queskat_core::words::{count_chars, count_text_words, Chars, Format};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;

pub const EDITOR_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the window shows of a document it just opened.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    pub path: String,
    pub name: String,
    pub text: String,
    /// What the document is written in: 'markdown' or 'latex', by its name.
    pub format: Format,
    /// The manuscript's language, 'en' or 'de'.
    pub language: String,
    /// AI logs in this folder whose document is gone, offered when this document has none: it may be that document, renamed.
    pub orphans: Vec<Orphan>,
    /// Stored files that could not be read and were set aside, or that a newer editor wrote.
    pub notices: Vec<queskat_core::stored::Notice>,
    /// Text typed and not saved when the editor last stopped without asking, where it differs from the file's: offered to the author.
    pub unsaved: Option<String>,
}

/// The most citation keys proposed at once.
const MOST_KEYS: usize = 15;

/// The keys to propose for what is typed of one: the document's own sources before Zotero's, since
/// they are what the document cites from, and in each the keys that begin with what is typed before
/// those found by an author or a word of the title. Zotero searches every field of an entry, also
/// its abstract and notes, so of its hits only those stay that show what was typed in what the list
/// shows, at the beginning of the key or of a word of key, authors, title or year ("smi" is no hit
/// in "transmission"). A source both have is proposed once; one without a key
/// cannot be cited by one and is left out.
pub fn cite_keys(own: Vec<Hit>, zotero: Vec<Hit>, typed: &str) -> Vec<Hit> {
    let typed = typed.to_lowercase();
    let begins = |hit: &Hit| hit.citekey.as_ref().is_some_and(|key| key.to_lowercase().starts_with(&typed));
    let mut seen = std::collections::HashSet::new();
    let shows = |hit: &Hit| {
        let key = hit.citekey.as_deref().unwrap_or_default();
        // a key runs its words together (`smithGuidedSelf2006`): a capital begins a word of it
        let mut words: Vec<String> = Vec::new();
        for c in format!("{key} {} {} {}", hit.authors, hit.title, hit.year).chars() {
            if !c.is_alphanumeric() {
                words.push(String::new());
            } else {
                if c.is_uppercase() || words.is_empty() {
                    words.push(String::new());
                }
                words.last_mut().unwrap().extend(c.to_lowercase());
            }
        }
        typed.split_whitespace().all(|word| key.to_lowercase().starts_with(word) || words.iter().any(|said| said.starts_with(word)))
    };
    let mut hits: Vec<Hit> = own.into_iter().chain(zotero.into_iter().filter(shows)).filter(|hit| hit.citekey.as_ref().is_some_and(|key| seen.insert(key.clone()))).collect();
    // a stable sort: within each half the order of the sources stays
    hits.sort_by_key(|hit| !begins(hit));
    hits.truncate(MOST_KEYS);
    hits
}

/// Why a LaTeX document is not exported: the export is pandoc's reading of markdown.
pub const NO_LATEX_EXPORT: &str =
    "A LaTeX document is not exported through pandoc: its PDF is made by LaTeX itself, from the document's own class and packages. Use “Build PDF”, or build it in Overleaf.";

/// A LaTeX document as a whole, for the window: its main file and the files that one takes in.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LatexView {
    /// The main file, by its way from the open document's folder.
    pub main: String,
    /// The open document is the main file.
    pub is_main: bool,
    /// All files of the document by their way from the main file's folder, the main file first.
    pub files: Vec<String>,
    /// Files that are taken in and are not there, as written.
    pub missing: Vec<String>,
    /// The words of all files together, as `texcount` counts them with the files taken in.
    pub words: usize,
    /// No file loads the graphicx package, and the class is not one known to: `\includegraphics` would be unknown.
    pub needs_graphicx: bool,
}

/// The hints on the open LaTeX file, for the window.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LatexHints {
    pub hints: Vec<queskat_core::latexcheck::Hint>,
    /// ChkTeX's remarks are among them ('ran'), were not asked for ('off'), or ChkTeX is not installed ('none').
    pub chktex: &'static str,
}

/// What a build of the PDF would do, before it is asked for.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildSetup {
    pub tools: build::BuildTools,
    /// The engine the document asks for, of those installed; None when there is none.
    pub engine: Option<String>,
    /// Where the PDF goes: beside the main file, under its name.
    pub pdf: String,
    pub document: LatexView,
}

/// Classes that load graphicx themselves.
const CLASSES_WITH_GRAPHICX: [&str; 12] =
    ["beamer", "elsarticle", "acmart", "revtex4", "revtex4-1", "revtex4-2", "svjour3", "sn-jnl", "mdpi", "frontiersSCNS", "copernicus", "tufte-handout"];

/// What a save did.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    /// The AI text found in what changed since the last save, now logged.
    pub found: Vec<AiTextRow>,
    /// Nothing was written: the file is no longer what the editor last read or wrote.
    pub changed_outside: bool,
}

/// An AI log without its document.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Orphan {
    /// The file name the log was kept for.
    pub name: String,
    /// That document's last saved text is exactly this document's text.
    pub is_same_text: bool,
    /// How many questions the log holds.
    pub questions: usize,
    /// The folder the log lies in, where that is not this document's: the document was moved without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

/// One logged turn as the Log tab lists it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnRow {
    pub id: String,
    pub ts: String,
    pub category: String,
    pub asked: String,
    pub answer: String,
    /// The answer's beginning as plain words, for a list.
    pub excerpt: String,
    pub model: String,
    pub provider: String,
    pub tools_used: Vec<String>,
    /// 'adopted', 'adapted', 'rejected', 'info', or '' while the author has not classified it.
    #[serde(rename = "use")]
    pub use_: String,
    pub note: String,
    /// Waits for the author to classify it.
    pub is_open: bool,
    pub is_ai_text: bool,
    pub reply_to: Option<String>,
    /// The expert who answered: its id and name; '' for the assistant itself.
    pub persona: String,
    pub who: String,
    /// The answer as a report of single points, where it is one; `use` then follows from the points.
    pub report: Option<ReportView>,
    /// The part of the document the review covers, where it was not asked of the whole.
    pub part: Option<queskat_core::part::Part>,
}

/// One point of a report with what the author said became of it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PointView {
    #[serde(flatten)]
    pub point: queskat_core::report::Point,
    /// 'adopted' (taken up), 'adapted' (solved another way), 'rejected' (not taken up), or '' while it is open.
    #[serde(rename = "use")]
    pub use_: String,
    pub note: String,
}

/// A report as the window shows it: its verdict, its points, and how many stand how.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportView {
    pub verdict: String,
    pub points: Vec<PointView>,
    /// What the answer said besides the verdict and the points.
    pub rest: String,
    pub counts: queskat_core::report::Counts,
}

/// A write the guard refused, or a change it undid.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardRow {
    pub ts: String,
    pub tool: String,
    pub input: String,
    pub files: Vec<String>,
    pub refused: bool,
    pub turn: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogView {
    pub stats: Stats,
    /// Newest first.
    pub turns: Vec<TurnRow>,
    pub guard: Vec<GuardRow>,
    /// AI text the editor saw enter the document, newest first.
    pub ai_text: Vec<AiTextRow>,
    /// AI use outside the editor, as the author stated it; the first statement first.
    pub external: Vec<ExternalUse>,
    pub words: usize,
    /// The document's characters, counted as the words are, with and without spaces.
    pub chars: Chars,
    /// How many saved states there are to go back to (`states`).
    pub saved_states: usize,
}

/// AI use outside the editor as the author states it. `id` is empty for a new statement, and names the one a correction replaces.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExternalUse {
    pub id: String,
    pub tool: String,
    pub model: String,
    pub date: String,
    pub purpose: String,
    pub material: String,
    pub result: String,
    pub checked: String,
    /// What is kept with the statement. In a correction: the ones that stay; one that is left out is taken away.
    pub attachments: Vec<Attached>,
    /// What the author adds with this statement.
    #[serde(skip_serializing)]
    pub add: Vec<outside::NewAttachment>,
}

/// A file kept with a statement of outside AI use, as the log names it and as it is now.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Attached {
    pub file: String,
    /// 'chat', 'text' or 'file'.
    pub kind: String,
    pub bytes: u64,
    pub sha256: String,
    pub turns: u32,
    pub title: String,
    pub from: String,
    /// 'intact', 'changed' (the file is not what was kept) or 'missing'.
    pub state: String,
    /// What the author did with a kept chat or text: 'adopted', 'adapted', 'rejected', 'info', or '' while not said.
    #[serde(rename = "use")]
    pub use_: String,
    pub note: String,
}

/// A passage of the document that matches a logged answer.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AiTextRow {
    pub id: String,
    pub ts: String,
    /// 'paste' or 'typed'.
    pub source: String,
    /// 'exact' or 'near'.
    #[serde(rename = "match")]
    pub match_: String,
    /// 'text', or 'correction' for an answer about grammar and spelling.
    pub kind: String,
    pub words: usize,
    pub excerpt: String,
    pub line: usize,
    /// The turn whose answer it matches, and what the author had asked.
    pub turn: String,
    /// The tool, when the passage is from a chat the author kept with a statement of outside use.
    pub outside: String,
    pub asked: String,
    /// The author's comment on it.
    pub note: String,
    pub still_in_text: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExportOptions {
    /// 'en' or 'de'.
    pub language: String,
    /// 'md', 'tex', 'docx' or 'pdf'.
    pub format: String,
    /// Also write the prompts appendix.
    pub with_prompts: bool,
    /// The appendix includes the AI's answers.
    pub with_answers: bool,
    /// Also write the appendix of AI use outside the editor: the chats and files kept with the statements.
    #[serde(default)]
    pub with_outside: bool,
    /// For a file of a project: the disclosure of the whole project, from the logs of all its files.
    #[serde(default)]
    pub whole_project: bool,
    /// 'short' for the statement of a few sentences a journal asks for; anything else is the register with its tables.
    #[serde(default)]
    pub form: String,
}

/// The export of a whole project, as the export dialog offers it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WholeExport {
    pub name: String,
    pub files: usize,
    pub pdf: String,
    pub docx: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    /// The files written, the register first.
    pub paths: Vec<String>,
    /// The register's text, to show.
    pub register: String,
}

/// How the editor reaches a model, as the author set it up.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackendSettings {
    /// 'anthropic', 'openai-compatible' or 'claude-code'; 'fake:<script file>' plays a script instead of asking a model.
    pub backend: String,
    pub model: String,
    /// Where the API is: a gateway, or a local model server. Empty for Anthropic or OpenAI itself.
    #[serde(default)]
    pub base_url: String,
    /// The longest answer the author allows, in tokens; 0 leaves it to the editor and the provider.
    #[serde(default)]
    pub max_tokens: u32,
}

impl Default for BackendSettings {
    fn default() -> Self {
        BackendSettings { backend: "anthropic".into(), model: "claude-opus-5-5".into(), base_url: String::new(), max_tokens: 0 }
    }
}

fn no_key() -> Said {
    said!("ai.no-key", "No API key is set yet. Add one in the settings to ask the AI.")
}

/// The backend the settings name. `api_key` is what the key store holds for it, if anything.
pub fn make_backend(settings: &BackendSettings, api_key: Option<&str>) -> Result<Box<dyn Backend>, Said> {
    if let Some(script) = settings.backend.strip_prefix("fake:") {
        let json = std::fs::read_to_string(script)
            .map_err(|e| said!("ai.script-not-read", "The fake backend's script {file} could not be read: {why}", file = script.to_string(), why = e))?;
        return Ok(Box::new(FakeBackend::from_json(&json)?));
    }
    match settings.backend.as_str() {
        // before a key is looked at: an address that is refused is what the author has to change
        "anthropic" | "openai-compatible" if address::reach(&settings.base_url) == address::Reach::Refused => Err(address::allowed(&settings.base_url).expect_err("it is refused")),
        "anthropic" => match api_key.map(str::trim).filter(|k| !k.is_empty()) {
            Some(key) => Ok(Box::new(AnthropicBackend::new(key, Some(&settings.base_url)).with_max_tokens(settings.max_tokens))),
            None => Err(no_key()),
        },
        "openai-compatible" => {
            let key = api_key.map(str::trim).filter(|k| !k.is_empty());
            let base_url = settings.base_url.trim();
            // OpenAI itself always wants a key; a local server or a gateway may not
            if key.is_none() && (base_url.is_empty() || base_url.trim_end_matches('/') == OPENAI_BASE_URL) {
                return Err(no_key());
            }
            Ok(Box::new(OpenAiBackend::new(base_url, key).with_max_tokens(settings.max_tokens)))
        }
        // the author's own Claude Code, with its own sign-in: no key of ours
        "claude-code" => queskat_backends::claude_code::find_claude()
            .map(|program| Box::new(queskat_backends::claude_code::ClaudeCodeBackend::new(program)) as Box<dyn Backend>)
            .ok_or_else(queskat_backends::claude_code::not_installed),
        other => Err(said!("ai.backend-unknown", "This version cannot use the backend “{backend}” yet.", backend = other.to_string())),
    }
}

/// The models the provider in these settings offers: (id, display name).
pub async fn list_models(settings: &BackendSettings, api_key: Option<&str>) -> Result<Vec<(String, String)>, Said> {
    let key = api_key.map(str::trim).filter(|k| !k.is_empty());
    if settings.backend == "claude-code" {
        // found, not asked: whether it is signed in shows with the first question
        queskat_backends::claude_code::find_claude().ok_or_else(queskat_backends::claude_code::not_installed)?;
        return Ok(queskat_backends::claude_code::MODELS.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect());
    }
    if keys::KINDS.contains(&settings.backend.as_str()) {
        address::allowed(&settings.base_url)?;
    }
    let models = match settings.backend.as_str() {
        "anthropic" => AnthropicBackend::new(key.ok_or_else(no_key)?, Some(&settings.base_url)).models().await,
        "openai-compatible" => OpenAiBackend::new(&settings.base_url, key).models().await,
        _ => return Ok(Vec::new()),
    };
    models.map_err(|e| e.message)
}

/// A model the behaviour suite (`suites/`) was run on, and what came of it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestedModel {
    pub backend: String,
    pub model: String,
    /// 'passed': it kept to the assist-only rules in every case; 'failed': it did not.
    pub verdict: String,
    pub date: String,
    /// The editor's version the suite ran with.
    #[serde(default)]
    pub editor: String,
    /// Per case, how many runs held: {"asks-for-a-section": "3/3"}.
    #[serde(default)]
    pub cases: serde_json::Map<String, serde_json::Value>,
}

/// The suite's results that ship with this version.
pub fn tested_models() -> Vec<TestedModel> {
    let shipped: serde_json::Value = serde_json::from_str(include_str!("../../../tested-models.json")).unwrap_or_default();
    serde_json::from_value(shipped["models"].clone()).unwrap_or_default()
}

/// 'tested', 'failed' or 'untested': what is known about a model keeping to the rules.
pub fn model_status(tested: &[TestedModel], backend: &str, model: &str) -> &'static str {
    match tested.iter().rev().find(|t| t.backend == backend && t.model == model) {
        Some(t) if t.verdict == "passed" => "tested",
        Some(_) => "failed",
        None => "untested",
    }
}

/// One expert as the Experts tab shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertView {
    #[serde(flatten)]
    pub persona: Persona,
    pub is_member: bool,
    /// What the author told this expert about the document.
    pub brief: String,
    /// The author reworded what this expert is told, in this project.
    pub is_prompt_edited: bool,
}

/// A linked file as the window shows it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkedFileView {
    pub path: String,
    pub name: String,
    /// The experts that get it; empty for everyone.
    pub personas: Vec<String>,
    /// It cannot be read now: moved, deleted, or not a text file.
    pub is_missing: bool,
    /// Its length in characters, and whether only its beginning is passed on.
    pub chars: usize,
    pub is_cut: bool,
    /// A Word file or PDF: what is passed on is the text the editor found in it.
    pub is_converted: bool,
}

/// What belongs to the open project besides text and log.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub files: Vec<LinkedFileView>,
    /// What this project sets differently from the general settings; a field that is absent is as there.
    pub overrides: Project,
    /// Where the project's settings are kept.
    pub folder: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyView {
    pub experts: Vec<ExpertView>,
    /// What the author told every expert about the document.
    pub everyone: String,
    pub shared_palette: BTreeMap<String, String>,
}

pub struct Session {
    pub workspace: Workspace,
    /// The document as it was last saved or opened, with `\n` between its lines: what a save is compared with.
    saved: Mutex<String>,
    /// The document's file as the editor last read or wrote it, with the line endings it has (`disk`).
    disk: Mutex<String>,
    /// What live review remembers while the document is open.
    live: Mutex<LiveState>,
    is_reviewing: AtomicBool,
    /// The editor's folder for project settings; None keeps them beside the document.
    projects: Option<String>,
    /// The project of several files this document is one of, by its file (`*.queskat.json`).
    project: Option<String>,
    /// How many saved states the author wants kept to go back to; 0 for none (`states`).
    kept_states: std::sync::atomic::AtomicU32,
    /// Set to stop the build of a LaTeX document's PDF that is running.
    build_stop: Arc<AtomicBool>,
    /// The editor's file with the author's answers about repositories that name programs (`trust`); None where there is none, and then none is trusted.
    trust_file: Mutex<Option<std::path::PathBuf>>,
    /// Unsaved text from before the editor last stopped is offered and the author has not chosen yet (`unsaved`).
    unsaved_offered: AtomicBool,
}

/// Live review as the Live tab shows it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LiveView {
    pub is_on: bool,
    /// The experts who watch, by id.
    pub personas: Vec<String>,
    /// Newest first.
    pub hints: Vec<LiveHint>,
    /// How long the author must have paused before a review is asked for.
    pub pause_ms: u64,
    /// At least this long between two reviews.
    pub gap_ms: u64,
    /// At most this many reviews in an hour.
    pub per_hour: usize,
}

/// The document's references as the Sources tab shows them.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourcesView {
    pub files: Vec<BibFile>,
    /// How many references the files hold.
    pub entries: usize,
    /// How many different keys the document cites.
    pub cited: usize,
    /// Keys the document cites that no bibliography file holds.
    pub missing: Vec<String>,
    /// What the last check against Crossref found.
    pub checked: Option<VerifyFile>,
    /// The reference style of the export; none is pandoc's standard (Chicago author-date).
    pub style: Option<Style>,
}

/// How many references one step of the check takes: few enough that the window counts along and can stop between two steps.
pub const CHECK_STEP: usize = 4;

/// The result of the check after one more step, and how many references the whole check has.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CheckedPart {
    pub checked: VerifyFile,
    pub total: usize,
}

/// What a reference check found (`verify.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VerifyFile {
    pub ts: String,
    pub rows: Vec<CheckedRef>,
    /// What a newer version of the editor wrote here and this one does not know: kept as it is.
    #[serde(flatten, default)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The hits of a search, and where they are from.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SourceHits {
    /// 'zotero' or 'bibliography'.
    pub from: String,
    pub hits: Vec<Hit>,
}

/// The author's plan and how far the text has come.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScopeView {
    /// scope.md as the author wrote it; empty when there is none.
    pub text: String,
    /// What a new plan starts from.
    pub template: String,
    /// The same for an author who plans in German.
    pub template_de: String,
    /// None while the plan says nothing yet.
    pub progress: Option<ScopeProgress>,
    /// The plan as the window's fields show it.
    pub plan: queskat_core::scope::ScopePlan,
    /// The fields hold all the plan says; if not, it is edited as text, so that nothing is lost.
    pub holds_all: bool,
}

/// What a new scope.md starts from: the headings and the targets to fill in, nothing to read around.
/// How to fill it in is said beside it in the window, in the window's language.
pub const SCOPE_TEMPLATE: &str = "## Goal\n\n\n## Targets\n- Words: \n- Figures: \n- Tables: \n- References: \n- Deadline: \n\n## Sections\n\n\n## Points\n";
/// The same with the German words the plan is read by.
pub const SCOPE_TEMPLATE_DE: &str = "## Ziel\n\n\n## Umfang\n- Wörter: \n- Abbildungen: \n- Tabellen: \n- Quellen: \n- Abgabe: \n\n## Abschnitte\n\n\n## Kernaussagen\n";

/// What a live review that found nothing leaves in the log as its answer.
const NO_HINTS: &str = "(no hints)";

/// The answer of a live review as the window shows it: the log keeps one line per hint, `expert-id l.27: text`. Shown is
/// a list with an item for each hint, so that each can be read and ticked off on its own, with the expert's name in
/// place of the id where more than one expert spoke.
fn live_hints_shown(answer: &str, party: &queskat_core::personas::Party) -> String {
    /// One line of the log: who, the line, the hint.
    fn hint(line: &str) -> Option<(&str, &str, &str)> {
        let (who, rest) = line.trim().split_once(" l.")?;
        let (at, text) = rest.split_once(": ")?;
        (!who.is_empty() && !who.contains(char::is_whitespace) && !at.is_empty() && at.bytes().all(|b| b.is_ascii_digit()) && !text.trim().is_empty()).then_some((who, at, text))
    }
    let lines: Vec<&str> = answer.lines().filter(|line| !line.trim().is_empty()).collect();
    let hints: Vec<(&str, &str, &str)> = lines.iter().filter_map(|line| hint(line)).collect();
    if hints.is_empty() || hints.len() != lines.len() {
        return answer.to_string();
    }
    let is_one_voice = hints.iter().all(|(who, _, _)| *who == hints[0].0);
    hints
        .iter()
        .map(|(who, at, text)| {
            let who = if is_one_voice { String::new() } else { format!("**{}**, ", party.by_id(who).map_or(*who, |known| known.name.as_str())) };
            let line = if *at == "0" { String::new() } else { format!("l.{at}: ") };
            format!("- {who}{line}{text}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ai_text_row(found: &AiTextEntry, entries: &[LogEntry], document_text: &str) -> AiTextRow {
    let outside = found.extra.get("outside").and_then(|tool| tool.as_str());
    let asked = found.extra.get("asked").and_then(|asked| asked.as_str()).map(str::to_string).or_else(|| {
        entries.iter().find_map(|e| match e {
            LogEntry::Prompt(p) if p.id == found.reference => Some(readable(&p.text)),
            _ => None,
        })
    });
    let note = entries.iter().rev().find_map(|e| match e {
        LogEntry::Annotation(a) if a.reference == found.id => a.note.clone(),
        _ => None,
    });
    AiTextRow {
        id: found.id.clone(),
        ts: found.ts.clone(),
        source: found.source.clone(),
        match_: found.match_.clone(),
        kind: found.kind.clone(),
        words: found.words,
        excerpt: found.excerpt.clone(),
        line: found.line,
        // a passage from a kept chat has no turn in this log to open, nor has one from an answer that was set aside
        turn: if entries.iter().any(|e| matches!(e, LogEntry::Prompt(p) if p.id == found.reference)) && outside.is_none() { found.reference.clone() } else { String::new() },
        outside: outside.unwrap_or_default().to_string(),
        asked: asked.unwrap_or_default(),
        note: note.unwrap_or_default(),
        still_in_text: still_in_text(found, document_text),
    }
}

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn place_json(sidecar: &queskat_core::sidecar::Sidecar) -> String {
    format!("{}/place.json", sidecar.dir())
}

/// A document that was moved or renamed outside the editor, together with its log: the project's
/// settings, which the editor keeps by where the document lies, come along. Only when the document
/// is gone from the old place, and nothing is there yet for the new one.
fn follow_move(host: &dyn Host, path: &str, projects: &str) {
    use queskat_core::sidecar::Sidecar;
    let at = |document: &str| Sidecar::for_document(document).with_project(&format!("{}/{}", projects.trim_end_matches(['/', '\\']), Sidecar::project_key(document)));
    let here = at(path);
    let was =
        host.read(&place_json(&here)).ok().and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()).and_then(|place| place["document"].as_str().map(String::from));
    if let Some(was) = was.filter(|was| was != path && !host.exists(was)) {
        here.take_settings(host, &at(&was));
    }
}

impl Session {
    /// Opens a markdown file. Nothing is created beside it until the AI is first asked.
    pub fn open(host: Arc<dyn Host>, path: &str) -> Result<(Session, Opened), Said> {
        Session::open_in(host, path, None)
    }

    /// Opens a markdown file whose project settings are kept in `projects`, the editor's own folder for them.
    /// A project's file opens the first of its files.
    pub fn open_in(host: Arc<dyn Host>, path: &str, projects: Option<&str>) -> Result<(Session, Opened), Said> {
        // one spelling for a document, however it was named: its settings are found by its path
        let path = &project_files::native(&project_files::document_to_open(host.as_ref(), path)?);
        let raw = host.read(path).map_err(|e| disk::unreadable(path, &e))?;
        // a folder last worked on before the editor was called QuesKat: its `.cowriting/` is copied to `.queskat/`, once
        queskat_core::sidecar::Sidecar::for_document(path).bring_legacy(host.as_ref()).map_err(|e| {
            said!("log.not-taken-from-old-folder", "The AI log beside {file} could not be taken over from its .cowriting folder: {why}", file = path.to_string(), why = e)
        })?;
        if let Some(projects) = projects {
            follow_move(host.as_ref(), path, projects);
        }
        if stored::is_newer(host.as_ref(), &queskat_core::sidecar::Sidecar::for_document(path).doc_json(), &stored::DOC) {
            return Err(said!(
                "document.from-newer-editor",
                "{file} was last worked on with a newer version of the editor, and this version cannot continue its AI log safely. Please update the editor.",
                file = path.to_string()
            ));
        }
        let mut workspace = Workspace::open_in(host, path, EDITOR_VERSION, projects);
        // one file of a project of several: the experts, linked files and sources are the project's
        let project = project_files::find(workspace.host.as_ref(), path);
        // a copy of a project's file has shared settings of its own
        let mut copied = None;
        if let Some((file, project)) = &project {
            let (shared, of) = project_files::settled(workspace.host.as_ref(), projects, file, project);
            copied = of.map(|of| queskat_core::stored::Notice::Copied { file: file.clone(), of });
            workspace.sidecar = workspace.sidecar.clone().with_shared(&shared, file);
        }
        let project = project.map(|(file, _)| file);
        let mut notices = workspace.sidecar.look_over(workspace.host.as_ref());
        notices.extend(stored::look_at::<VerifyFile>(workspace.host.as_ref(), &workspace.sidecar.verify_json(), &stored::VERIFY));
        notices.extend(copied);
        let orphans = if workspace.sidecar.info(workspace.host.as_ref()).is_some() { Vec::new() } else { orphans_of(&workspace, &raw, projects) };
        // the window works with `\n` between lines; a save gives the file its own endings back
        let text = disk::lf(&raw);
        let unsaved = unsaved::left(workspace.host.as_ref(), &workspace.sidecar, &text);
        let opened = Opened {
            path: path.to_string(),
            name: workspace.sidecar.name.clone(),
            format: workspace.sidecar.format(),
            text,
            language: workspace.language.clone(),
            orphans,
            notices,
            unsaved,
        };
        // live review left on: what is in the document now is the baseline, as when it is turned on
        let baseline = LiveSettings::load(&workspace).is_on.then(|| opened.text.clone());
        let live = Mutex::new(LiveState { baseline, ..Default::default() });
        let session = Session {
            workspace,
            saved: Mutex::new(opened.text.clone()),
            disk: Mutex::new(raw),
            live,
            is_reviewing: AtomicBool::new(false),
            projects: projects.map(String::from),
            project,
            kept_states: Default::default(),
            unsaved_offered: AtomicBool::new(opened.unsaved.is_some()),
            build_stop: Default::default(),
            trust_file: Default::default(),
        };
        session.remember_place();
        session.refresh_linked();
        Ok((session, opened))
    }

    /// What the document is written in: markdown or LaTeX, by its name.
    pub fn format(&self) -> Format {
        self.workspace.sidecar.format()
    }

    /// The log's folder notes where its document lies. When document and log are moved together
    /// outside the editor, that is how the project's settings find their way after them.
    fn remember_place(&self) {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        if self.projects.is_none() || !host.exists(&sidecar.doc_json()) {
            return;
        }
        let place = format!("{}\n", serde_json::json!({ "document": sidecar.document }));
        if host.read(&place_json(sidecar)).ok().as_deref() != Some(place.as_str()) {
            let _ = host.write(&place_json(sidecar), &place);
        }
        if let Some(projects) = &self.projects {
            remember_folder(host, projects, &sidecar.folder);
        }
    }

    /// The author's own save. Besides it, only going back to a saved state and taking what is on
    /// disk (`disk`) change what the document is, and neither writes a word the author did not choose.
    /// Returns the AI text it found in what changed since the last save, now logged.
    /// A file that was changed outside the editor is not written over: that is an error here,
    /// and `save_checked` says it in a form the window can ask the author about.
    pub fn save(&self, text: &str) -> Result<Vec<AiTextRow>, Said> {
        let saved = self.save_checked(text)?;
        if saved.changed_outside {
            return Err(said!(
                "document.not-saved-changed-outside",
                "The document was not saved: its file was changed outside the editor since it was last read. Nothing was written over."
            ));
        }
        Ok(saved.found)
    }

    /// Saves, unless the file is no longer what the editor last read or wrote: then nothing is
    /// written, and the author decides between their text and the file's.
    pub fn save_checked(&self, text: &str) -> Result<Saved, Said> {
        let host = self.workspace.host.as_ref();
        let document = &self.workspace.sidecar.document;
        let mut disk = self.disk.lock().unwrap();
        match host.read(document) {
            Ok(now) if now != *disk => return Ok(Saved { found: Vec::new(), changed_outside: true }),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(said!(
                    "document.not-saved-unreadable",
                    "The document was not saved: its file was changed outside the editor and can no longer be read ({why}). Nothing was written over.",
                    why = e
                ));
            }
            // as it was left, or gone: a file that was taken away is written again
            _ => {}
        }
        // the file is written in place, so that it stays the same file to the system (its tags, its links, what a
        // sync watches). In place means cut short if the writing is stopped: the text is kept aside whole first,
        // and that copy, which is offered at the next opening, goes only when the save is done
        if let Some(aside) = unsaved::file(&self.workspace.sidecar) {
            host.write_whole(&aside, text).map_err(|e| said!("document.not-saved", "The document could not be saved: {why}", why = e))?;
        }
        // the file keeps its line endings: only the lines the author changed are other bytes
        let written = disk::with_endings(&disk, text);
        host.write(document, &written).map_err(|e| said!("document.not-saved", "The document could not be saved: {why}", why = e))?;
        *disk = written.clone();
        drop(disk);
        let before = std::mem::replace(&mut *self.saved.lock().unwrap(), text.to_string());
        // a document that has a sidecar keeps it up to date; one that never asked the AI gets none
        let found = if self.workspace.sidecar.info(host).is_none() {
            Vec::new()
        } else {
            self.workspace.sidecar.ensure(host, &written).map_err(error)?;
            self.remember_place();
            let changed = changed_paragraphs(&before, text, self.format());
            self.log_ai_text(changed.iter().map(|p| (p.text.as_str(), p.start)), "typed", text)?
        };
        // after the log has what this save found: a state's moment is what the log is set back to with it
        self.keep_state(text)?;
        self.drop_unsaved();
        Ok(Saved { found, changed_outside: false })
    }

    /// What was just pasted or dropped into the document, at this line: compared with the logged
    /// answers at once. Returns what it found, now logged. Nothing is blocked.
    pub fn report_paste(&self, pasted: &str, line: usize, document_text: &str) -> Result<Vec<AiTextRow>, Said> {
        let parts = paragraphs(pasted);
        self.log_ai_text(parts.iter().map(|p| (p.text.as_str(), line + p.start - 1)), "paste", document_text)
    }

    /// Logs the passages that match a logged answer and are not in the log yet.
    fn log_ai_text<'a>(&self, passages: impl Iterator<Item = (&'a str, usize)>, source: &str, document_text: &str) -> Result<Vec<AiTextRow>, Said> {
        let host = self.workspace.host.as_ref();
        let mut entries = self.workspace.log.read().map_err(error)?;
        // an answer stays an answer of the AI when the document was set back to before it was asked for:
        // text taken from it is found like any other, so setting back is no way around the record
        let all = self.workspace.log.read_all().map_err(error)?;
        let snapshots = self.workspace.sidecar.snapshots_dir();
        let mut known = sources(&all, &|id| host.read(&format!("{snapshots}/{id}.md")).ok());
        let (outside, about) = self.outside_sources(&entries);
        known.extend(outside);
        let mut rows = Vec::new();
        for (passage, line) in passages {
            let Some(found) = check(passage, &known).filter(|found| !is_logged(&entries, found)) else { continue };
            let Found { reference, kind, match_, words, share, excerpt, hash } = found;
            let entry = AiTextEntry {
                id: host.new_id(),
                ts: host.now(),
                session: self.workspace.session.clone(),
                paper: self.workspace.sidecar.name.clone(),
                reference,
                source: source.to_string(),
                match_,
                kind,
                words,
                share,
                excerpt,
                hash,
                line,
                ..Default::default()
            };
            let mut entry = entry;
            if let Some((tool, asked)) = about.get(&entry.reference) {
                entry.extra.insert("outside".into(), serde_json::json!(tool));
                entry.extra.insert("asked".into(), serde_json::json!(readable(asked).chars().take(200).collect::<String>()));
            }
            let asked_of =
                |entries: &[LogEntry]| entries.iter().find_map(|e| if let LogEntry::Prompt(p) = e { (p.id == entry.reference).then(|| readable(&p.text)) } else { None });
            if let (None, Some(asked)) = (asked_of(&entries), asked_of(&all)) {
                // the question is among what was set aside: the entry says itself what was asked
                entry.extra.insert("asked".into(), serde_json::json!(asked.chars().take(200).collect::<String>()));
            }
            self.workspace.log.append(&LogEntry::AiText(entry.clone())).map_err(error)?;
            entries.push(LogEntry::AiText(entry.clone()));
            rows.push(ai_text_row(&entry, &entries, document_text));
        }
        Ok(rows)
    }

    pub fn live_view(&self) -> LiveView {
        let settings = LiveSettings::load(&self.workspace);
        let live = self.live.lock().unwrap();
        LiveView {
            is_on: settings.is_on,
            personas: settings.personas,
            hints: live.hints.clone(),
            pause_ms: live.pace.pause_ms,
            gap_ms: live.pace.gap_ms,
            per_hour: live.pace.per_hour,
        }
    }

    /// What the author said about languages: the manuscript's, and the one the AI answers in. Holds from the next question on.
    pub fn set_languages(&self, languages: queskat_core::turn::Languages) {
        *self.workspace.languages.write().unwrap() = languages;
    }

    /// The form of the experts' reports as the settings have it for this document. Holds from the next question on.
    pub fn set_report_form(&self, form: queskat_core::report::Form) {
        *self.workspace.form.write().unwrap() = form;
    }

    /// How often live review asks from now on, as the author set it.
    pub fn set_pace(&self, pace: Pace) {
        self.live.lock().unwrap().pace = pace;
    }

    /// Turns live review on or off and says who watches. What is in the document now is not reviewed: only what changes from here on.
    pub fn set_live(&self, is_on: bool, personas: &[String], document_text: &str) -> Result<(), Said> {
        let party = self.workspace.party();
        if let Some(unknown) = personas.iter().find(|id| party.by_id(id).is_none()) {
            return Err(said!("experts.unknown", "This document's party has no expert “{expert}”.", expert = unknown.to_string()));
        }
        self.workspace.sidecar.ensure(self.workspace.host.as_ref(), document_text).map_err(error)?;
        LiveSettings { is_on, personas: personas.to_vec(), extra: LiveSettings::load(&self.workspace).extra }
            .save(&self.workspace)
            .map_err(|e| said!("settings.one-not-saved", "The setting could not be saved: {why}", why = e))?;
        self.live.lock().unwrap().baseline = is_on.then(|| document_text.to_string());
        Ok(())
    }

    /// Called when the author has paused: reviews what changed since the last review, if it is time.
    pub async fn live_review(&self, backend: &dyn Backend, model: &str, document_text: &str) -> Result<LiveOutcome, Said> {
        // one review at a time; a second call while one runs waits for the next pause
        if self.is_reviewing.swap(true, Ordering::SeqCst) {
            return Ok(LiveOutcome::Wait { ms: self.live.lock().unwrap().pace.pause_ms });
        }
        let settings = LiveSettings::load(&self.workspace);
        let mut state = self.live.lock().unwrap().clone();
        let outcome = live_review(&self.workspace, backend, model, &settings, &mut state, document_text).await;
        {
            // a pace set while the review ran is kept
            let mut live = self.live.lock().unwrap();
            state.pace = live.pace;
            *live = state;
        }
        self.is_reviewing.store(false, Ordering::SeqCst);
        Ok(outcome?)
    }

    pub fn scope_view(&self, document_text: &str) -> ScopeView {
        let text = self.workspace.host.read(&self.workspace.sidecar.scope_md()).unwrap_or_default();
        let check = read_check(&self.workspace);
        let today = self.workspace.host.now();
        let progress = read_plan(&self.workspace).map(|plan| {
            let (points, at) = check.map(|c| (c.points, Some(c.ts))).unwrap_or_default();
            scope_progress(&plan, document_text, self.format(), &points, at.as_deref(), today.get(..10).unwrap_or(&today))
        });
        let (plan, holds_all) = (queskat_core::scope::parse_scope(&text), queskat_core::scope::fields_hold(&text));
        ScopeView { text, template: SCOPE_TEMPLATE.to_string(), template_de: SCOPE_TEMPLATE_DE.to_string(), progress, plan, holds_all }
    }

    /// Saves the plan as the window's fields hold it: written as the markdown an author could have typed, in the
    /// language the plan is in already, or for a new one in German when the window is.
    pub fn set_scope_plan(&self, plan: &queskat_core::scope::ScopePlan, is_german: bool, document_text: &str) -> Result<(), Said> {
        let before = self.workspace.host.read(&self.workspace.sidecar.scope_md()).unwrap_or_default();
        let german = if before.trim().is_empty() { is_german } else { queskat_core::scope::is_german(&before) };
        self.set_scope(&queskat_core::scope::write_scope(plan, if german { Lang::De } else { Lang::En }), document_text)
    }

    /// Saves the author's plan.
    pub fn set_scope(&self, text: &str, document_text: &str) -> Result<(), Said> {
        let host = self.workspace.host.as_ref();
        self.workspace.sidecar.ensure(host, document_text).map_err(error)?;
        host.write(&self.workspace.sidecar.scope_md(), text).map_err(|e| said!("plan.not-saved", "The plan could not be saved: {why}", why = e))
    }

    /// Asks the model which of the planned points the document makes. Logged.
    pub async fn check_points(&self, backend: &dyn Backend, model: &str, document_text: &str) -> Result<CheckSummary, Said> {
        Ok(check_points(&self.workspace, backend, model, document_text).await?)
    }

    pub fn sources_view(&self, document_text: &str) -> SourcesView {
        let host = self.workspace.host.as_ref();
        let bibliography = load_bibliography(host, &self.workspace.sidecar, document_text);
        let cited = cited_keys(document_text, self.format());
        // a key the files do not hold is only missing when there are files to hold it
        let missing = if bibliography.files.is_empty() {
            Vec::new()
        } else {
            cited.iter().filter(|key| !bibliography.entries.iter().any(|e| !e.derived && &e.key == *key)).cloned().collect()
        };
        let checked = stored::read_as(host, &self.workspace.sidecar.verify_json(), &stored::VERIFY);
        let style = load_style(host, &self.workspace.sidecar, document_text);
        SourcesView { entries: bibliography.entries.len(), files: bibliography.files, cited: cited.len(), missing, checked, style }
    }

    /// Sets the reference style of this document's exports: a CSL file of the author's. The file is read, never written.
    pub fn set_style(&self, path: &str, document_text: &str) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        if !path.to_lowercase().ends_with(".csl") {
            return Err(said!("sources.style-is-csl", "A reference style is a .csl file, as zotero.org/styles has them."));
        }
        let text = host.read(path).map_err(|e| said!("files.this-not-read", "The file could not be read: {why}", why = e))?;
        style_title(&text).map_err(|_| said!("sources.not-a-style", "That file is not a CSL style (a .csl file, as zotero.org/styles has them)."))?;
        sidecar.ensure(host, document_text).map_err(error)?;
        save_added_style(host, sidecar, Some(path)).map_err(|e| said!("sources.style-not-saved", "The style could not be saved: {why}", why = e))
    }

    /// Back to pandoc's standard style. The file itself is left alone.
    pub fn remove_style(&self) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        if added_style(host, sidecar).is_none() {
            return Ok(());
        }
        save_added_style(host, sidecar, None).map_err(|e| said!("sources.style-not-saved", "The style could not be saved: {why}", why = e))
    }

    /// Adds a bibliography file of the author's to this document. The file is read, never written.
    pub fn add_bibliography(&self, path: &str, document_text: &str) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        if format_name(path).is_none() {
            return Err(said!("sources.format-unknown", "That is not a bibliography format the editor reads: .bib, .json (CSL), .ris or .nbib."));
        }
        host.read(path).map_err(|e| said!("files.this-not-read", "The file could not be read: {why}", why = e))?;
        let mut files = added_files(host, sidecar);
        if load_bibliography(host, sidecar, document_text).files.iter().any(|known| known.path == path) {
            return Ok(());
        }
        files.push(path.to_string());
        sidecar.ensure(host, document_text).map_err(error)?;
        save_added_files(host, sidecar, &files).map_err(|e| said!("sources.files-not-saved", "The list of files could not be saved: {why}", why = e))
    }

    /// Takes a file the author added out of the list again. The file itself is left alone.
    pub fn remove_bibliography(&self, path: &str) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let files: Vec<String> = added_files(host, sidecar).into_iter().filter(|known| known != path).collect();
        save_added_files(host, sidecar, &files).map_err(|e| said!("sources.files-not-saved", "The list of files could not be saved: {why}", why = e))
    }

    /// The references in the document's bibliography files that hold every word of the query.
    pub fn search_bibliography(&self, query: &str, document_text: &str) -> Vec<Hit> {
        search(&load_bibliography(self.workspace.host.as_ref(), &self.workspace.sidecar, document_text).entries, query, 15)
    }

    /// The sources whose keys are proposed while a citation is typed (`cite_keys`): from the document's
    /// own bibliography files and from the author's running Zotero, where Better BibTeX knows its keys.
    pub async fn cite_keys(&self, typed: &str, document_text: &str) -> Vec<Hit> {
        let own = self.search_bibliography(typed, document_text);
        let zotero = queskat_backends::lookup::better_bibtex_search(typed, MOST_KEYS).await.unwrap_or_default();
        cite_keys(own, zotero, typed)
    }

    /// The author's running Zotero first (through Better BibTeX, which knows the citekeys, else its own API); their bibliography files when Zotero is not reachable.
    pub async fn search_sources(&self, query: &str, document_text: &str) -> SourceHits {
        let zotero = match queskat_backends::lookup::better_bibtex_search(query, 15).await {
            Some(hits) => Some(hits),
            None => queskat_backends::lookup::zotero_search(query, 15).await,
        };
        match zotero {
            Some(hits) => SourceHits { from: "zotero".into(), hits },
            None => SourceHits { from: "bibliography".into(), hits: self.search_bibliography(query, document_text) },
        }
    }

    /// Makes a PDF or Word file of the document with pandoc. `zotero` is what the author's Zotero holds for the
    /// cited keys, as CSL JSON; without it only the document's bibliography files are used.
    /// With `pdf.whole_project`, for a file of a project, the export is of all its files in their order.
    pub fn export_document(&self, format: FileFormat, target: &str, document_text: &str, zotero: Option<&str>, pdf: &PdfChoice) -> Result<DocumentExport, Said> {
        if self.format() == Format::Latex {
            return Err(NO_LATEX_EXPORT.into());
        }
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        export::check_target(format, target, &sidecar.document)?;
        let whole = self.whole_text(pdf, document_text)?;
        let (document_text, folder) = whole.as_ref().map_or((document_text, sidecar.folder.as_str()), |whole| (whole.paged.as_str(), whole.folder.as_str()));
        let tools = export::local_tools();
        let engine = pdf.engine.as_ref().or(tools.pdf_engines.first());
        if let Some(chosen) = engine.filter(|chosen| !tools.pdf_engines.contains(chosen)) {
            return Err(said!("programs.not-installed", "{program} is not installed on this computer.", program = chosen.to_string()));
        }
        let engine = engine.and_then(|name| export::find_program(name).map(|path| (name.as_str(), path.to_string_lossy().into_owned())));
        if format == FileFormat::Pdf && engine.is_none() && tools.has_pandoc {
            return Err(said!(
                "export.no-pdf-program-word-works",
                "A PDF needs a program that typesets it, and none is installed: a LaTeX distribution (TeX Live, MacTeX, MiKTeX) or Typst. Word export works without."
            ));
        }
        // what Zotero gave is pandoc's to read for this one export: in a temporary file, so that an export
        // makes no folder for the AI's record beside a document that was never put to the AI
        let kept = std::env::temp_dir().join(format!("queskat-export-{}-{}.json", std::process::id(), host.new_id()));
        let kept = kept.to_string_lossy().into_owned();
        let used = export::references(&export::bibliography_of(&self.workspace, document_text), document_text, zotero.map(|csl| (kept.as_str(), csl)));
        // a style the document names is pandoc's to read; one chosen here is handed over, if it can be read
        let style = load_style(host, sidecar, document_text);
        // with none chosen and none named, the editor's own: in a temporary file, as everything else pandoc is handed
        let built_in = style.is_none().then(|| std::env::temp_dir().join(format!("queskat-export-{}-{}.csl", std::process::id(), host.new_id())));
        let built_in = built_in.map(|file| file.to_string_lossy().into_owned());
        let style = style.filter(|style| !style.is_from_document);
        if let Some(Style { name, error: Some(why), .. }) = &style {
            return Err(said!(
                "sources.style-unusable",
                "The reference style {name} {why}. Choose another in the Sources tab, or take it off there.",
                name = name.to_string(),
                why = why.to_string()
            ));
        }
        let mut args = export::pandoc_args(
            format,
            target,
            folder,
            &used.files,
            engine.as_ref().map(|(name, path)| (*name, path.as_str())),
            pdf.paper,
            style.as_ref().map(|s| s.path.as_str()).or(built_in.as_deref()),
        );
        // the document's language (for hyphenation) and, for a PDF, the layout the author chose: in a file of
        // its own, so that what the document's front matter says comes first
        // a Word file has no typesetter to tell: its layout is in the styles of a Word file pandoc is shown
        let temporary = |ending: &str| std::env::temp_dir().join(format!("queskat-export-{}-{}.{ending}", std::process::id(), host.new_id()));
        let mut styles_made = None;
        if format == FileFormat::Docx {
            let template = pdf.word_template.trim();
            let styles = if template.is_empty() {
                let made = temporary("docx");
                std::fs::write(&made, word::reference_doc(&pdf.layout, pdf.paper)?)
                    .map_err(|e| said!("word.styles-not-written", "The Word styles could not be written: {why}", why = e))?;
                styles_made.insert(made).to_string_lossy().into_owned()
            } else if std::path::Path::new(template).is_file() {
                template.to_string()
            } else {
                return Err(said!(
                    "export.template-gone",
                    "The Word template {template} is not there any more. Choose another in the export dialog, or take it off.",
                    template = template.to_string()
                ));
            };
            args.extend(["--reference-doc".to_string(), styles]);
            if pdf.layout.numbered {
                args.push("--number-sections".into());
            }
        }
        let layout = if format == FileFormat::Pdf { pdf.layout.clone() } else { export::Layout::default() };
        let metadata = temporary("yaml");
        let written = std::fs::write(&metadata, layout.metadata(&self.workspace.language))
            .map_err(|e| said!("export.settings-not-written", "The export's settings could not be written: {why}", why = e));
        if let (Err(_), Some(styles)) = (&written, &styles_made) {
            let _ = std::fs::remove_file(styles);
        }
        written?;
        args.extend(["--metadata-file".to_string(), metadata.to_string_lossy().into_owned()]);
        let handed = built_in.as_ref().map_or(Ok(()), |file| {
            std::fs::write(file, export::BUILT_IN_STYLE).map_err(|e| said!("export.style-not-handed", "The reference style could not be handed to the export: {why}", why = e))
        });
        let made = match (handed, zotero.map(|csl| std::fs::write(&kept, csl))) {
            (Err(e), _) => Err(e),
            (_, Some(Err(e))) => Err(said!("export.zotero-not-handed", "The references from Zotero could not be handed to the export: {why}", why = e)),
            _ => Ok(export::run_pandoc(&export::with_references_heading(document_text, &self.workspace.language, whole.is_some()), folder, &args)?),
        };
        let _ = std::fs::remove_file(&metadata);
        let _ = std::fs::remove_file(&kept);
        if let Some(file) = &built_in {
            let _ = std::fs::remove_file(file);
        }
        if let Some(styles) = &styles_made {
            let _ = std::fs::remove_file(styles);
        }
        let warnings = made?;
        // Typst sets what it has no typeface for in another one and says nothing; a LaTeX stops, and its words were passed on above
        let missing_fonts = if matches!((format, &engine), (FileFormat::Pdf, Some(("typst", _)))) { export::fonts_not_here(&layout.fonts()) } else { Vec::new() };
        Ok(DocumentExport {
            path: target.to_string(),
            cited: cited_keys(document_text, Format::Markdown).len(),
            from_zotero: used.from_zotero,
            missing: used.missing,
            warnings,
            missing_fonts,
        })
    }

    /// How this project's exports are set, when that was ever chosen here: a call for papers asks for a
    /// layout per document, not per computer. What cannot be read counts as never chosen.
    pub fn export_choice(&self) -> Option<PdfChoice> {
        let project = Project::load(self.workspace.host.as_ref(), &self.workspace.sidecar);
        project.export.and_then(|kept| serde_json::from_value(kept).ok())
    }

    /// Keeps how this project's exports are set, with the project's settings.
    pub fn keep_export_choice(&self, choice: &PdfChoice) -> Result<(), Said> {
        // what is exported, the document or the whole project, is chosen each time and not kept
        let kept = PdfChoice { layout: choice.layout.within_limits(), whole_project: false, ..choice.clone() };
        self.change_project(|project| {
            project.export = Some(serde_json::to_value(&kept).map_err(error)?);
            Ok(())
        })
    }

    /// All files of the project as one text, when the export is to be of the whole project.
    fn whole_text(&self, pdf: &PdfChoice, document_text: &str) -> Result<Option<project_files::Whole>, Said> {
        match &self.project {
            Some(project) if pdf.whole_project => project_files::whole(self.workspace.host.as_ref(), project, Some((&self.workspace.sidecar.document, document_text))).map(Some),
            _ => Ok(None),
        }
    }

    /// For a file of a project: the project's name, the number of its files, and where an export
    /// of the whole would go (PDF, Word). None for a document on its own.
    pub fn whole_export(&self) -> Option<WholeExport> {
        let project = self.project.as_deref()?;
        let files = project_files::members(self.workspace.host.as_ref(), project).ok()?.len();
        let name = queskat_core::project_file::ProjectFile::name_of(project).to_string();
        let target = |format: FileFormat| {
            std::path::Path::new(&queskat_core::sidecar::Sidecar::for_document(project).folder).join(format!("{name}.{}", format.extension())).to_string_lossy().into_owned()
        };
        Some(WholeExport { pdf: target(FileFormat::Pdf), docx: target(FileFormat::Docx), name, files })
    }

    /// The export with the references looked up in the author's Zotero, when it is running.
    pub async fn export_document_online(&self, format: FileFormat, target: &str, document_text: &str, pdf: &PdfChoice) -> Result<DocumentExport, Said> {
        // refused before anything is asked of Zotero
        if self.format() == Format::Latex {
            return Err(NO_LATEX_EXPORT.into());
        }
        // of the whole project, the keys every file cites
        let whole = self.whole_text(pdf, document_text)?;
        let document_text_cited = whole.as_ref().map_or(document_text, |whole| whole.text.as_str());
        let cited: Vec<String> = cited_keys(document_text_cited, self.format()).into_iter().collect();
        let zotero = queskat_backends::lookup::better_bibtex_export(&cited).await;
        self.export_document(format, target, document_text, zotero.as_ref().map(|(csl, _)| csl.as_str()), pdf)
    }

    /// Where a preview is made: in the system's folder for temporary files, never beside the document.
    /// One file per document and kind, so a viewer that has it open shows the next preview in its place.
    pub fn preview_target(&self, format: FileFormat) -> String {
        let sidecar = &self.workspace.sidecar;
        let stem = sidecar.name.rsplit_once('.').map_or(sidecar.name.as_str(), |(stem, _)| stem);
        let folder = std::env::temp_dir().join("queskat-preview").join(queskat_core::sidecar::Sidecar::project_key(&sidecar.document));
        folder.join(format!("{stem}.{}", format.extension())).to_string_lossy().into_owned()
    }

    /// The document as the export would make it, in a temporary file: to look at a layout before anything is written beside the document.
    pub async fn preview_document_online(&self, format: FileFormat, document_text: &str, pdf: &PdfChoice) -> Result<DocumentExport, Said> {
        let mut target = self.preview_target(format);
        if let (true, Some(whole)) = (pdf.whole_project, self.whole_export()) {
            // a file of its own, so that a viewer showing the one document's preview keeps it
            target = std::path::Path::new(&target).with_file_name(format!("{}.{}", whole.name, format.extension())).to_string_lossy().into_owned();
        }
        if let Some(folder) = std::path::Path::new(&target).parent() {
            std::fs::create_dir_all(folder).map_err(|e| said!("export.preview-not-made", "The preview could not be made: {why}", why = e))?;
        }
        self.export_document_online(format, &target, document_text, pdf).await
    }

    /// Where an export goes when the author does not choose: beside the document, under its name.
    pub fn export_target(&self, format: FileFormat) -> String {
        let sidecar = &self.workspace.sidecar;
        let stem = sidecar.name.rsplit_once('.').map_or(sidecar.name.as_str(), |(stem, _)| stem);
        std::path::Path::new(&sidecar.folder).join(format!("{stem}.{}", format.extension())).to_string_lossy().into_owned()
    }

    /// Checks every reference against Crossref (or a stand-in) and keeps the result. No AI is involved, so nothing is logged.
    pub async fn check_references(&self, references: &dyn References, document_text: &str) -> Result<VerifyFile, Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let bibliography = load_bibliography(host, sidecar, document_text);
        if bibliography.entries.is_empty() {
            return Err(said!("sources.nothing-to-check", "There are no references to check: add a bibliography file first."));
        }
        let rows = check_references(&bibliography.entries, references).await;
        if rows.iter().all(|row| row.status == Status::Error) {
            return Err(said!("sources.check-failed", "The check could not be made: {why}", why = rows[0].detail.clone().unwrap_or_default().to_string()));
        }
        let file = VerifyFile { ts: host.now(), rows, extra: Default::default() };
        sidecar.ensure(host, document_text).map_err(error)?;
        stored::write(host, &sidecar.verify_json(), &stored::VERIFY, &file).map_err(|e| said!("sources.result-not-saved", "The result could not be saved: {why}", why = e))?;
        Ok(file)
    }

    /// The reference check against Crossref itself, a few references at a time.
    pub async fn check_references_part_online(&self, document_text: &str, from: usize, is_cited_only: bool) -> Result<CheckedPart, Said> {
        self.check_references_part(&queskat_backends::lookup::Crossref::default(), document_text, from, is_cited_only).await
    }

    /// One step of the reference check: the next few references from `from` on, of all the files hold or of those the document cites.
    /// What is found is kept after every step, so the window can count along, and a check that is stopped keeps what it had. The step that
    /// begins at 0 starts the result anew.
    pub async fn check_references_part(&self, references: &dyn References, document_text: &str, from: usize, is_cited_only: bool) -> Result<CheckedPart, Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let bibliography = load_bibliography(host, sidecar, document_text);
        let cited = cited_keys(document_text, self.format());
        let entries: Vec<_> = bibliography.entries.into_iter().filter(|entry| !is_cited_only || (!entry.derived && cited.contains(&entry.key))).collect();
        if entries.is_empty() {
            return Err(if is_cited_only {
                "None of the references the document cites is in a bibliography file."
            } else {
                "There are no references to check: add a bibliography file first."
            }
            .into());
        }
        let total = entries.len();
        let part = &entries[from.min(total)..(from + CHECK_STEP).min(total)];
        let found = check_references(part, references).await;
        let mut rows = if from == 0 { Vec::new() } else { stored::read_as::<VerifyFile>(host, &sidecar.verify_json(), &stored::VERIFY).map(|file| file.rows).unwrap_or_default() };
        if from == 0 && found.iter().all(|row| row.status == Status::Error) {
            return Err(said!("sources.check-failed", "The check could not be made: {why}", why = found[0].detail.clone().unwrap_or_default().to_string()));
        }
        rows.extend(found);
        let file = VerifyFile { ts: host.now(), rows, extra: Default::default() };
        sidecar.ensure(host, document_text).map_err(error)?;
        stored::write(host, &sidecar.verify_json(), &stored::VERIFY, &file).map_err(|e| said!("sources.result-not-saved", "The result could not be saved: {why}", why = e))?;
        Ok(CheckedPart { checked: file, total })
    }

    /// Takes over the AI log of a document that is no longer where the log lies: the author says this is that
    /// document, renamed (the log is in this folder) or moved here without it (the log is in `folder`).
    pub fn adopt(&self, name: &str, folder: Option<&str>) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let there = match folder {
            // only a folder the editor kept a log in itself: nothing else is looked into on the window's word
            Some(folder) if self.projects.as_deref().is_some_and(|projects| known_folders(host, projects).iter().any(|known| known == folder)) => {
                queskat_core::sidecar::Sidecar::for_document(&format!("{}/{name}", folder.trim_end_matches(['/', '\\'])))
            }
            Some(_) => return Err(said!("log.no-orphan", "This folder has no AI log for {name} without its document.", name = name.to_string())),
            None => sidecar.clone(),
        };
        let (from, _) = there
            .orphans(host)
            .into_iter()
            .find(|(other, _)| other.name == name)
            .ok_or_else(|| said!("log.no-orphan", "This folder has no AI log for {name} without its document.", name = name.to_string()))?;
        sidecar.adopt(host, &from).map_err(|e| said!("log.not-taken-over", "The AI log could not be taken over: {why}", why = e))?;
        sidecar.take_settings(host, &self.elsewhere(&from.document));
        Ok(())
    }

    /// The sidecar of this project's document at another place, with its settings where the editor keeps them.
    fn elsewhere(&self, document: &str) -> queskat_core::sidecar::Sidecar {
        let sidecar = queskat_core::sidecar::Sidecar::for_document(document);
        match &self.projects {
            Some(projects) => sidecar.with_project(&format!("{projects}/{}", queskat_core::sidecar::Sidecar::project_key(document))),
            None => sidecar,
        }
    }

    /// What belongs to this project besides text and log: linked files, and its own settings.
    pub fn project_view(&self) -> ProjectView {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let project = Project::load(host, sidecar);
        let files = project
            .files
            .iter()
            .map(|file| {
                let text = host.read(&file.readable(sidecar)).ok().filter(|_| host.exists(&file.path));
                let chars = text.as_deref().map_or(0, |t| t.trim().chars().count());
                LinkedFileView {
                    path: file.path.clone(),
                    name: file.name().to_string(),
                    personas: file.personas.clone(),
                    is_missing: text.is_none(),
                    chars,
                    is_cut: chars > LONGEST_FILE,
                    is_converted: file.text.is_some(),
                }
            })
            .collect();
        ProjectView { files, overrides: Project { files: Vec::new(), document: String::new(), ..project }, folder: sidecar.settings_dir() }
    }

    fn change_project(&self, change: impl FnOnce(&mut Project) -> Result<(), Said>) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let mut project = Project::load(host, sidecar);
        change(&mut project)?;
        project.save(host, sidecar).map_err(|e| said!("project.settings-not-saved", "The project's settings could not be saved: {why}", why = e))
    }

    /// Links a file of the author's as background knowledge: for these experts, or for everyone when none is named.
    /// Linking it again changes who gets it. Only its path is kept; the file stays where it is and is read when the AI is asked.
    pub fn link_file(&self, path: &str, personas: &[String]) -> Result<(), Said> {
        let host = self.workspace.host.as_ref();
        if picture::same_file(path, &self.workspace.sidecar.document) {
            return Err(said!("linked.is-document", "That is the document itself; the AI reads it anyway."));
        }
        // a Word file or a PDF is read once now; the editor keeps what it says and passes that on
        let kind = linked::kind_of(path);
        let copy = if kind == linked::Kind::Text {
            host.read(path).map_err(|_| {
                format!(
                    "{path} cannot be read as text. Linked files are text: markdown, .txt, .csv, .bib and the like, or a Word file (.docx, .odt, .rtf) or a PDF with text in it."
                )
            })?;
            None
        } else {
            let text = linked::text_of(path, kind)?;
            let copy = Session::copy_name(path);
            host.write(&format!("{}/linked/{copy}", self.workspace.sidecar.settings_dir()), &text).map_err(|e| format!("The text of {path} could not be kept: {e}"))?;
            Some(copy)
        };
        let party = self.workspace.party();
        if let Some(unknown) = personas.iter().find(|id| party.by_id(id).is_none()) {
            return Err(said!("experts.unknown", "This document's party has no expert “{expert}”.", expert = unknown.to_string()));
        }
        self.change_project(|project| {
            match project.files.iter_mut().find(|file| file.path == path) {
                Some(file) => (file.personas, file.text) = (personas.to_vec(), copy),
                None => project.files.push(LinkedFile { path: path.to_string(), personas: personas.to_vec(), text: copy }),
            }
            Ok(())
        })
    }

    /// How this document would name a picture of the author's: by its way from the document's folder.
    pub fn picture(&self, path: &str) -> Result<picture::Picture, Said> {
        if self.format() == Format::Latex {
            picture::check_for_latex(path)?;
            return picture::seen_from(&self.pictures_from(), path).for_latex();
        }
        picture::check(path)?;
        Ok(picture::seen_from(&self.workspace.sidecar.folder, path))
    }

    /// The folder pictures are named from: the document's, and for a file of a LaTeX document
    /// its main file's, since LaTeX looks for every picture from there.
    fn pictures_from(&self) -> String {
        if self.format() != Format::Latex {
            return self.workspace.sidecar.folder.clone();
        }
        let whole = queskat_core::latex::whole(self.workspace.host.as_ref(), &self.workspace.sidecar.document, &self.saved.lock().unwrap());
        if whole.root == self.workspace.sidecar.document {
            self.workspace.sidecar.folder.clone()
        } else {
            project_files::native(&whole.folder)
        }
    }

    /// A LaTeX document as a whole: its main file, the files that one takes in, and their words together. None for markdown.
    pub fn latex_view(&self, document_text: &str) -> Option<LatexView> {
        if self.format() != Format::Latex {
            return None;
        }
        let document = &self.workspace.sidecar.document;
        let whole = queskat_core::latex::whole(self.workspace.host.as_ref(), document, document_text);
        let is_main = whole.root == *document;
        let text = whole.text();
        let loads_graphicx = text.contains("graphicx") || queskat_core::latex::class(&whole.parts[0].text).is_some_and(|class| CLASSES_WITH_GRAPHICX.contains(&class.as_str()));
        Some(LatexView {
            main: picture::relative(&self.workspace.sidecar.folder, &whole.root).unwrap_or_else(|| whole.root.clone()),
            is_main,
            files: whole.parts.iter().map(|part| picture::relative(&whole.folder, &part.path).unwrap_or_else(|| part.path.clone())).collect(),
            words: whole.parts.iter().map(|part| count_text_words(&part.text, Format::Latex)).sum(),
            missing: whole.missing,
            needs_graphicx: !loads_graphicx,
        })
    }

    /// The hints on the open LaTeX file: the editor's own (what does not match, what leads nowhere,
    /// read against the whole document and its bibliography) and, where asked for and installed,
    /// ChkTeX's. None for a markdown document.
    pub fn latex_hints(&self, document_text: &str, with_chktex: bool) -> Option<LatexHints> {
        if self.format() != Format::Latex {
            return None;
        }
        let host = self.workspace.host.as_ref();
        let document = &self.workspace.sidecar.document;
        let whole = queskat_core::latex::whole(host, document, document_text);
        let labels_elsewhere: Vec<(String, String)> = whole
            .parts
            .iter()
            .filter(|part| part.path != *document)
            .flat_map(|part| {
                let file = picture::relative(&whole.folder, &part.path).unwrap_or_else(|| part.path.clone());
                queskat_core::latexcheck::labels(&part.text).into_iter().map(move |label| (label, file.clone()))
            })
            .collect();
        let sources = self.sources_view(document_text);
        // LaTeX looks for a picture from the main file's folder, and tries the endings its engine can set
        let has_picture = |name: &str| {
            let path = queskat_core::latex::joined(&whole.folder, name);
            let has_ending = name.rsplit(['/', '\\']).next().is_some_and(|file| file.contains('.'));
            host.exists(&path) || (!has_ending && ["pdf", "png", "jpg", "jpeg", "eps"].iter().any(|ending| host.exists(&format!("{path}.{ending}"))))
        };
        let says_where_pictures_are = whole.text().contains("\\graphicspath");
        let known = queskat_core::latexcheck::Known {
            labels_elsewhere: &labels_elsewhere,
            unknown_keys: (!sources.files.is_empty()).then_some(&sources.missing[..]),
            missing_files: &whole.missing,
            has_picture: (!says_where_pictures_are).then_some(&has_picture),
        };
        let mut hints = queskat_core::latexcheck::check(document_text, &known);
        let from_chktex = if with_chktex { build::chktex(document_text, &self.workspace.sidecar.folder) } else { None };
        let chktex = if !with_chktex {
            "off"
        } else if from_chktex.is_some() {
            "ran"
        } else {
            "none"
        };
        hints.extend(from_chktex.unwrap_or_default());
        // in the order of the text; in one line the editor's own before ChkTeX's remarks on style
        hints.sort_by_key(|hint| (hint.line, hint.rule == "chktex", hint.from));
        Some(LatexHints { hints, chktex })
    }

    /// What there is to build the PDF with, the engine the document asks for, and where the PDF goes.
    pub fn build_setup(&self, document_text: &str) -> Result<BuildSetup, Said> {
        let document = self.latex_view(document_text).ok_or_else(|| said!("build.only-latex", "Only a LaTeX document is built; a markdown document is exported."))?;
        let whole = queskat_core::latex::whole(self.workspace.host.as_ref(), &self.workspace.sidecar.document, document_text);
        let tools = build::tools();
        let engine = build::engine_for(&whole.parts[0].text, &whole.text(), &tools.engines);
        let pdf = std::path::Path::new(&project_files::native(&whole.root)).with_extension("pdf").to_string_lossy().into_owned();
        Ok(BuildSetup { tools, engine, pdf, document })
    }

    /// Builds the PDF of this LaTeX document with the LaTeX on the computer, beside its main file
    /// (`build`). `engine` is the author's choice; None for the one the document asks for. LaTeX
    /// reads the files on disk: a document with unsaved changes is refused, the window saves first.
    pub fn build_pdf(&self, document_text: &str, engine: Option<&str>) -> Result<build::Built, Said> {
        let setup = self.build_setup(document_text)?;
        if *self.saved.lock().unwrap() != document_text {
            return Err(said!("build.unsaved-changes", "The document has changes that are not saved, and LaTeX builds from the file. Save it, then build."));
        }
        if !setup.document.missing.is_empty() {
            let (files, main) = (setup.document.missing.join(", "), &setup.document.main);
            return Err(if setup.document.missing.len() == 1 {
                said!(
                    "build.file-missing",
                    "The document takes in {file}, and that file is not there. LaTeX looks for files from the folder of the main file ({main}).",
                    file = files,
                    main = main
                )
            } else {
                said!(
                    "build.files-missing",
                    "The document takes in {files}, and those files are not there. LaTeX looks for files from the folder of the main file ({main}).",
                    files = files,
                    main = main
                )
            });
        }
        let chosen = match engine {
            Some(engine) if !setup.tools.engines.iter().any(|here| here == engine) => {
                return Err(said!("programs.not-installed", "{program} is not installed on this computer.", program = engine.to_string()))
            }
            Some(engine) => engine.to_string(),
            None => setup.engine.clone().ok_or(build::NO_LATEX)?,
        };
        let main = std::path::Path::new(&setup.pdf).with_extension("tex").to_string_lossy().into_owned();
        build::build(&main, &chosen, engine.is_some(), &self.build_stop)
    }

    /// Stops the build that is running, if one is.
    pub fn stop_build(&self) {
        self.build_stop.store(true, Ordering::SeqCst);
    }

    /// A picture the text names, as the view draws it (`picture::shown`).
    pub fn picture_shown(&self, way: &str) -> Option<String> {
        picture::shown(&self.workspace.sidecar.folder, way)
    }

    /// Copies a picture into `images/` beside the document; the picture itself stays where and as it is.
    pub fn copy_picture(&self, path: &str) -> Result<picture::Picture, Said> {
        if self.format() == Format::Latex {
            picture::check_for_latex(path)?;
            return picture::copy_beside(&self.pictures_from(), &self.pictures_folder(), path)?.for_latex();
        }
        picture::copy_beside(&self.workspace.sidecar.folder, &self.pictures_folder(), path)
    }

    /// The folder beside the document that copies of pictures go into: `images`, or what the author named for this project.
    pub fn pictures_folder(&self) -> String {
        Project::load(self.workspace.host.as_ref(), &self.workspace.sidecar)
            .pictures_folder
            .and_then(|name| picture::folder_name(&name).ok())
            .unwrap_or_else(|| picture::FOLDER.to_string())
    }

    /// Names the folder for this project's pictures. What is in the old folder stays there, and the text is not touched.
    pub fn set_pictures_folder(&self, name: &str) -> Result<(), Said> {
        let name = picture::folder_name(name)?;
        self.change_project(|project| {
            project.pictures_folder = (name != picture::FOLDER).then_some(name);
            Ok(())
        })
    }

    /// Saves a picture that came without a file (from the clipboard) beside the document, and returns it as the document names it.
    pub fn paste_picture(&self, kind: &str, content: &[u8]) -> Result<picture::Picture, Said> {
        let day: String = self.workspace.host.now().chars().take(10).collect();
        if self.format() == Format::Latex {
            picture::check_kind_for_latex(kind)?;
            return picture::save_beside(&self.pictures_from(), &self.pictures_folder(), kind, content, &day)?.for_latex();
        }
        picture::save_beside(&self.workspace.sidecar.folder, &self.pictures_folder(), kind, content, &day)
    }

    /// Where the editor keeps the text of a linked Word file or PDF: in the project's folder, under the file's name.
    fn copy_name(path: &str) -> String {
        let name: String =
            path.rsplit(['/', '\\']).next().unwrap_or("file").chars().map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }).take(60).collect();
        format!("{name}-{}.txt", queskat_core::sidecar::content_hash(path))
    }

    /// Linked Word files and PDFs that changed since the editor read them are read again. One that
    /// cannot be read now keeps the text it had. Returns how many were read again.
    pub fn refresh_linked(&self) -> usize {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let changed = |path: &str| std::fs::metadata(path).and_then(|file| file.modified()).ok();
        let mut read_again = 0;
        for file in Project::load(host, &self.workspace.sidecar).files {
            if file.text.is_none() {
                continue;
            }
            let copy = &file.readable(sidecar);
            let is_newer = match (changed(&file.path), changed(copy)) {
                (Some(source), Some(kept)) => source > kept,
                (Some(_), None) => true,
                _ => false,
            };
            if is_newer {
                if let Ok(text) = linked::text_of(&file.path, linked::kind_of(&file.path)) {
                    read_again += usize::from(host.write(copy, &text).is_ok());
                }
            }
        }
        read_again
    }

    pub fn unlink_file(&self, path: &str) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        if let Some(file) = Project::load(host, sidecar).files.iter().find(|file| file.path == path && file.text.is_some()) {
            let _ = host.remove(&file.readable(sidecar));
        }
        self.change_project(|project| {
            project.files.retain(|file| file.path != path);
            Ok(())
        })
    }

    /// What this project sets differently from the general settings: languages, the form of the reports, the pace of live review, and its AI.
    /// The linked files are not touched.
    pub fn set_overrides(&self, overrides: Project) -> Result<(), Said> {
        let word = |value: Option<String>, allowed: &[&str]| value.filter(|v| allowed.contains(&v.as_str()));
        self.change_project(|project| {
            project.writing_language = word(overrides.writing_language, &["document", "en", "de"]);
            project.ai_language = word(overrides.ai_language, &["auto", "en", "de"]);
            project.disclosure_language = word(overrides.disclosure_language, &["document", "en", "de"]);
            project.report_extent = word(overrides.report_extent, preferences::REPORT_EXTENTS);
            project.report_threshold = word(overrides.report_threshold, preferences::REPORT_THRESHOLDS);
            project.report_detail = word(overrides.report_detail, preferences::REPORT_DETAILS);
            project.live_pause_seconds = overrides.live_pause_seconds;
            project.live_gap_seconds = overrides.live_gap_seconds;
            project.live_per_hour = overrides.live_per_hour;
            project.live_hints = overrides.live_hints;
            project.ai = match overrides.ai {
                Some(ai) if !["anthropic", "openai-compatible", "claude-code"].contains(&ai.backend.as_str()) => {
                    return Err(said!("ai.provider-unknown", "The editor knows no provider “{provider}”.", provider = ai.backend.to_string()))
                }
                Some(ai) if ai.model.trim().is_empty() => return Err(said!("ai.project-needs-model", "A project's own AI needs a model.")),
                Some(ai) => Some(queskat_core::project::ProjectAi { model: ai.model.trim().to_string(), base_url: ai.base_url.trim().to_string(), ..ai }),
                None => None,
            };
            Ok(())
        })
    }

    /// The AI this project is written with: its own if it has one, else the general one.
    pub fn settings_here(&self, general: BackendSettings) -> BackendSettings {
        match Project::load(self.workspace.host.as_ref(), &self.workspace.sidecar).ai {
            Some(ai) => BackendSettings { backend: ai.backend, model: ai.model, base_url: ai.base_url, max_tokens: ai.max_tokens },
            None => general,
        }
    }

    /// The general preferences with what this project sets for itself.
    pub fn preferences_here(&self, general: &preferences::Preferences) -> preferences::Preferences {
        let project = Project::load(self.workspace.host.as_ref(), &self.workspace.sidecar);
        let mut here = general.clone();
        here.writing_language = project.writing_language.unwrap_or(here.writing_language);
        here.ai_language = project.ai_language.unwrap_or(here.ai_language);
        here.disclosure_language = project.disclosure_language.unwrap_or(here.disclosure_language);
        here.report_extent = project.report_extent.unwrap_or(here.report_extent);
        here.report_threshold = project.report_threshold.unwrap_or(here.report_threshold);
        here.report_detail = project.report_detail.unwrap_or(here.report_detail);
        here.live_pause_seconds = project.live_pause_seconds.unwrap_or(here.live_pause_seconds);
        here.live_gap_seconds = project.live_gap_seconds.unwrap_or(here.live_gap_seconds);
        here.live_per_hour = project.live_per_hour.unwrap_or(here.live_per_hour);
        here.live_hints = project.live_hints.unwrap_or(here.live_hints);
        here.within_limits()
    }

    /// Rewords what an expert is told, in this project. The assist-only rules are not part of it and stay as they are.
    /// For an expert that comes with the editor, an empty text (or the standard one) brings the standard back.
    pub fn set_prompt(&self, id: &str, prompt: &str) -> Result<(), Said> {
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let prompt = prompt.trim();
        let failed = |e: std::io::Error| said!("experts.not-saved", "The expert could not be saved: {why}", why = e);
        if prompt.chars().count() > 20_000 {
            return Err(said!("experts.prompt-too-long", "That is too long for what an expert is told: at most 20,000 characters. Longer material belongs in a linked file."));
        }
        match queskat_core::personas::standard_prompt(id) {
            Some(standard) => {
                let file = format!("{}/{id}.md", sidecar.prompts_dir());
                if prompt.is_empty() || prompt == standard.trim() {
                    if host.exists(&file) {
                        Ok(host.remove(&file).map_err(failed)?)
                    } else {
                        Ok(())
                    }
                } else {
                    Ok(host.write(&file, &format!("{prompt}\n")).map_err(failed)?)
                }
            }
            None => {
                let file = format!("{}/{id}.md", sidecar.party_dir());
                let before = host.read(&file).map_err(|_| said!("experts.unknown", "This document's party has no expert “{expert}”.", expert = id.to_string()))?;
                if prompt.is_empty() {
                    return Err(said!("experts.own-needs-focus", "An expert of your own needs a few words on what they look at."));
                }
                let after = queskat_core::personas::with_prompt(&before, prompt).ok_or_else(|| said!("experts.file-not-read", "The expert's file cannot be read."))?;
                Ok(host.write(&file, &after).map_err(failed)?)
            }
        }
    }

    /// Moves or renames the document, and its AI log, notes and settings with it. The text given is what is written.
    /// The pictures a move to `target` would leave behind: the text names them by a way from the document's folder.
    pub fn pictures_to_move(&self, target: &str, document_text: &str) -> picture::ToMove {
        picture::to_move(document_text, self.format(), &self.workspace.sidecar.folder, &self.moved_folder(target))
    }

    /// The folder a move to `target` takes the document to, as far as its pictures go. A file of
    /// a LaTeX document that is not its main file names its pictures from the main file's folder,
    /// and a move changes nothing about them: for such a file it is the folder it is in.
    fn moved_folder(&self, target: &str) -> String {
        if self.format() == Format::Latex && self.pictures_from() != self.workspace.sidecar.folder {
            return self.workspace.sidecar.folder.clone();
        }
        queskat_core::sidecar::Sidecar::for_document(target).folder
    }

    /// Moves the document as `move_document` does, and sees to the pictures it names from its folder:
    /// they are copied along, or the text names them from the new place. That is the one change to
    /// the manuscript the editor makes itself, and only when the author chose it for this move.
    /// Returns the text as it is at the new place.
    pub fn move_with_pictures(&self, target: &str, document_text: &str, along: picture::Along) -> Result<String, Said> {
        let (text, copies) = picture::carried(document_text, self.format(), &self.workspace.sidecar.folder, &self.moved_folder(target), along);
        self.move_document(target, &text)?;
        picture::copy_all(&copies).map_err(|e| said!("move.pictures-not-all", "The document is at its new place, but not all of its pictures: {why}", why = e))?;
        Ok(text)
    }

    pub fn move_document(&self, target: &str, document_text: &str) -> Result<(), Said> {
        // the new place in the spelling it will be opened by, so its settings are found there
        let target = &project_files::native(target);
        let (host, sidecar) = (self.workspace.host.as_ref(), &self.workspace.sidecar);
        let to = self.elsewhere(target);
        // the same file under another spelling too: written there and removed here, it would be gone
        if std::path::Path::new(target) == std::path::Path::new(&sidecar.document) || host.same_file(target, &sidecar.document) {
            return Err(said!("move.already-there", "That is where the document already is."));
        }
        // a document stays what it is written in: a new name does not make markdown of LaTeX
        if self.format() == Format::Latex {
            if Format::of(target) != Format::Latex {
                return Err(said!("move.needs-tex", "The document is LaTeX: it needs a name that ends in .tex."));
            }
        } else if !project_files::is_markdown(target) {
            return Err(said!("move.needs-md", "The document needs a name that ends in .md."));
        }
        if host.exists(&to.dir()) {
            return Err(format!("{} has an AI log of its own there. Choose another name, so that neither log is lost.", to.name).into());
        }
        // the new file first, then the log, the old file last: whatever fails, nothing is lost
        // the file keeps its line endings at the new place too
        let document_text = &disk::with_endings(&self.disk.lock().unwrap(), document_text);
        host.write(target, document_text).map_err(|e| said!("files.not-written", "{file} could not be written: {why}", file = target.to_string(), why = e))?;
        // what was unsaved is in the new file now, and the copy must not travel on with the settings
        self.drop_unsaved();
        // saved states alone make no log: a document that never asked the AI has none at the new place either
        let has_log = sidecar.info(host).is_some();
        if host.exists(&sidecar.dir()) {
            to.adopt(host, sidecar).map_err(|e| {
                said!("move.log-not-moved", "The document is at its new place, but its AI log could not be moved from {folder}: {why}", folder = sidecar.dir().to_string(), why = e)
            })?;
            if has_log {
                to.ensure(host, document_text).map_err(error)?;
            }
        }
        to.take_settings(host, sidecar);
        if let Some(project) = &self.project {
            project_files::replace(host, project, &sidecar.document, target)?;
        }
        host.remove(&sidecar.document)
            .map_err(|e| said!("move.old-not-removed", "The document and its log are at the new place; the old file could not be removed: {why}", why = e))
    }

    /// The project of several files this document is one of, with all its files; None for a document that is a project of its own.
    pub fn project_overview(&self, document_text: &str) -> Result<Option<project_files::Overview>, Said> {
        let Some(project) = &self.project else { return Ok(None) };
        project_files::overview(self.workspace.host.as_ref(), self.projects.as_deref(), project, Some((&self.workspace.sidecar.document, document_text))).map(Some)
    }

    /// Makes a project of several files at `path` with this document as its first. The document is
    /// to be opened again afterwards: its experts and settings are the project's from then on.
    pub fn make_project(&self, path: &str) -> Result<String, Said> {
        project_files::create(self.workspace.host.as_ref(), self.projects.as_deref(), path, &self.workspace.sidecar.document)
    }

    fn in_project(&self) -> Result<&str, Said> {
        self.project.as_deref().ok_or_else(|| said!("project.document-in-none", "This document is not a file of a project."))
    }

    /// Adds a markdown file to the project; one that is not there yet is created empty.
    pub fn add_project_file(&self, path: &str) -> Result<(), Said> {
        project_files::add(self.workspace.host.as_ref(), self.in_project()?, path)
    }

    /// Takes a file out of the project; the file and its log stay.
    pub fn remove_project_file(&self, path: &str) -> Result<(), Said> {
        project_files::remove(self.workspace.host.as_ref(), self.in_project()?, path)
    }

    pub fn order_project_files(&self, paths: &[String]) -> Result<(), Said> {
        project_files::order(self.workspace.host.as_ref(), self.in_project()?, paths)
    }

    /// Renames another file of the project. The open document is moved with "Move…", which takes the text in the window.
    pub fn rename_project_file(&self, path: &str, name: &str) -> Result<String, Said> {
        if picture::same_file(path, &self.workspace.sidecar.document) {
            return Err(said!("project.rename-open-with-move", "The open document is renamed with \"Move…\"."));
        }
        project_files::rename(self.workspace.host.as_ref(), self.projects.as_deref(), self.in_project()?, path, name)
    }

    /// Whether the AI may read the project's other files when it is asked in one of them.
    pub fn set_project_ai_reads_files(&self, may: bool) -> Result<(), Said> {
        project_files::set_ai_reads_files(self.workspace.host.as_ref(), self.in_project()?, may)
    }

    /// What stands at the head of the whole project when it is exported.
    pub fn set_project_title_page(&self, title_page: queskat_core::project_file::TitlePage) -> Result<(), Said> {
        project_files::set_title_page(self.workspace.host.as_ref(), self.in_project()?, title_page)
    }

    pub fn set_project_goal(&self, goal: &str, words: Option<u32>) -> Result<(), Said> {
        project_files::set_goal(self.workspace.host.as_ref(), self.in_project()?, goal, words)
    }

    /// The author's comment on a logged passage of AI text. The entry itself is never changed or removed.
    pub fn comment_ai_text(&self, id: &str, note: &str) -> Result<(), Said> {
        let entries = self.workspace.log.read().map_err(error)?;
        if !entries.iter().any(|e| matches!(e, LogEntry::AiText(found) if found.id == id)) {
            return Err(said!("log.no-ai-text", "The log has no AI text entry {id}.", id = id.to_string()));
        }
        let entry = AnnotationEntry { reference: id.to_string(), ts: self.workspace.host.now(), use_: "info".into(), note: Some(note.trim().to_string()), ..Default::default() };
        Ok(self.workspace.log.append(&LogEntry::Annotation(entry)).map_err(error)?)
    }

    /// The author states AI use outside the editor, or corrects an earlier statement (`id` given).
    /// The log only grows: a correction is a new entry that names the one it replaces. What the
    /// author adds (`add`) is kept in the sidecar's `external/`; a kept file that a correction no
    /// longer names is taken away, and the log still says that it was there.
    pub fn state_external(&self, stated: &ExternalUse) -> Result<(), Said> {
        let one_line = |text: &str, most: usize| text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect::<String>();
        let (tool, purpose) = (one_line(&stated.tool, 80), one_line(&stated.purpose, 600));
        if tool.is_empty() || purpose.is_empty() {
            return Err(said!("outside.needs-tool-and-purpose", "A statement of AI use needs the tool and what it was used for."));
        }
        let (host, folder) = (self.workspace.host.as_ref(), self.workspace.sidecar.external_dir());
        let before = if stated.id.is_empty() { Vec::new() } else { self.standing(&stated.id)?.attachments };
        let (mut attachments, dropped): (Vec<_>, Vec<_>) = before.into_iter().partition(|old| stated.attachments.iter().any(|kept| kept.file == old.file));
        if !stated.add.is_empty() {
            self.workspace.sidecar.ensure(host, &self.disk.lock().unwrap()).map_err(error)?;
        }
        let mut added = Vec::new();
        let kept = stated.add.iter().try_for_each(|new| {
            added.extend(outside::keep(&folder, new, &|| host.new_id())?);
            if attachments.len() + added.len() > outside::MOST {
                return Err(said!("outside.too-many-files", "A statement holds {most} files at most.", most = outside::MOST));
            }
            Ok(())
        });
        attachments.extend(added.iter().cloned());
        let logged = kept.and_then(|()| {
            self.append_external(ExternalEntry {
                tool,
                purpose,
                model: one_line(&stated.model, 80),
                date: one_line(&stated.date, 40),
                material: one_line(&stated.material, 600),
                result: one_line(&stated.result, 600),
                checked: one_line(&stated.checked, 600),
                attachments,
                replaces: Some(stated.id.clone()).filter(|id| !id.is_empty()),
                ..Default::default()
            })
        });
        // what was written for a statement that did not come about is not left behind
        for gone in if logged.is_ok() { &dropped } else { &added } {
            outside::remove(&folder, gone);
        }
        logged
    }

    /// The author takes a statement of outside AI use back. It stays in the log, and is no longer
    /// in the disclosure; what was kept with it is taken away.
    pub fn withdraw_external(&self, id: &str) -> Result<(), Said> {
        let kept = self.standing(id)?.attachments;
        self.append_external(ExternalEntry { replaces: Some(id.to_string()), ..Default::default() })?;
        for gone in &kept {
            outside::remove(&self.workspace.sidecar.external_dir(), gone);
        }
        Ok(())
    }

    /// The statement with this id, if it holds now.
    fn standing(&self, id: &str) -> Result<ExternalEntry, Said> {
        let entries = self.workspace.log.read().map_err(error)?;
        queskat_core::types::external_uses(&entries)
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| said!("outside.statement-gone", "That statement is not in the log, or was already replaced."))
    }

    fn append_external(&self, mut entry: ExternalEntry) -> Result<(), Said> {
        let (host, workspace) = (self.workspace.host.as_ref(), &self.workspace);
        if let Some(old) = &entry.replaces {
            self.standing(old)?;
        }
        workspace.sidecar.ensure(host, &self.disk.lock().unwrap()).map_err(error)?;
        entry.id = host.new_id();
        entry.ts = host.now();
        entry.session = workspace.session.clone();
        entry.paper = workspace.sidecar.name.clone();
        Ok(workspace.log.append(&LogEntry::External(entry)).map_err(error)?)
    }

    /// The answers in the chats the author kept, to compare what enters the document with; and
    /// for each, the tool and what was asked.
    fn outside_sources(&self, entries: &[LogEntry]) -> (Vec<Source>, BTreeMap<String, (String, String)>) {
        let folder = self.workspace.sidecar.external_dir();
        let (mut sources, mut about) = (Vec::new(), BTreeMap::new());
        for stated in queskat_core::types::external_uses(entries) {
            for attachment in stated.attachments.iter().filter(|attachment| attachment.kind == "chat") {
                let Kept::Chat(chat) = outside::found(&folder, attachment) else { continue };
                for (number, turn) in chat.turns.iter().enumerate() {
                    let reference = format!("external:{}#{}", attachment.file, number + 1);
                    sources.push(Source::new(&reference, "text", &turn.answer, &[&turn.prompt]));
                    about.insert(reference, (if chat.tool.is_empty() { stated.tool.clone() } else { chat.tool.clone() }, turn.prompt.clone()));
                }
            }
        }
        (sources, about)
    }

    /// Ends the answer under way: what was read so far is logged as an incomplete answer.
    pub fn stop_answer(&self) {
        self.workspace.stop.ask();
    }

    pub async fn ask(&self, backend: &dyn Backend, ask: Ask, on_event: &mut (dyn FnMut(TurnEvent) + Send)) -> Result<TurnOutcome, Said> {
        Ok(run_turn(&self.workspace, backend, ask, on_event).await?)
    }

    /// The document's experts, who is in its party, and what the author told them.
    pub fn party_view(&self) -> PartyView {
        let party = self.workspace.party();
        let mut briefs = parse_briefs(&self.workspace.host.read(&self.workspace.sidecar.party_md()).unwrap_or_default(), &party);
        let experts = party
            .all()
            .iter()
            .map(|p| ExpertView {
                is_member: party.is_member(&p.id),
                brief: briefs.remove(&p.id).unwrap_or_default(),
                is_prompt_edited: queskat_core::personas::standard_prompt(&p.id).is_some_and(|standard| standard.trim() != p.prompt.trim()),
                persona: p.clone(),
            })
            .collect();
        PartyView { experts, everyone: briefs.remove("everyone").unwrap_or_default(), shared_palette: shared_palette().clone() }
    }

    /// Sets what the author tells one expert (by id) or 'everyone' about this document.
    pub fn set_brief(&self, key: &str, body: &str) -> Result<(), Said> {
        let (host, file) = (self.workspace.host.as_ref(), self.workspace.sidecar.party_md());
        let before = host.read(&file).unwrap_or_else(|_| "# What the experts should know about this document\n".to_string());
        let after = set_brief(&before, key, body, &self.workspace.party())
            .ok_or_else(|| said!("experts.unknown", "This document's party has no expert “{expert}”.", expert = key.to_string()))?;
        host.write(&file, &after).map_err(|e| said!("experts.briefing-not-saved", "The briefing could not be saved: {why}", why = e))
    }

    /// Takes an expert into the document's party or out of it.
    pub fn set_member(&self, id: &str, is_member: bool) -> Result<(), Said> {
        let party = self.workspace.party();
        if party.by_id(id).is_none() {
            return Err(said!("experts.unknown", "This document's party has no expert “{expert}”.", expert = id.to_string()));
        }
        let mut members = party.member_ids();
        members.retain(|m| m != id);
        if is_member {
            members.push(id.to_string());
        }
        let (host, file) = (self.workspace.host.as_ref(), self.workspace.sidecar.party_json());
        let mut json = stored::read(host, &file, &stored::PARTY).unwrap_or_default();
        json.insert("members".into(), serde_json::json!(members));
        stored::write(host, &file, &stored::PARTY, &json).map_err(|e| said!("experts.party-not-saved", "The party could not be saved: {why}", why = e))
    }

    /// Makes an expert of the author's own for this document, and returns its id.
    pub fn add_expert(&self, name: &str, role: &str, looks_at: &str) -> Result<String, Said> {
        let (name, role, looks_at) = (name.trim(), role.trim(), looks_at.trim());
        if name.is_empty() || role.is_empty() || looks_at.is_empty() {
            return Err(said!("experts.needs-name-field-focus", "An expert needs a name, a field, and a few words on what they look at."));
        }
        let id = id_from_name(name);
        let party = self.workspace.party();
        if !is_custom_id(&id) || party.by_id(&id).is_some() {
            return Err(said!("experts.name-taken", "There is already an expert called “{name}”, or the name has no letters to make an id from.", name = name.to_string()));
        }
        let host = self.workspace.host.as_ref();
        host.write(&format!("{}/{id}.md", self.workspace.sidecar.party_dir()), &persona_file(&id, name, role, looks_at))
            .map_err(|e| said!("experts.not-saved", "The expert could not be saved: {why}", why = e))?;
        // a document that chose its roster takes the new expert into it
        if host.exists(&self.workspace.sidecar.party_json()) {
            self.set_member(&id, true)?;
        }
        Ok(id)
    }

    /// The hints the author marked as done, by the answer they are in: each hint by its place among
    /// the answer's list items and table rows, counted from 0. A working aid for going through a
    /// long answer; the log and the disclosure do not hold it.
    pub fn hint_marks(&self) -> BTreeMap<String, Vec<usize>> {
        let json = stored::read(self.workspace.host.as_ref(), &self.workspace.sidecar.marks_json(), &stored::MARKS).unwrap_or_default();
        json.get("turns").and_then(|turns| serde_json::from_value(turns.clone()).ok()).unwrap_or_default()
    }

    /// Sets which hints of one answer are done; none takes the answer off the list.
    pub fn set_hint_marks(&self, turn: &str, done: &[usize]) -> Result<(), Said> {
        let (host, file) = (self.workspace.host.as_ref(), self.workspace.sidecar.marks_json());
        if !self.workspace.log.read().map_err(error)?.iter().any(|entry| matches!(entry, LogEntry::Prompt(prompt) if prompt.id == turn)) {
            return Err(said!("log.no-answer-for-hints", "The log has no answer “{turn}” to mark hints in.", turn = turn.to_string()));
        }
        let mut json = stored::read(host, &file, &stored::MARKS).unwrap_or_default();
        let mut turns = json.get("turns").and_then(|turns| turns.as_object().cloned()).unwrap_or_default();
        let mut done: Vec<usize> = done.to_vec();
        done.sort_unstable();
        done.dedup();
        if done.is_empty() {
            turns.remove(turn);
        } else {
            turns.insert(turn.to_string(), serde_json::json!(done));
        }
        json.insert("turns".into(), serde_json::Value::Object(turns));
        stored::write(host, &file, &stored::MARKS, &json).map_err(|e| said!("log.marks-not-saved", "The marks could not be saved: {why}", why = e))
    }

    /// What the author did with an answer. A reference that begins with `external:` is about a
    /// chat kept with a statement of outside use, named by its file: classified like a turn of
    /// the editor's own, as one whole.
    pub fn annotate(&self, reference: &str, use_: &str, note: &str) -> Result<(), Said> {
        let Some(file) = reference.strip_prefix(queskat_core::types::KEPT) else { return Ok(annotate(&self.workspace, reference, use_, note)?) };
        if !queskat_core::turn::USES.contains(&use_) {
            return Err(said!("log.use-unknown", "{given} is not one of {uses}.", given = use_.to_string(), uses = (queskat_core::turn::USES.join(", ")).to_string()));
        }
        let entries = self.workspace.log.read().map_err(error)?;
        let is_kept = queskat_core::types::external_uses(&entries).iter().any(|stated| stated.attachments.iter().any(|kept| kept.file == file && kept.kind != "file"));
        if !is_kept {
            return Err(said!("outside.no-chat-kept", "No statement that holds now keeps a chat {file}.", file = file.to_string()));
        }
        let note = note.trim();
        let entry = AnnotationEntry {
            reference: reference.to_string(),
            ts: self.workspace.host.now(),
            use_: use_.to_string(),
            note: (!note.is_empty()).then(|| note.to_string()),
            ..Default::default()
        };
        Ok(self.workspace.log.append(&LogEntry::Annotation(entry)).map_err(error)?)
    }

    /// What became of points of a report: 'adopted', 'adapted', 'rejected', or 'open' to take an earlier word back.
    pub fn set_points(&self, turn: &str, points: &[String], use_: &str, note: &str) -> Result<(), Said> {
        queskat_core::report::set_points(&self.workspace, turn, points, use_, note)
    }

    pub fn thread(&self, id: &str) -> Result<Vec<ThreadMessage>, Said> {
        let entries = self.workspace.log.read().map_err(error)?;
        let party = self.workspace.party();
        let mut thread = thread_of(&entries, id, &party, "Assistant");
        // the hints of a live review are shown as the hints they are, one each
        for message in thread.iter_mut().filter(|message| message.role == "ai") {
            let is_watch = entries.iter().any(|e| matches!(e, LogEntry::Prompt(p) if p.id == message.id && p.origin.as_deref() == Some("watch")));
            if is_watch {
                message.text = live_hints_shown(&message.text, &party);
            }
        }
        Ok(thread)
    }

    /// The log as the Log tab shows it. `document_text` is the editor's text, for the word count.
    pub fn log_view(&self, document_text: &str) -> Result<LogView, Said> {
        let entries = self.workspace.log.read().map_err(error)?;
        let today: String = self.workspace.host.now().chars().take(10).collect();
        let party = self.workspace.party();
        let said = queskat_core::report::states(&entries);
        let report_of = |t: &queskat_core::disclosure::Turn| {
            let report = t.response.report.as_ref()?;
            let of_turn = said.get(t.prompt.id.as_str());
            let points = report
                .points
                .iter()
                .map(|point| {
                    let stands = of_turn.and_then(|of_turn| of_turn.get(point.id.as_str()));
                    PointView {
                        point: point.clone(),
                        use_: stands.map(|said| said.use_.clone()).unwrap_or_default(),
                        note: stands.map(|said| said.note.clone()).unwrap_or_default(),
                    }
                })
                .collect();
            Some(ReportView { verdict: report.verdict.clone(), points, rest: readable(&report.rest), counts: queskat_core::report::Counts::of(report, of_turn) })
        };
        let mut rows: Vec<TurnRow> = turns(&entries)
            .iter()
            .map(|t| TurnRow {
                report: report_of(t),
                part: queskat_core::turn::part_of(t.prompt),
                id: t.prompt.id.clone(),
                ts: t.prompt.ts.clone(),
                category: t.category.clone(),
                asked: readable(&t.prompt.text),
                answer: readable(&t.response.answer),
                excerpt: flatten(&t.response.answer).chars().take(240).collect(),
                model: t.response.model.clone().unwrap_or_default(),
                provider: t.response.provider.clone().unwrap_or_default(),
                tools_used: t.response.tools_used.clone(),
                use_: t.annotation.map(|a| a.use_.clone()).unwrap_or_default(),
                note: t.annotation.and_then(|a| a.note.clone()).unwrap_or_default(),
                is_open: t.is_open,
                is_ai_text: t.response.ai_text_flag,
                reply_to: t.prompt.reply_to.clone(),
                persona: t.response.personas.first().cloned().unwrap_or_default(),
                who: t.response.personas.first().map(|id| party.by_id(id).map_or(id.clone(), |p| p.name.clone())).unwrap_or_default(),
            })
            .collect();
        // A live review is feedback of the AI like any other: what it found waits for the author's word on it, here in
        // the window. (The count the disclosure is made from follows the plugin, where such entries are never open.)
        let mut stats = compute_stats(&entries, &today, &party);
        for (row, turn) in rows.iter_mut().zip(turns(&entries).iter()) {
            if turn.prompt.origin.as_deref() == Some("watch") {
                if turn.annotation.is_none() && turn.response.answer.trim() != NO_HINTS && !row.is_open {
                    row.is_open = true;
                    stats.unannotated += 1;
                    if !row.persona.is_empty() {
                        *stats.open_by_persona.entry(row.persona.clone()).or_default() += 1;
                    }
                }
                row.answer = live_hints_shown(&row.answer, &party);
            }
        }
        rows.reverse();
        let guard = entries
            .iter()
            .filter_map(|e| if let LogEntry::Guard(g) = e { Some(g) } else { None })
            .map(|g| GuardRow { ts: g.ts.clone(), tool: g.tool.clone(), input: g.input.clone(), files: g.files.clone(), refused: g.refused, turn: g.reference.clone() })
            .rev()
            .collect();
        let ai_text = entries.iter().rev().filter_map(|e| if let LogEntry::AiText(found) = e { Some(ai_text_row(found, &entries, document_text)) } else { None }).collect();
        let kept_uses = queskat_core::types::kept_uses(&entries);
        let external = queskat_core::types::external_uses(&entries)
            .into_iter()
            .map(|e| {
                let attachments = e.attachments.iter().map(|a| self.attached(a, &kept_uses)).collect();
                ExternalUse {
                    id: e.id,
                    tool: e.tool,
                    model: e.model,
                    date: e.date,
                    purpose: e.purpose,
                    material: e.material,
                    result: e.result,
                    checked: e.checked,
                    attachments,
                    add: Vec::new(),
                }
            })
            .collect();
        Ok(LogView {
            stats,
            turns: rows,
            guard,
            ai_text,
            external,
            saved_states: self.saved_state_count(),
            words: count_text_words(document_text, self.format()),
            chars: count_chars(document_text, self.format()),
        })
    }

    fn attached(&self, a: &queskat_core::types::Attachment, uses: &std::collections::HashMap<String, AnnotationEntry>) -> Attached {
        let state = outside::state(&self.workspace.sidecar.external_dir(), a).to_string();
        let (use_, note) = uses.get(&a.file).map(|said| (said.use_.clone(), said.note.clone().unwrap_or_default())).unwrap_or_default();
        Attached {
            file: a.file.clone(),
            kind: a.kind.clone(),
            bytes: a.bytes,
            sha256: a.sha256.clone(),
            turns: a.turns,
            title: a.title.clone(),
            from: a.from.clone(),
            state,
            use_,
            note,
        }
    }

    /// The files the disclosure is written to with these options, the register first: beside the
    /// document, or beside the project's file for the whole project, named after it, e.g.
    /// `thesis.ai-register.en.md` (the short form: `thesis.ai-statement.en.md`), `thesis.ai-prompts.en.md` and `thesis.ai-outside.en.md`.
    pub fn disclosure_targets(&self, options: &ExportOptions) -> Result<Vec<String>, Said> {
        let extension = match options.format.as_str() {
            "tex" => "tex",
            "docx" => "docx",
            "pdf" => "pdf",
            _ => "md",
        };
        let language = if options.language == "de" { "de" } else { "en" };
        let beside = if options.whole_project { self.in_project()?.to_string() } else { self.workspace.sidecar.document.clone() };
        let path = std::path::Path::new(&beside);
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let lower = name.to_lowercase();
        let stem = [".queskat.json", ".json", ".markdown", ".md", ".tex"]
            .iter()
            .find(|ending| lower.ends_with(*ending))
            .map_or(name.as_str(), |ending| &name[..name.len() - ending.len()]);
        let folder = path.parent().unwrap_or(std::path::Path::new(""));
        let named = |part: &str| folder.join(format!("{stem}.ai-{part}.{language}.{extension}")).to_string_lossy().into_owned();
        let mut paths = vec![named(if options.form == "short" { "statement" } else { "register" })];
        if options.with_prompts {
            paths.push(named("prompts"));
        }
        if options.with_outside {
            paths.push(named("outside"));
        }
        Ok(paths)
    }

    /// Those of the disclosure's files that are there already: the window asks before they are replaced.
    pub fn disclosure_existing(&self, options: &ExportOptions) -> Result<Vec<String>, Said> {
        let host = self.workspace.host.as_ref();
        Ok(self.disclosure_targets(options)?.into_iter().filter(|path| host.exists(path)).collect())
    }

    /// Writes the AI register, and the appendices asked for, beside the document (`disclosure_targets`):
    /// as markdown or LaTeX, or through pandoc as a Word file or a PDF.
    pub fn export(&self, options: &ExportOptions) -> Result<Exported, Said> {
        let lang = if options.language == "de" { Lang::De } else { Lang::En };
        let made = match options.format.as_str() {
            "docx" => Some(FileFormat::Docx),
            "pdf" => Some(FileFormat::Pdf),
            _ => None,
        };
        let format = if options.format == "tex" { DocFormat::Tex } else { DocFormat::Md };
        let host = self.workspace.host.as_ref();
        let paths = self.disclosure_targets(options)?;
        let folder = std::path::Path::new(&paths[0]).parent().map(|folder| folder.to_string_lossy().into_owned()).unwrap_or_default();
        let whole = if options.whole_project { Some(self.whole_record()?) } else { None };
        let (entries, name, document, kept) = match whole {
            Some(whole) => (whole.entries, whole.name, whole.text, whole.kept),
            None => {
                // the saved document says which logged passages of AI text are still in it
                let sidecar = &self.workspace.sidecar;
                (self.workspace.log.read().map_err(error)?, sidecar.name.clone(), host.read(&sidecar.document).ok(), vec![sidecar.external_dir()])
            }
        };
        let name = &name;
        let write = |path: &str, text: &str, what: &dyn Fn(queskat_core::said::Part) -> Said| match made {
            Some(made) => export::convert(text, made, path, &folder).map_err(|e| what(e.into())),
            None => host.write(path, text).map_err(|e| what(e.into())),
        };
        // a kept chat is in the folder of the file it was stated in
        let found = |attachment: &queskat_core::types::Attachment| {
            let all = kept.iter().map(|folder| outside::found(folder, attachment));
            all.reduce(|best, next| if matches!(best, queskat_core::disclosure::Kept::Missing) { next } else { best }).unwrap_or(queskat_core::disclosure::Kept::Missing)
        };
        let written = Written { document: document.as_deref(), of_project: options.whole_project, kept: Some(&found) };
        let register = if options.form == "short" { statement(&entries, name, lang, format, &written) } else { register(&entries, name, lang, format, &written) };
        write(&paths[0], &register, &|why| said!("disclosure.not-written", "The disclosure could not be written: {why}", why = why))?;
        let mut next = paths.iter().skip(1);
        if options.with_prompts {
            let appendix = prompts_appendix(&entries, name, lang, format, options.with_answers, Profile::Editor);
            write(next.next().expect("a path for each appendix"), &appendix, &|why| {
                said!("disclosure.prompts-not-written", "The prompts appendix could not be written: {why}", why = why)
            })?;
        }
        if options.with_outside {
            let appendix = outside_appendix(&entries, &found, name, lang, format);
            write(next.next().expect("a path for each appendix"), &appendix, &|why| {
                said!("disclosure.outside-not-written", "The appendix of outside AI use could not be written: {why}", why = why)
            })?;
        }
        Ok(Exported { paths, register })
    }
}

/// The record of AI use of a whole project: what its disclosure is made of.
struct WholeRecord {
    /// The entries of every file's log, in the order of their time.
    entries: Vec<LogEntry>,
    /// The project with its files, as the disclosure names what it is about.
    name: String,
    /// The saved files as one text; None when one of them is not there.
    text: Option<String>,
    /// The folders of kept chats, one per file.
    kept: Vec<String>,
}

impl Session {
    fn whole_record(&self) -> Result<WholeRecord, Said> {
        let (host, project) = (self.workspace.host.as_ref(), self.in_project()?);
        let members = project_files::members(host, project)?;
        let (mut entries, mut kept) = (Vec::new(), Vec::new());
        for (_, path) in &members {
            // the open document's log is read like the others: from disk, where every answer is at once
            let sidecar = queskat_core::sidecar::Sidecar::for_document(path);
            // a file of the project not opened since the rename still has its log in `.cowriting/`
            sidecar.bring_legacy(host).map_err(|e| {
                said!("log.not-taken-from-old-folder-of", "The AI log of {file} could not be taken over from its .cowriting folder: {why}", file = path.to_string(), why = e)
            })?;
            let log = queskat_core::log::Log::new(self.workspace.host.clone(), sidecar.log_dir(), sidecar.rewrites_dir());
            entries.extend(log.read().map_err(|e| said!("log.not-read-of", "The AI log of {file} could not be read: {why}", file = path.to_string(), why = e))?);
            kept.push(sidecar.external_dir());
        }
        entries.sort_by_cached_key(|entry| entry.ts().to_string());
        let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
        let name = format!("{} ({})", queskat_core::project_file::ProjectFile::name_of(project), names.join(", "));
        let text = project_files::whole(host, project, None).ok().map(|whole| whole.text);
        Ok(WholeRecord { entries, name, text, kept })
    }
}

/// What this computer has to export with, and whether Zotero can give the references.
pub async fn export_tools() -> ExportTools {
    ExportTools { has_zotero: queskat_backends::lookup::has_better_bibtex().await, ..export::local_tools_with_fonts() }
}

/// Where the editor lists the folders it has kept an AI log in.
fn folders_json(projects: &str) -> String {
    format!("{}/folders.json", projects.trim_end_matches(['/', '\\']))
}

/// The folders the editor has kept an AI log in, the last used first. The list stays on this
/// computer, in the editor's own folder. It is how a log is found that was left behind when its
/// document was moved to another folder outside the editor: beside the document nothing says
/// where it came from.
fn known_folders(host: &dyn Host, projects: &str) -> Vec<String> {
    host.read(&folders_json(projects)).ok().and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok()).unwrap_or_default()
}

/// How many folders are remembered: enough for years of writing, and few enough to look through when a document is opened.
const MOST_FOLDERS: usize = 200;

fn remember_folder(host: &dyn Host, projects: &str, folder: &str) {
    let mut folders = known_folders(host, projects);
    if folders.first().is_some_and(|first| first == folder) {
        return;
    }
    folders.retain(|known| known != folder);
    folders.insert(0, folder.to_string());
    folders.truncate(MOST_FOLDERS);
    let _ = host.write(&folders_json(projects), &format!("{}\n", serde_json::json!(folders)));
}

/// The logs without a document that lie in another folder the editor knows and may be this
/// document's: kept for a file of this name, or for exactly this text.
fn orphans_elsewhere(
    host: &dyn Host,
    sidecar: &queskat_core::sidecar::Sidecar,
    hash: &str,
    projects: &str,
) -> Vec<(queskat_core::sidecar::Sidecar, queskat_core::sidecar::DocInfo)> {
    let mut found = Vec::new();
    for folder in known_folders(host, projects).into_iter().filter(|folder| *folder != sidecar.folder) {
        let there = queskat_core::sidecar::Sidecar::for_document(&format!("{}/{}", folder.trim_end_matches(['/', '\\']), sidecar.name));
        found.extend(there.orphans(host).into_iter().filter(|(other, info)| other.name == sidecar.name || info.last_hash == hash));
    }
    found
}

fn orphans_of(workspace: &Workspace, text: &str, projects: Option<&str>) -> Vec<Orphan> {
    let hash = queskat_core::sidecar::content_hash(text);
    let questions = |other: &queskat_core::sidecar::Sidecar| {
        let log = queskat_core::log::Log::new(workspace.host.clone(), other.log_dir(), other.rewrites_dir());
        log.read().map_or(0, |entries| entries.iter().filter(|e| matches!(e, LogEntry::Prompt(_))).count())
    };
    let mut found: Vec<Orphan> = workspace
        .sidecar
        .orphans(workspace.host.as_ref())
        .iter()
        .map(|(other, info)| Orphan { name: other.name.clone(), is_same_text: info.last_hash == hash, questions: questions(other), folder: None })
        .collect();
    if let Some(projects) = projects {
        let elsewhere = orphans_elsewhere(workspace.host.as_ref(), &workspace.sidecar, &hash, projects);
        found.extend(elsewhere.iter().map(|(other, info)| Orphan {
            name: other.name.clone(),
            is_same_text: info.last_hash == hash,
            questions: questions(other),
            folder: Some(other.folder.clone()),
        }));
    }
    // the one with this very text first
    found.sort_by_key(|orphan| !orphan.is_same_text);
    found
}
