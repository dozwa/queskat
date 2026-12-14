//! The disclosure of AI use (AI register) and the prompts appendix, built from the log.
//! Ported from the plugin's `plugin/tools/ailog.py` (`turns`, `cmd_disclosure`, `cmd_prompts`).
//!
//! With `Profile::Plugin` the output is the plugin's, byte for byte: that is what the golden
//! tests compare. `Profile::Editor` says the same about a document written in the editor, where
//! the wording about Claude Code, the plugin and git would be untrue.

use crate::chats::Chat;
use crate::text::{first_chars, py_splitlines, py_squash, py_strip};
use crate::types::{AnnotationEntry, Attachment, ExternalEntry, GuardEntry, LogEntry, PromptEntry, ResponseEntry};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    De,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocFormat {
    Md,
    Tex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// A paper folder written with the plugin in Claude Code.
    Plugin,
    /// A markdown file written in the editor, with its sidecar.
    Editor,
}

/// Prompt, response and latest annotation of one completed turn that is not bookkeeping.
#[derive(Debug, Clone)]
pub struct Turn<'a> {
    pub prompt: &'a PromptEntry,
    pub response: &'a ResponseEntry,
    pub annotation: Option<&'a AnnotationEntry>,
    pub category: String,
    /// The author owes this turn a classification.
    pub is_open: bool,
    /// Started by the app on its own: a live review, a scope check, a change summary, a briefing proposal.
    pub is_auto: bool,
    /// Only launched a reviewer; the report is its own turn.
    pub is_launch: bool,
}

fn auto_category(origin: Option<&str>) -> Option<&'static str> {
    match origin {
        Some("watch") => Some("live-review"),
        Some("scope") => Some("scope-check"),
        Some("summary") => Some("change-summary"),
        Some("brief") => Some("brief-update"),
        _ => None,
    }
}

pub fn turns(entries: &[LogEntry]) -> Vec<Turn<'_>> {
    let mut responses: HashMap<&str, &ResponseEntry> = HashMap::new();
    let mut notes: HashMap<&str, &AnnotationEntry> = HashMap::new();
    for entry in entries {
        match entry {
            LogEntry::Response(r) => {
                responses.insert(&r.reference, r);
            }
            LogEntry::Annotation(a) => {
                notes.insert(&a.reference, a);
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for entry in entries {
        let LogEntry::Prompt(p) = entry else { continue };
        if p.category == "meta" {
            continue;
        }
        let Some(response) = responses.get(p.id.as_str()).copied() else { continue };
        let annotation = notes.get(p.id.as_str()).copied();
        let auto = auto_category(p.origin.as_deref());
        let category = auto.map(String::from).or_else(|| annotation.and_then(|a| a.category.clone()).filter(|c| !c.is_empty())).unwrap_or_else(|| p.category.clone());
        let is_launch = response.agents.as_ref().is_some_and(|agents| !agents.is_empty());
        out.push(Turn { prompt: p, response, annotation, category, is_open: annotation.is_none() && auto.is_none() && !is_launch, is_auto: auto.is_some(), is_launch });
    }
    out
}

fn category_label(lang: Lang, category: &str) -> &str {
    let (en, de) = match category {
        "literature" => ("Literature search and source checks", "Literaturrecherche und Quellenprüfung"),
        "methods" => ("Methods and statistics feedback", "Feedback zu Methodik und Statistik"),
        "feedback" => ("Feedback and critique of own text", "Feedback und Kritik zum eigenen Text"),
        "structure" => ("Structure and argumentation feedback", "Feedback zu Aufbau und Argumentation"),
        "language" => ("Grammar, spelling and punctuation corrections", "Korrektur von Grammatik, Rechtschreibung und Zeichensetzung"),
        "style" => ("Hints on writing style (compared with model papers)", "Hinweise zum Schreibstil (im Vergleich mit Vorbild-Artikeln)"),
        "terminology" => ("Checks of field-specific terminology", "Prüfung der Fachterminologie"),
        "concepts" => ("Explanation of concepts", "Erklärung von Konzepten"),
        "content" => ("Domain-specific content feedback", "Fachliches Feedback"),
        "integrity" => ("Research integrity checks", "Prüfung guter wissenschaftlicher Praxis"),
        "general" => ("General questions", "Allgemeine Fragen"),
        "live-review" => ("Live review while writing (short hints on changed paragraphs)", "Live-Review beim Schreiben (kurze Hinweise zu geänderten Absätzen)"),
        "scope-check" => ("Check of the planned points against the text", "Abgleich der geplanten Punkte mit dem Text"),
        "change-summary" => (
            "Description of what the manuscript's diff shows since a piece of feedback (the author classifies)",
            "Beschreibung, was der Diff des Manuskripts seit einem Hinweis zeigt (die Einordnung trifft die Autorin bzw. der Autor)",
        ),
        "brief-update" => (
            "Briefing lines for a reviewer persona, distilled from a feedback discussion; written to party.md only once the author confirmed them",
            "Briefing-Zeilen für eine Reviewer-Persona, aus einer Feedback-Diskussion destilliert; erst nach Bestätigung durch die Autorin bzw. den Autor in party.md geschrieben",
        ),
        other => (other, other),
    };
    if lang == Lang::De {
        de
    } else {
        en
    }
}

fn use_label(lang: Lang, use_: &str) -> &str {
    let (en, de) = match use_ {
        "adopted" => ("adopted", "übernommen"),
        "adapted" => ("adapted", "angepasst"),
        "rejected" => ("rejected", "verworfen"),
        "info" => ("information only", "nur Information"),
        "open" => ("not annotated", "nicht annotiert"),
        "auto" => ("hints only, no classification required", "nur Hinweise, keine Einordnung erforderlich"),
        other => (other, other),
    };
    if lang == Lang::De {
        de
    } else {
        en
    }
}

/// Counts in the order of Python's `Counter.most_common()`: highest first, ties by first appearance.
fn most_common<'a>(items: impl Iterator<Item = &'a str>) -> Vec<(&'a str, usize)> {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for item in items {
        match counts.iter_mut().find(|(key, _)| *key == item) {
            Some((_, n)) => *n += 1,
            None => counts.push((item, 1)),
        }
    }
    counts.sort_by_key(|count| std::cmp::Reverse(count.1));
    counts
}

fn sorted_set<'a>(items: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    items.collect::<BTreeSet<_>>().into_iter().collect()
}

/// A provider as the register names it. The log says where a model on the author's own computer was reached
/// ("a local model server (localhost:11434)"); a reader of the register is told which program that is, by its
/// usual port, and that it is local. The address means nothing outside that computer.
fn provider_label(logged: &str, lang: Lang) -> String {
    let Some(host) = logged.strip_prefix("a local model server (").and_then(|rest| rest.strip_suffix(')')) else {
        return logged.to_string();
    };
    let de = lang == Lang::De;
    let program = match host.rsplit_once(':').map(|(_, port)| port) {
        Some("11434") => "Ollama",
        Some("1234") => "LM Studio",
        _ => return if de { "ein lokaler Modellserver" } else { "a local model server" }.to_string(),
    };
    format!("{program} ({})", if de { "lokal" } else { "local" })
}

/// The models that answered the turns, as the log names them.
fn models_of(items: &[&Turn]) -> String {
    sorted_set(items.iter().map(|t| t.response.model.as_deref().unwrap_or("unknown"))).join(", ")
}

/// The editor the turns went through ('QuesKat 0.1.0') and who served the models ('Anthropic'; empty when the log does not say).
fn served_by(items: &[&Turn], lang: Lang) -> (String, String) {
    let versions = |of: fn(&ResponseEntry) -> Option<&str>| sorted_set(items.iter().filter_map(|t| of(t.response)).filter(|v| !v.is_empty()));
    let editors = versions(|r| r.editor.as_deref());
    let editor = if editors.is_empty() { "QuesKat".to_string() } else { format!("QuesKat {}", editors.join(", ")) };
    let providers: BTreeSet<String> = versions(|r| r.provider.as_deref()).into_iter().map(|logged| provider_label(logged, lang)).collect();
    (editor, providers.into_iter().collect::<Vec<_>>().join(", "))
}

/// What made the turns, as the log recorded it.
fn tool_label(items: &[&Turn], profile: Profile, lang: Lang) -> String {
    let models = models_of(items);
    let models = if models.is_empty() { String::new() } else { format!(" ({models})") };
    let versions = |of: fn(&ResponseEntry) -> Option<&str>| sorted_set(items.iter().filter_map(|t| of(t.response)).filter(|v| !v.is_empty()));
    let named = |name: &str, list: Vec<&str>| if list.is_empty() { name.to_string() } else { format!("{name} {}", list.join(", ")) };
    match profile {
        // 'Claude Code 2.1.300; CoWriting 0.1.0 (claude-opus-5-5)'
        Profile::Plugin => {
            let mut parts = vec![named("Claude Code", versions(|r| r.claude_code.as_deref()))];
            let plugin = versions(|r| r.plugin.as_deref());
            if !plugin.is_empty() {
                parts.push(named("CoWriting", plugin));
            }
            format!("{}{models}", parts.join("; "))
        }
        // 'QuesKat 0.1.0; Anthropic (claude-opus-5-5)'
        Profile::Editor => {
            let (editor, providers) = served_by(items, lang);
            format!("{editor}{}{models}", if providers.is_empty() { String::new() } else { format!("; {providers}") })
        }
    }
}

/// Whether a file lies in a document's sidecar: `.queskat/`, or `.cowriting/` as the editor named it
/// before it was called QuesKat (a log may still name files there).
fn in_sidecar(file: &str) -> bool {
    let file = file.to_lowercase();
    file.starts_with(".queskat/") || file.starts_with(".cowriting/")
}

/// The manuscript files among a guard event's files: what the disclosure must list.
fn manuscript_files(event: &GuardEntry, profile: Profile) -> Vec<&str> {
    event
        .files
        .iter()
        .map(String::as_str)
        .filter(|f| match profile {
            Profile::Plugin => f.to_lowercase().starts_with("manuscript/"),
            // beside the sidecar, everything in the document's folder is the author's
            Profile::Editor => !in_sidecar(f),
        })
        .collect()
}

/// The log's files among a guard event's files: a rewrite that was undone.
fn log_files(event: &GuardEntry, profile: Profile) -> Vec<&str> {
    event
        .files
        .iter()
        .map(String::as_str)
        .filter(|f| match profile {
            Profile::Plugin => f.to_lowercase().starts_with("ai-log/"),
            Profile::Editor => in_sidecar(f) && f.to_lowercase().contains("/ai-log/"),
        })
        .collect()
}

const TEX_SPECIALS: &[(char, &str)] =
    &[('\\', r"\textbackslash{}"), ('&', r"\&"), ('%', r"\%"), ('$', r"\$"), ('#', r"\#"), ('_', r"\_"), ('{', r"\{"), ('}', r"\}"), ('~', r"\textasciitilde{}"), ('^', r"\^{}")];

/// The shares of the line the editor's table gives its columns in LaTeX: purpose, tool and model, extent, use, chapters.
const TEX_COLUMNS: [&str; 5] = [".23", ".24", ".18", ".2", ".15"];

/// The shares of the line the table of single exchanges gives its columns in LaTeX: date, model, request, part of the text, use.
const SINGLE_COLUMNS: [&str; 5] = [".16", ".15", ".31", ".21", ".17"];

/// A model's name may be broken after a colon, a slash or an underscore: it has no spaces, and a long one would leave its column.
fn breakable(escaped: &str) -> String {
    escaped.replace(':', ":\\allowbreak{}").replace('/', "/\\allowbreak{}").replace("\\_", "\\_\\allowbreak{}")
}

/// What the editor's LaTeX files say first, as comments: which fonts pdfLaTeX needs for them.
/// Without outline fonts it sets „ “ ß and the like from bitmaps, and text copied from the PDF has other characters in their place.
fn tex_note(lang: Lang) -> Vec<String> {
    let lines: [&str; 3] = match lang {
        Lang::De => [
            "% Mit pdfLaTeX: \\usepackage[T1]{fontenc} und \\usepackage{lmodern} in die Präambel (inputenc: utf8).",
            "% Ohne lmodern werden Anführungszeichen, ß und Umlaute beim Kopieren aus dem PDF zu anderen Zeichen.",
            "% XeLaTeX und LuaLaTeX brauchen beides nicht.",
        ],
        Lang::En => [
            "% With pdfLaTeX: put \\usepackage[T1]{fontenc} and \\usepackage{lmodern} into the preamble (inputenc: utf8).",
            "% Without lmodern, quotation marks and accented letters become other characters in text copied from the PDF.",
            "% XeLaTeX and LuaLaTeX need neither.",
        ],
    };
    lines.iter().map(|line| line.to_string()).collect()
}

/// Character by character, so the braces an escape introduces are not escaped again.
pub fn tex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match TEX_SPECIALS.iter().find(|(special, _)| *special == c) {
            Some((_, escaped)) => out.push_str(escaped),
            None => out.push(c),
        }
    }
    out
}

fn day(ts: &str) -> &str {
    first_chars(ts, 10)
}

/// What became of a point of a report, as the disclosure says it.
fn point_label(lang: Lang, use_: &str) -> &'static str {
    match (use_, lang == Lang::De) {
        ("adopted", false) => "taken up",
        ("adopted", true) => "umgesetzt",
        ("adapted", false) => "solved another way",
        ("adapted", true) => "anders gelöst",
        ("rejected", false) => "not taken up",
        ("rejected", true) => "nicht übernommen",
        (_, false) => "open",
        (_, true) => "offen",
    }
}

/// How many points stand how: "problems: 2, observations: 1; taken up: 1, …".
fn counts_line(counts: &crate::report::Counts, lang: Lang) -> String {
    let (problems, observations) = if lang == Lang::De { ("Probleme", "Beobachtungen") } else { ("problems", "observations") };
    let stand = [("adopted", counts.adopted), ("adapted", counts.adapted), ("rejected", counts.rejected), ("open", counts.open)];
    format!("{problems}: {}, {observations}: {}; {}", counts.problems, counts.observations, stand.map(|(use_, n)| format!("{}: {n}", point_label(lang, use_))).join(", "))
}

/// The points of a report one by one, each with its place, the beginning of its finding, what became of it and the author's comment.
fn point_lines(report: &crate::report::Report, said: Option<&std::collections::BTreeMap<&str, crate::report::Said>>, lang: Lang) -> Vec<String> {
    let de = lang == Lang::De;
    report
        .points
        .iter()
        .map(|point| {
            let kind = match (point.kind, de) {
                (crate::report::Kind::Problem, _) => "Problem",
                (crate::report::Kind::Observation, false) => "Observation",
                (crate::report::Kind::Observation, true) => "Beobachtung",
            };
            let weight = match (point.weight, de) {
                (Some(crate::report::Weight::Major), false) => ", major",
                (Some(crate::report::Weight::Major), true) => ", schwer",
                (Some(crate::report::Weight::Medium), false) => ", medium",
                (Some(crate::report::Weight::Medium), true) => ", mittel",
                (Some(crate::report::Weight::Minor), false) => ", minor",
                (Some(crate::report::Weight::Minor), true) => ", klein",
                (None, _) => "",
            };
            let place = match (point.line, point.to, de) {
                (0, _, _) => String::new(),
                (line, 0, false) => format!(", line {line}"),
                (line, 0, true) => format!(", Zeile {line}"),
                (line, to, false) => format!(", lines {line}–{to}"),
                (line, to, true) => format!(", Zeilen {line}–{to}"),
            };
            let stands = said.and_then(|said| said.get(point.id.as_str()));
            let note = stands.map(|said| py_squash(&said.note, None)).filter(|note| !note.is_empty()).map(|note| format!(" ({note})")).unwrap_or_default();
            format!("{kind}{weight}{place}: {} — {}{note}", py_squash(&point.finding, Some(100)), point_label(lang, stands.map_or("open", |said| said.use_.as_str())))
        })
        .collect()
}

fn minute(ts: &str) -> String {
    first_chars(ts, 16).replace('T', " ")
}

fn not_recorded(lang: Lang) -> &'static str {
    if lang == Lang::De {
        "nicht festgehalten"
    } else {
        "not recorded"
    }
}

/// The part of the text an exchange was about, as far as the log says it. Nothing is written into
/// the log for this: all of it is there already, so the logs written before hold it too.
struct Parts<'a> {
    prompts: HashMap<&'a str, &'a PromptEntry>,
    /// The lines at which text from a turn's answer was found in the document.
    taken: HashMap<&'a str, Vec<usize>>,
    of_project: bool,
}

impl<'a> Parts<'a> {
    fn new(entries: &'a [LogEntry], of_project: bool) -> Parts<'a> {
        let (mut prompts, mut taken) = (HashMap::new(), HashMap::<&str, Vec<usize>>::new());
        for entry in entries {
            match entry {
                LogEntry::Prompt(prompt) => drop(prompts.insert(prompt.id.as_str(), prompt)),
                LogEntry::AiText(found) if found.line > 0 => {
                    let lines = taken.entry(found.reference.as_str()).or_default();
                    if !lines.contains(&found.line) {
                        lines.push(found.line);
                    }
                }
                _ => {}
            }
        }
        Parts { prompts, taken, of_project }
    }

    /// None where the log does not say what the exchange was about: a question the author typed.
    fn of(&self, turn: &Turn, lang: Lang) -> Option<String> {
        static LIVE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r" l\.(\d+)–(\d+)").unwrap());
        let de = lang == Lang::De;
        // a reply is about what its conversation began with
        let mut first = turn.prompt;
        for _ in 0..200 {
            match first.reply_to.as_deref().and_then(|to| self.prompts.get(to)) {
                Some(earlier) => first = earlier,
                None => break,
            }
        }
        let mut known: Vec<String> = Vec::new();
        if let Some(part) = crate::turn::part_of(first) {
            // the sections or the selection a review was asked of
            known.push(part.label(lang));
        } else if let Some(lines) = LIVE.captures(&first.text).filter(|_| first.origin.as_deref() == Some("watch")) {
            // the changed paragraphs a live review looked at
            let range = (lines[1].parse().unwrap_or(0), lines[2].parse().unwrap_or(0));
            known.push(crate::part::Part { ranges: vec![range], ..Default::default() }.label(lang));
        } else if first.origin.as_deref() == Some("scope")
            || first.command.as_deref().and_then(crate::actions::action).is_some_and(|action| action.request == first.text && action.request.contains("whole document"))
        {
            // the check of the plan, and an action asked of the whole document in its own words
            known.push(if de { "das ganze Dokument" } else { "the whole document" }.to_string());
        }
        if let Some(chapter) = turn.annotation.and_then(|a| a.chapter.as_deref()).filter(|chapter| !chapter.is_empty()) {
            known.push(chapter.to_string());
        }
        if let Some(lines) = self.taken.get(turn.prompt.id.as_str()) {
            let lines = lines.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
            known.push(match (de, lines.contains(',')) {
                (true, false) => format!("Zeile {lines} (übernommener KI-Text)"),
                (true, true) => format!("Zeilen {lines} (übernommener KI-Text)"),
                (false, false) => format!("line {lines} (AI text taken over)"),
                (false, true) => format!("lines {lines} (AI text taken over)"),
            });
        }
        // in a project the file is known for every exchange: each file has its own log
        let file = Some(turn.prompt.paper.as_str()).filter(|file| self.of_project && !file.is_empty());
        match (file, known.is_empty()) {
            (Some(file), true) => Some(file.to_string()),
            (Some(file), false) => Some(format!("{file}: {}", known.join("; "))),
            (None, true) => None,
            (None, false) => Some(known.join("; ")),
        }
    }
}

struct Row {
    purpose: String,
    tool: String,
    extent: String,
    use_: String,
    chapters: String,
    examples: Vec<String>,
    is_language: bool,
}

/// A list section: its lines as bullets with the note after them, or "None.".
fn md_section(lines: &[String], note: &str, none: &str) -> Vec<String> {
    if lines.is_empty() {
        return vec![none.to_string()];
    }
    lines.iter().map(|line| format!("- {line}")).chain([note.to_string()]).collect()
}

fn tex_section(lines: &[String], note: &str, none: &str) -> Vec<String> {
    if lines.is_empty() {
        return vec![tex_escape(none)];
    }
    let mut out = vec!["\\begin{itemize}".to_string()];
    out.extend(lines.iter().map(|line| format!("  \\item {}", tex_escape(line))));
    out.push("\\end{itemize}".into());
    out.push(tex_escape(note));
    out
}

/// The AI register for a document called `name`: one row per purpose, then what must be named
/// one by one (AI-written text, changes during tool calls, refused writes).
pub fn disclosure(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, profile: Profile) -> String {
    disclosure_with_document(entries, name, lang, format, profile, None)
}

/// The register, with the document as it is now: passages of AI text the editor logged are then
/// said to be still in the text or not.
pub fn disclosure_with_document(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, profile: Profile, document: Option<&str>) -> String {
    register_of(entries, name, lang, format, profile, &Written { document, ..Default::default() })
}

/// What the editor's disclosure is written with, beside the log.
#[derive(Clone, Copy, Default)]
pub struct Written<'a> {
    /// The document as it is now: passages of AI text the editor logged are then said to be still in the text or not.
    pub document: Option<&'a str>,
    /// The log is that of a project of several files: the part of the text an exchange was about names its file.
    pub of_project: bool,
    /// A kept chat as it is now, so that its exchanges stand one by one beside the editor's own; without it a kept chat is one line.
    pub kept: Option<&'a dyn Fn(&Attachment) -> Kept>,
}

/// The long form of the editor's disclosure, as universities ask for it: the register, with every
/// exchange one by one and the part of the text it was about.
pub fn register(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, written: &Written) -> String {
    register_of(entries, name, lang, format, Profile::Editor, written)
}

fn register_of(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, profile: Profile, written: &Written) -> String {
    let document = written.document;
    let de = lang == Lang::De;
    let pick = |en: &str, german: &str| if de { german.to_string() } else { en.to_string() };
    let all = turns(entries);

    // groups in the order their category first appears, then the largest first
    let mut groups: Vec<(&str, Vec<&Turn>)> = Vec::new();
    for turn in &all {
        match groups.iter_mut().find(|(category, _)| *category == turn.category) {
            Some((_, items)) => items.push(turn),
            None => groups.push((&turn.category, vec![turn])),
        }
    }
    groups.sort_by_key(|group| std::cmp::Reverse(group.1.len()));

    let parts = Parts::new(entries, written.of_project);
    let mut rows = Vec::new();
    for (category, items) in &groups {
        let mut dates: Vec<&str> = items.iter().map(|t| day(&t.prompt.ts)).collect();
        dates.sort();
        // a turn that only launched a reviewer and the report it brought are one request
        let requests = items.iter().filter(|t| !t.is_launch).count().max(1);
        let counted = |uses: Vec<(&str, usize)>| uses.iter().map(|(u, n)| format!("{}: {n}", use_label(lang, u))).collect::<Vec<_>>().join(", ");
        // In the editor a hint of the live review is feedback like any other: what the author has not classified is
        // open, and what they did with the rest is said. (A review that found nothing has nothing to classify.)
        let is_live = |t: &Turn| t.prompt.origin.as_deref() == Some("watch") && t.response.answer.trim() != "(no hints)";
        let use_ = if profile == Profile::Editor && items.iter().any(|t| is_live(t)) {
            let uses = most_common(items.iter().filter(|t| is_live(t)).map(|t| t.annotation.map_or("open", |a| a.use_.as_str())));
            counted(uses)
        } else if items.iter().all(|t| t.is_auto) {
            let noted = most_common(items.iter().filter_map(|t| t.annotation).map(|a| a.use_.as_str()));
            format!("{}{}", use_label(lang, "auto"), if noted.is_empty() { String::new() } else { format!("; {}", counted(noted)) })
        } else {
            // a turn that only launched a reviewer is classified through its report, not itself
            let uses = most_common(items.iter().filter(|t| t.annotation.is_some() || t.is_open).map(|t| t.annotation.map_or("open", |a| a.use_.as_str())));
            if uses.is_empty() {
                "–".to_string()
            } else {
                counted(uses)
            }
        };
        let chapters = sorted_set(items.iter().filter_map(|t| t.annotation).filter_map(|a| a.chapter.as_deref()).filter(|c| !c.is_empty()));
        // the editor's register says which parts of the text the requests of a purpose were about, where the log says it
        let about = {
            let mut known: Vec<String> = Vec::new();
            for part in items.iter().filter_map(|t| parts.of(t, lang)) {
                if !known.contains(&part) {
                    known.push(part);
                }
            }
            match known.len() {
                0 => not_recorded(lang).to_string(),
                1..=3 => known.join("; "),
                _ => pick("several; see the exchanges one by one", "mehrere; siehe die Anfragen im Einzelnen"),
            }
        };
        rows.push(Row {
            purpose: category_label(lang, category).to_string(),
            tool: tool_label(items, profile, lang),
            extent: {
                let (first, last) = (dates[0], dates[dates.len() - 1]);
                // one day is a date, not a range; the plugin's register writes the range either way
                let days = if profile == Profile::Editor && first == last { first.to_string() } else { format!("{first} {} {last}", if de { "bis" } else { "to" }) };
                let noun = match (de, requests == 1) {
                    (true, true) => "Anfrage",
                    (true, false) => "Anfragen",
                    (false, true) => "request",
                    (false, false) => "requests",
                };
                format!("{requests} {noun}, {days}")
            },
            use_,
            chapters: match profile {
                Profile::Editor => about,
                Profile::Plugin if chapters.is_empty() => "–".to_string(),
                Profile::Plugin => chapters.join(", "),
            },
            examples: items.iter().filter(|t| t.prompt.origin.is_none()).take(3).map(|t| py_squash(&t.prompt.text, Some(120))).collect(),
            is_language: *category == "language",
        });
    }

    // The editor's register: when every row went through the same editor and provider, that is said
    // once, in the sentence before the table, and the column names the model only. Repeated in every row it made the
    // column unreadable. The plugin's register stays as it is.
    let served = match profile {
        Profile::Editor => {
            let all_served: BTreeSet<(String, String)> = groups.iter().map(|(_, items)| served_by(items, lang)).collect();
            (all_served.len() == 1).then(|| all_served.into_iter().next().unwrap())
        }
        Profile::Plugin => None,
    };
    if served.is_some() {
        for (row, (_, items)) in rows.iter_mut().zip(&groups) {
            row.tool = models_of(items);
        }
    }

    // What the author states about other AI tools belongs to the same overview: one row for each statement, after the editor's own.
    let kept_uses = crate::types::kept_uses(entries);
    let stated_uses = if profile == Profile::Editor { crate::types::external_uses(entries) } else { Vec::new() };
    let tool_of =
        |stated: &ExternalEntry| if stated.model.trim().is_empty() { stated.tool.trim().to_string() } else { format!("{} ({})", stated.tool.trim(), stated.model.trim()) };
    let use_of = |attachment: &Attachment| kept_uses.get(&attachment.file).map_or("open", |annotation| annotation.use_.as_str());
    for stated in &stated_uses {
        let chats: Vec<&Attachment> = stated.attachments.iter().filter(|attachment| attachment.kind != "file").collect();
        let exchanges: u32 = chats.iter().map(|attachment| attachment.turns.max(1)).sum();
        let when = if stated.date.trim().is_empty() { String::new() } else { format!(", {}", stated.date.trim()) };
        rows.push(Row {
            purpose: format!("{} {}", pick("Outside the editor:", "Außerhalb des Editors:"), py_squash(&stated.purpose, Some(120))),
            tool: tool_of(stated),
            extent: match (chats.is_empty(), de, exchanges == 1) {
                (true, true, _) => format!("nach eigener Angabe{when}"),
                (true, false, _) => format!("as stated by the author{when}"),
                (false, true, true) => format!("1 abgelegter Wechsel{when}"),
                (false, true, false) => format!("{exchanges} abgelegte Wechsel{when}"),
                (false, false, true) => format!("1 kept exchange{when}"),
                (false, false, false) => format!("{exchanges} kept exchanges{when}"),
            },
            use_: if chats.is_empty() {
                "–".to_string()
            } else {
                most_common(chats.iter().map(|attachment| use_of(attachment))).iter().map(|(u, n)| format!("{}: {n}", use_label(lang, u))).collect::<Vec<_>>().join(", ")
            },
            chapters: not_recorded(lang).to_string(),
            examples: Vec::new(),
            is_language: false,
        });
    }

    let mut ai_text: Vec<String> = all.iter().filter(|t| t.response.ai_text_flag).map(|t| format!("{}: {}", day(&t.prompt.ts), py_squash(&t.prompt.text, Some(120)))).collect();
    // what the editor saw enter the document from a logged answer; grammar corrections are listed apart
    let mut corrections: Vec<String> = Vec::new();
    if profile == Profile::Editor {
        for found in entries.iter().filter_map(|e| if let LogEntry::AiText(found) = e { Some(found) } else { None }) {
            let asked = all.iter().find(|t| t.prompt.id == found.reference).map(|t| py_squash(&t.prompt.text, Some(80))).unwrap_or_default();
            let comment = entries.iter().rev().find_map(|e| match e {
                LogEntry::Annotation(a) if a.reference == found.id => a.note.clone(),
                _ => None,
            });
            let how = match (found.source.as_str(), de) {
                ("paste", false) => "pasted",
                ("paste", true) => "eingefügt",
                (_, false) => "typed",
                (_, true) => "getippt",
            };
            let closeness = match (found.match_.as_str(), de) {
                ("exact", false) => "word for word",
                ("exact", true) => "wörtlich",
                (_, false) => "close to the answer",
                (_, true) => "nah an der Antwort",
            };
            let state = document.map(|text| match (crate::paste_tracking::still_in_text(found, text), de) {
                (true, false) => "; still in the text",
                (true, true) => "; noch im Text",
                (false, false) => "; no longer in the text",
                (false, true) => "; nicht mehr im Text",
            });
            // a passage from a chat with another tool, which the author kept with a statement
            let outside = found.extra.get("outside").and_then(|tool| tool.as_str());
            let asked = found.extra.get("asked").and_then(|asked| asked.as_str()).map_or(asked, |asked| py_squash(asked, Some(80)));
            let mut line = match (outside, de) {
                (Some(tool), true) => {
                    format!(
                        "{}: „{}“ ({how}, {} Wörter, {closeness}; aus einem abgelegten Chat mit {tool}, Antwort auf „{asked}“{})",
                        day(&found.ts),
                        found.excerpt,
                        found.words,
                        state.unwrap_or("")
                    )
                }
                (Some(tool), false) => {
                    format!(
                        "{}: “{}” ({how}, {} words, {closeness}; from a kept chat with {tool}, answer to “{asked}”{})",
                        day(&found.ts),
                        found.excerpt,
                        found.words,
                        state.unwrap_or("")
                    )
                }
                (None, true) => {
                    format!("{}: „{}“ ({how}, {} Wörter, {closeness}; aus der Antwort auf „{asked}“{})", day(&found.ts), found.excerpt, found.words, state.unwrap_or(""))
                }
                (None, false) => {
                    format!("{}: “{}” ({how}, {} words, {closeness}; from the answer to “{asked}”{})", day(&found.ts), found.excerpt, found.words, state.unwrap_or(""))
                }
            };
            if let Some(comment) = comment.filter(|c| !c.trim().is_empty()) {
                line.push_str(&if de { format!(" – Kommentar: {}", comment.trim()) } else { format!(" – comment: {}", comment.trim()) });
            }
            if found.kind == "correction" {
                corrections.push(line)
            } else {
                ai_text.push(line)
            }
        }
    }
    let corrections_head = pick("Language corrections taken over from AI answers", "Aus KI-Antworten übernommene Sprachkorrekturen");
    let detection_note = pick(
        "The editor compares what is pasted or typed into the document with the AI's logged answers and lists matches here. Text from other AI tools is found only where the author kept the chat with a statement of outside use.",
        "Der Editor vergleicht, was in das Dokument eingefügt oder getippt wird, mit den protokollierten KI-Antworten und führt Übereinstimmungen hier auf. Text aus anderen KI-Werkzeugen wird nur gefunden, wo der Chat zu einer Angabe über die Nutzung außerhalb abgelegt wurde.",
    );
    let guards: Vec<&GuardEntry> = entries.iter().filter_map(|e| if let LogEntry::Guard(g) = e { Some(g) } else { None }).collect();
    let changed = guards.iter().filter(|g| !g.refused);
    // only the manuscript is declared; a changed bibliography or setting is in the log, not the register
    let guard_lines: Vec<String> =
        changed.clone().filter(|g| !manuscript_files(g, profile).is_empty()).map(|g| format!("{}: {} – {}", day(&g.ts), g.tool, manuscript_files(g, profile).join(", "))).collect();
    let log_lines: Vec<String> =
        changed.filter(|g| !log_files(g, profile).is_empty()).map(|g| format!("{}: {} – {}", day(&g.ts), g.tool, log_files(g, profile).join(", "))).collect();
    let refused_lines: Vec<String> = guards.iter().filter(|g| g.refused).map(|g| format!("{}: {} – {}", day(&g.ts), g.tool, py_squash(&g.input, Some(80)))).collect();

    let title = pick("AI register (disclosure of AI use)", "KI-Verzeichnis");
    // who served the models: once here when it is the same for every row, else row by row in the table
    let served_sentence = match (&served, de) {
        (Some((editor, providers)), false) if providers.is_empty() => format!("The version used was {editor}; the models are named in the table."),
        (Some((editor, providers)), false) => format!("The version used was {editor}, and the models were served by {providers}; they are named in the table."),
        (Some((editor, providers)), true) if providers.is_empty() => format!("Eingesetzt wurde {editor}; die Modelle sind in der Tabelle genannt."),
        (Some((editor, providers)), true) => format!("Eingesetzt wurde {editor}, die Modelle stellte {providers} bereit; sie sind in der Tabelle genannt."),
        (None, false) => "The models and who served them are named in the table.".to_string(),
        (None, true) => "Die Modelle und ihre Anbieter sind in der Tabelle genannt.".to_string(),
    };
    let mut intro = match (profile, de) {
        (Profile::Plugin, false) => format!(
            "For “{name}”, the generative AI model Claude (Anthropic) was used via Claude Code with the CoWriting \
             plugin in an assisting role only: for hints, questions, explanations and literature support. The manuscript text was written \
             by the author. The plugin refuses the AI's writes to manuscript files, records any change it nevertheless detects during an \
             AI tool call (listed below), and the manuscript's version history (git) shows how the text came about. All AI interactions \
             were logged automatically (ai-log/)."
        ),
        (Profile::Plugin, true) => format!(
            "Für die Arbeit „{name}“ wurde das generative KI-Modell Claude (Anthropic) über Claude Code mit dem \
             Plugin CoWriting ausschließlich assistierend eingesetzt: für Hinweise, Rückfragen, Erklärungen und Literaturhilfe. \
             Der Text des Manuskripts wurde von der Autorin bzw. dem Autor verfasst. Das Plugin weist Schreibzugriffe der KI auf \
             Manuskriptdateien ab, protokolliert jede Änderung, die es während eines KI-Werkzeugaufrufs dennoch feststellt (siehe unten), \
             und die Versionsgeschichte des Manuskripts (git) zeigt, wie der Text entstanden ist. Alle KI-Eingaben wurden automatisch \
             protokolliert (ai-log/)."
        ),
        (Profile::Editor, false) => format!(
            "For “{name}”, generative AI was used through QuesKat in an assisting role only: for hints, questions, \
             explanations and literature support. {served_sentence} The manuscript text was written \
             by the author. The editor gives the AI no means of writing to the manuscript, records every write the AI attempted outside \
             its own notes (listed below), and logged all AI interactions automatically."
        ),
        (Profile::Editor, true) => format!(
            "Für die Arbeit „{name}“ wurde generative KI über QuesKat ausschließlich assistierend eingesetzt: für Hinweise, \
             Rückfragen, Erklärungen und Literaturhilfe. {served_sentence} Der Text des Manuskripts \
             wurde von der Autorin bzw. dem Autor verfasst. Der Editor gibt der KI keine Möglichkeit, in das Manuskript zu schreiben, \
             protokolliert jeden Schreibversuch der KI außerhalb ihrer eigenen Notizen (siehe unten) und hat alle KI-Eingaben automatisch \
             protokolliert."
        ),
    };
    if all.iter().any(|t| t.prompt.origin.as_deref() == Some("brief")) {
        intro += &pick(
            " Some briefing lines for the reviewer personas (party.md) were proposed by the model from discussions with the author \
             and taken over only after the author confirmed them.",
            " Einzelne Briefing-Zeilen für die Reviewer-Personas (party.md) hat das Modell aus Diskussionen mit der Autorin bzw. dem Autor \
             vorgeschlagen; übernommen wurden sie erst nach deren Bestätigung.",
        );
    }
    let tool_head = match (served.is_some() && stated_uses.is_empty(), de) {
        (true, true) => "Modell",
        (true, false) => "Model",
        (false, true) => "Werkzeug / Modell",
        (false, false) => "Tool / model",
    };
    let part_head = match (profile, de) {
        (Profile::Plugin, true) => "Kapitel",
        (Profile::Plugin, false) => "Chapters",
        (Profile::Editor, true) => "Textteil",
        (Profile::Editor, false) => "Part of the text",
    };
    let head: [&str; 5] = if de { ["Zweck", tool_head, "Umfang", "Verwendung", part_head] } else { ["Purpose", tool_head, "Extent", "Use", part_head] };
    // every exchange one by one, as a university's form asks for it: when, with which model, what was asked, about which part of the text, and what the author did with the answer
    let single_head = pick("The exchanges one by one", "Die Anfragen im Einzelnen");
    let single_note = pick(
        "The part of the text is named where the log says it: the sections or lines a review was asked of, the lines a live review looked at, the line a passage of AI text was found at. A question the author typed names none, and the editor does not guess.",
        "Der Textteil ist genannt, wo das Protokoll ihn festhält: die Abschnitte oder Zeilen, für die ein Review angefragt wurde, die Zeilen eines Live-Reviews, die Zeile, an der eine Textstelle der KI gefunden wurde. Eine frei getippte Frage nennt keinen, und der Editor rät nicht.",
    );
    let outside_single_note = pick(
        "Lines that name another tool are AI use outside the editor: the author stated them and kept the chats, the editor did not see them, and a kept chat is classified as one whole.",
        "Zeilen, die ein anderes Werkzeug nennen, sind KI-Nutzung außerhalb des Editors: Die Autorin oder der Autor hat sie angegeben und die Chats abgelegt, der Editor hat sie nicht gesehen, und ein abgelegter Chat ist als Ganzes eingeordnet.",
    );
    let single_cols: [String; 5] = [pick("Date", "Datum"), pick("Model", "Modell"), pick("Request", "Anfrage"), part_head.to_string(), pick("Use", "Verwendung")];
    let mut singles: Vec<[String; 5]> = all
        .iter()
        .filter(|t| !t.is_launch)
        .map(|t| {
            let is_hint = t.prompt.origin.as_deref() == Some("watch") && t.response.answer.trim() != "(no hints)";
            let use_ = t.annotation.map_or(if t.is_auto && !is_hint { "auto" } else { "open" }, |a| a.use_.as_str());
            [
                day(&t.prompt.ts).to_string(),
                t.response.model.clone().unwrap_or_else(|| "?".into()),
                py_squash(&t.prompt.text, Some(80)),
                parts.of(t, lang).unwrap_or_else(|| not_recorded(lang).to_string()),
                use_label(lang, use_).to_string(),
            ]
        })
        .collect();
    // the exchanges of the chats kept from other tools, and a line for each statement that has none
    for stated in &stated_uses {
        let line = |date: &str, request: String, use_: String| [date.to_string(), tool_of(stated), request, not_recorded(lang).to_string(), use_];
        let chats: Vec<&Attachment> = stated.attachments.iter().filter(|attachment| attachment.kind != "file").collect();
        if chats.is_empty() {
            singles.push(line(stated.date.trim(), format!("{} {}", pick("Stated:", "Angabe:"), py_squash(&stated.purpose, Some(80))), "–".to_string()));
        }
        for attachment in chats {
            let use_ = use_label(lang, use_of(attachment)).to_string();
            match written.kept.map(|kept| kept(attachment)) {
                Some(Kept::Chat(chat)) if !chat.turns.is_empty() => {
                    for turn in &chat.turns {
                        let date = [day(&turn.at), chat.date.as_str(), stated.date.trim()].into_iter().find(|date| !date.is_empty()).unwrap_or_default();
                        singles.push(line(date, py_squash(&turn.prompt, Some(80)), use_.clone()));
                    }
                }
                _ => singles.push(line(stated.date.trim(), attachment_line(attachment, lang, false), use_)),
            }
        }
    }
    // in the order of their days; what has no day the editor can read ("October 2026") comes last, as stated
    let is_day = |date: &str| date.len() == 10 && date.as_bytes()[4] == b'-' && date.as_bytes()[7] == b'-';
    singles.sort_by_key(|cells| if is_day(&cells[0]) { cells[0].clone() } else { "9999".to_string() });

    let lang_note = pick(
        "Pure language corrections (grammar/spelling) need no disclosure in DFG proposals; some universities still require it.",
        "Reine Sprachkorrekturen (Grammatik/Rechtschreibung) müssen laut DFG in Anträgen nicht offengelegt werden; manche Hochschulen verlangen es dennoch.",
    );
    let ai_text_head = pick("Text formulated by the AI ([AI-TEXT])", "Von der KI formulierte Textstellen ([AI-TEXT])");
    let guard_head = pick("Manuscript changes detected during AI tool calls", "Während KI-Werkzeugaufrufen festgestellte Änderungen am Manuskript");
    let guard_note = pick(
        "Each of these changes was reviewed; what remained in the text is declared above or under [AI-TEXT].",
        "Jede dieser Änderungen wurde geprüft; was davon im Text blieb, ist oben bzw. unter [AI-TEXT] angegeben.",
    );
    // what the author states about AI tools outside the editor; the section is there only when they stated something
    let external_head = pick("AI use outside the editor, as stated by the author", "KI-Nutzung außerhalb des Editors, nach Angabe der Autorin oder des Autors");
    let external_note = pick(
        "The editor cannot see the use of other tools. These statements are the author's own.",
        "Die Nutzung anderer Werkzeuge kann der Editor nicht sehen. Diese Angaben stammen von der Autorin oder dem Autor selbst.",
    );
    let external: Vec<String> = crate::types::external_uses(entries)
        .iter()
        .map(|stated| {
            let ended = |text: &str| if text.ends_with(['.', '!', '?']) { text.to_string() } else { format!("{text}.") };
            let mut line = String::new();
            if !stated.date.trim().is_empty() {
                line.push_str(&format!("{}: ", stated.date.trim()));
            }
            line.push_str(stated.tool.trim());
            if !stated.model.trim().is_empty() {
                line.push_str(&format!(" ({})", stated.model.trim()));
            }
            line.push_str(&format!(". {} {}", pick("Used for:", "Verwendet für:"), ended(&py_squash(&stated.purpose, None))));
            for (label, text) in [
                (pick("Worked on:", "Gegenstand:"), &stated.material),
                (pick("Result and its use:", "Ergebnis und Verwendung:"), &stated.result),
                (pick("Checked by:", "Geprüft durch:"), &stated.checked),
            ] {
                if !text.trim().is_empty() {
                    line.push_str(&format!(" {label} {}", ended(&py_squash(text, None))));
                }
            }
            if !stated.attachments.is_empty() {
                let kept: Vec<String> = stated
                    .attachments
                    .iter()
                    .map(|attachment| {
                        format!("{}{}", attachment_line(attachment, lang, false), kept_use(attachment, &kept_uses, lang).map(|use_| format!(", {use_}")).unwrap_or_default())
                    })
                    .collect();
                line.push_str(&format!(" {} {}.", pick("Kept with it:", "Dazu abgelegt:"), kept.join("; ")));
            }
            line
        })
        .collect();

    let refused_head = pick("Write attempts by the AI that the guard refused", "Vom Schutz abgewiesene Schreibversuche der KI");
    let refused_note = match profile {
        Profile::Plugin => pick(
            "These changed nothing. The pattern check can also refuse harmless commands.",
            "Dadurch wurde nichts geändert. Die Musterprüfung kann auch harmlose Befehle abweisen.",
        ),
        Profile::Editor => pick("These changed nothing.", "Dadurch wurde nichts geändert."),
    };
    let log_head = match profile {
        Profile::Plugin => pick("Changes to the AI log undone after a tool call", "Nach einem Werkzeugaufruf rückgängig gemachte Änderungen am KI-Protokoll"),
        // shorter in German: the long heading ran past the margin in LaTeX
        Profile::Editor => pick("Changes to the AI log undone after a tool call", "Rückgängig gemachte Änderungen am KI-Protokoll"),
    };
    let log_note = match profile {
        Profile::Plugin => pick(
            "The log was restored each time; the altered version is kept in .cowriting/log-rewrites/.",
            "Das Protokoll wurde jeweils wiederhergestellt; die veränderte Fassung liegt unter .cowriting/log-rewrites/.",
        ),
        Profile::Editor => pick(
            "The log was restored each time; the altered version is kept in the document's .queskat folder, under log-rewrites/.",
            "Das Protokoll wurde jeweils wiederhergestellt; die veränderte Fassung liegt im .queskat-Ordner des Dokuments unter log-rewrites/.",
        ),
    };
    // settings back to an earlier saved state: the entries they set aside are not in `entries` any more (`log::in_force`)
    let set_back_head = pick("Earlier saved states restored", "Auf einen früheren Stand zurückgesetzt");
    let set_back_lines: Vec<String> = entries
        .iter()
        .filter_map(|e| if let LogEntry::Restore(restore) = e { Some(restore) } else { None })
        .map(|restore| {
            if de {
                format!("{}: zurückgesetzt auf den Stand vom {}", minute(&restore.ts), minute(&restore.to))
            } else {
                format!("{}: the state of {} was restored", minute(&restore.ts), minute(&restore.to))
            }
        })
        .collect();
    let set_back_note = pick(
        "What was asked of the AI between such a state and the moment it was restored belongs to a text that was given up, and is not counted in this register unless that text was brought back later in the same way. The AI log keeps every entry.",
        "Was zwischen einem solchen Stand und dem Zurücksetzen bei der KI angefragt wurde, gehört zu einem verworfenen Text und ist in diesem Verzeichnis nicht mitgezählt, sofern ein späteres Zurücksetzen diesen Text nicht wiedergeholt hat. Das KI-Protokoll bewahrt jeden Eintrag.",
    );
    let none = pick("None.", "Keine.");
    let examples_head = pick("Example prompts", "Beispielhafte Anfragen");
    let resp = pick(
        "The author bears full responsibility for content, sources and wording. Adapt this statement to the target institution's rules.",
        "Die Verantwortung für Inhalt, Quellen und Formulierungen liegt vollständig bei der Autorin bzw. dem Autor. Bitte an die Vorgaben der Zielinstitution anpassen.",
    );

    // reports of single points: what became of the points, all reports together
    let said = crate::report::states(entries);
    let mut counts = crate::report::Counts::default();
    let reports: Vec<&Turn> = all.iter().filter(|t| t.response.report.as_ref().is_some_and(|report| !report.points.is_empty())).collect();
    for t in &reports {
        counts.add(t.response.report.as_ref().expect("filtered"), said.get(t.prompt.id.as_str()));
    }
    let points_note = (!reports.is_empty()).then(|| {
        if de {
            format!(
                "Berichte aus einzelnen Punkten: {} ({}). Die Einordnung eines Berichts als Ganzes folgt aus seinen Punkten; offene Beobachtungen zählen dabei nicht.",
                reports.len(),
                counts_line(&counts, lang)
            )
        } else {
            format!(
                "Reports of single points: {} ({}). What the author did with a report as a whole follows from its points; observations left open do not count for it.",
                reports.len(),
                counts_line(&counts, lang)
            )
        }
    });

    let mut out: Vec<String> = Vec::new();
    match format {
        DocFormat::Md => {
            out.extend([format!("# {title}"), String::new(), intro, String::new(), format!("| {} |", head.join(" | ")), format!("|{}", "---|".repeat(head.len()))]);
            for r in &rows {
                out.push(format!("| {}{} | {} | {} | {} | {} |", r.purpose, if r.is_language { " ¹" } else { "" }, r.tool, r.extent, r.use_, r.chapters));
            }
            out.extend([String::new(), format!("¹ {lang_note}"), String::new()]);
            if let Some(note) = &points_note {
                out.extend([note.clone(), String::new()]);
            }
            out.extend([format!("## {examples_head}"), String::new()]);
            for r in rows.iter().filter(|r| !r.examples.is_empty()) {
                out.push(format!("**{}**", r.purpose));
                out.extend(r.examples.iter().map(|e| if de { format!("- „{e}“") } else { format!("- “{e}”") }));
                out.push(String::new());
            }
            out.extend([format!("## {ai_text_head}"), String::new()]);
            if ai_text.is_empty() {
                out.push(none.clone());
            } else {
                out.extend(ai_text.iter().map(|line| format!("- {line}")));
            }
            if profile == Profile::Editor {
                out.extend([String::new(), detection_note.clone()]);
                if !corrections.is_empty() {
                    out.extend([String::new(), format!("## {corrections_head}"), String::new()]);
                    out.extend(corrections.iter().map(|line| format!("- {line}")));
                }
            }
            if !external.is_empty() {
                out.extend([String::new(), format!("## {external_head}"), String::new()]);
                out.extend(external.iter().map(|line| format!("- {line}")));
                out.extend([String::new(), external_note.clone()]);
            }
            for (heading, lines, note) in [(&guard_head, &guard_lines, &guard_note), (&log_head, &log_lines, &log_note), (&refused_head, &refused_lines, &refused_note)] {
                out.extend([String::new(), format!("## {heading}"), String::new()]);
                out.extend(md_section(lines, note, &none));
            }
            if profile == Profile::Editor && !set_back_lines.is_empty() {
                out.extend([String::new(), format!("## {set_back_head}"), String::new()]);
                out.extend(md_section(&set_back_lines, &set_back_note, &none));
            }
            if profile == Profile::Editor && !singles.is_empty() {
                out.extend([
                    String::new(),
                    format!("## {single_head}"),
                    String::new(),
                    format!("| {} |", single_cols.join(" | ")),
                    format!("|{}", "---|".repeat(single_cols.len())),
                ]);
                out.extend(singles.iter().map(|cells| format!("| {} |", cells.each_ref().map(|cell| cell.replace('|', "\\|")).join(" | "))));
                out.extend([String::new(), single_note.clone()]);
                if !stated_uses.is_empty() {
                    out.extend([String::new(), outside_single_note.clone()]);
                }
            }
            out.extend([String::new(), format!("*{resp}*"), String::new()]);
        }
        DocFormat::Tex => {
            let e = tex_escape;
            // set ragged in the editor's register: a justified heading of two lines overflows where a word cannot be hyphenated
            let sub = |heading: &str| match profile {
                Profile::Plugin => format!("\\subsection*{{{}}}", e(heading)),
                Profile::Editor => format!("\\subsection*{{\\raggedright {}}}", e(heading)),
            };
            if profile == Profile::Editor {
                out.extend(tex_note(lang));
            }
            out.extend([format!("\\section*{{{}}}", e(&title)), String::new(), e(&intro), String::new()]);

            // The plugin's table is 0.9 of the line plus the space between its columns: wider than the text block.
            // The editor's fills the line exactly, in smaller type, with ragged cells whose first word may be hyphenated.
            let (open, cell, row_end, close) = match profile {
                Profile::Plugin => {
                    ("\\begin{tabular}{p{.22\\linewidth}p{.18\\linewidth}p{.2\\linewidth}p{.2\\linewidth}p{.1\\linewidth}}".to_string(), "", " \\\\", "\\end{tabular}")
                }
                Profile::Editor => (
                    format!(
                        "{{\\footnotesize\\noindent\\begin{{tabular}}{{{}}}",
                        TEX_COLUMNS.map(|share| format!("p{{\\dimexpr{share}\\linewidth-2\\tabcolsep\\relax}}")).concat()
                    ),
                    "\\raggedright\\hspace{0pt}",
                    " \\tabularnewline",
                    "\\end{tabular}}",
                ),
            };
            out.extend([
                open,
                "\\hline".to_string(),
                format!("{}{row_end}", head.iter().map(|h| format!("{cell}\\textbf{{{}}}", e(h))).collect::<Vec<_>>().join(" & ")),
                "\\hline".to_string(),
            ]);
            for r in &rows {
                let purpose = format!("{}{}", r.purpose, if r.is_language { " (1)" } else { "" });
                let mut cells = [purpose.as_str(), &r.tool, &r.extent, &r.use_, &r.chapters].map(e);
                if profile == Profile::Editor {
                    cells[1] = breakable(&cells[1]);
                }
                out.push(format!("{}{row_end}", cells.map(|text| format!("{cell}{text}")).join(" & ")));
            }
            out.extend(["\\hline".to_string(), close.to_string(), String::new(), format!("\\noindent(1) {}", e(&lang_note)), String::new()]);
            if let Some(note) = &points_note {
                out.extend([format!("\\noindent {}", e(note)), String::new()]);
            }
            out.extend([sub(&examples_head), "\\begin{itemize}".to_string()]);
            for r in &rows {
                out.extend(r.examples.iter().map(|example| format!("  \\item \\textit{{{}:}} {}", e(&r.purpose), e(example))));
            }
            out.extend(["\\end{itemize}".to_string(), sub(&ai_text_head)]);
            if ai_text.is_empty() {
                out.push(e(&none));
            } else {
                out.push("\\begin{itemize}".into());
                out.extend(ai_text.iter().map(|line| format!("  \\item {}", e(line))));
                out.push("\\end{itemize}".into());
            }
            if profile == Profile::Editor {
                out.push(e(&detection_note));
                if !corrections.is_empty() {
                    out.extend([sub(&corrections_head), "\\begin{itemize}".to_string()]);
                    out.extend(corrections.iter().map(|line| format!("  \\item {}", e(line))));
                    out.push("\\end{itemize}".into());
                }
            }
            if !external.is_empty() {
                out.extend([sub(&external_head), "\\begin{itemize}".to_string()]);
                out.extend(external.iter().map(|line| format!("  \\item {}", e(line))));
                out.extend(["\\end{itemize}".to_string(), e(&external_note)]);
            }
            for (heading, lines, note) in [(&guard_head, &guard_lines, &guard_note), (&log_head, &log_lines, &log_note), (&refused_head, &refused_lines, &refused_note)] {
                out.push(sub(heading));
                out.extend(tex_section(lines, note, &none));
            }
            if profile == Profile::Editor && !set_back_lines.is_empty() {
                out.push(sub(&set_back_head));
                out.extend(tex_section(&set_back_lines, &set_back_note, &none));
            }
            if profile == Profile::Editor && !singles.is_empty() {
                // a table of every exchange runs over pages, which a tabular cannot
                out.extend([
                    sub(&single_head),
                    pick("% This table needs \\usepackage{longtable} in the preamble.", "% Diese Tabelle braucht \\usepackage{longtable} in der Präambel."),
                    format!(
                        "{{\\footnotesize\\begin{{longtable}}{{@{{}}{}@{{}}}}",
                        SINGLE_COLUMNS.map(|share| format!("p{{\\dimexpr{share}\\linewidth-2\\tabcolsep\\relax}}")).concat()
                    ),
                    "\\hline".to_string(),
                    format!("{} \\tabularnewline", single_cols.each_ref().map(|h| format!("\\raggedright\\hspace{{0pt}}\\textbf{{{}}}", e(h))).join(" & ")),
                    "\\hline".to_string(),
                    "\\endhead".to_string(),
                ]);
                for cells in &singles {
                    let mut cells = cells.each_ref().map(|cell| e(cell));
                    // a day is not broken at its hyphens
                    if is_day(&cells[0]) {
                        cells[0] = format!("\\mbox{{{}}}", cells[0]);
                    }
                    cells[1] = breakable(&cells[1]);
                    out.push(format!("{} \\tabularnewline", cells.map(|text| format!("\\raggedright\\hspace{{0pt}}{text}")).join(" & ")));
                }
                out.extend(["\\hline".to_string(), "\\end{longtable}}".to_string(), e(&single_note)]);
                if !stated_uses.is_empty() {
                    out.extend([String::new(), e(&outside_single_note)]);
                }
            }
            out.extend([String::new(), format!("\\textit{{{}}}", e(&resp)), String::new()]);
        }
    }
    out.join("\n")
}

/// The short form of the editor's disclosure, as journals ask for it: a statement of a few
/// sentences from the same log. It says which tools were used for what, what of the AI's wording
/// is in the text, and how the answers were checked; the register has the detail.
pub fn statement(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, written: &Written) -> String {
    let de = lang == Lang::De;
    let pick = |en: &str, german: &str| if de { german.to_string() } else { en.to_string() };
    let all = turns(entries);
    let asked: Vec<&Turn> = all.iter().filter(|t| !t.is_launch).collect();
    let every: Vec<&Turn> = all.iter().collect();
    let mut paragraphs: Vec<String> = Vec::new();

    if asked.is_empty() {
        paragraphs.push(if de {
            format!("Für die Arbeit „{name}“ wurde über QuesKat keine generative KI eingesetzt.")
        } else {
            format!("For “{name}”, no generative AI was used through QuesKat.")
        });
    } else {
        let (editor, providers) = served_by(&every, lang);
        let models = models_of(&every);
        let mut days: Vec<&str> = asked.iter().map(|t| day(&t.prompt.ts)).collect();
        days.sort();
        let (first, last) = (days[0], days[days.len() - 1]);
        let when = match (first == last, de) {
            (true, true) => format!("am {first}"),
            (true, false) => format!("on {first}"),
            (false, true) => format!("vom {first} bis {last}"),
            (false, false) => format!("from {first} to {last}"),
        };
        let purposes =
            most_common(asked.iter().map(|t| t.category.as_str())).iter().map(|(category, n)| format!("{} ({n})", category_label(lang, category))).collect::<Vec<_>>().join("; ");
        paragraphs.push(match (de, providers.is_empty()) {
            (true, true) => format!(
                "Für die Arbeit „{name}“ wurde generative KI ({models}) über {editor} ausschließlich assistierend eingesetzt, {when}. Zweck und Zahl der Anfragen: {purposes}. \
                 Der Text des Manuskripts wurde von der Autorin bzw. dem Autor verfasst; der Editor gibt der KI keine Möglichkeit, in das Manuskript zu schreiben."
            ),
            (true, false) => format!(
                "Für die Arbeit „{name}“ wurde generative KI ({models}, bereitgestellt von {providers}) über {editor} ausschließlich assistierend eingesetzt, {when}. Zweck und Zahl der Anfragen: {purposes}. \
                 Der Text des Manuskripts wurde von der Autorin bzw. dem Autor verfasst; der Editor gibt der KI keine Möglichkeit, in das Manuskript zu schreiben."
            ),
            (false, true) => format!(
                "For “{name}”, generative AI ({models}) was used through {editor} in an assisting role only, {when}. Purposes, with the number of requests: {purposes}. \
                 The manuscript text was written by the author; the editor gives the AI no means of writing to the manuscript."
            ),
            (false, false) => format!(
                "For “{name}”, generative AI ({models}, served by {providers}) was used through {editor} in an assisting role only, {when}. Purposes, with the number of requests: {purposes}. \
                 The manuscript text was written by the author; the editor gives the AI no means of writing to the manuscript."
            ),
        });
    }

    // what of the AI's wording the editor saw enter the text
    let found: Vec<&crate::types::AiTextEntry> = entries.iter().filter_map(|e| if let LogEntry::AiText(found) = e { Some(found) } else { None }).collect();
    let flagged = all.iter().filter(|t| t.response.ai_text_flag).count();
    let passages = found.iter().filter(|found| found.kind != "correction").count() + flagged;
    let corrections = found.iter().filter(|found| found.kind == "correction").count();
    let still = written.document.map(|text| found.iter().filter(|found| crate::paste_tracking::still_in_text(found, text)).count());
    let mut taken = if passages + corrections == 0 {
        pick(
            "The editor compares what is pasted or typed into the manuscript with the AI's logged answers, and found no passage taken over from them.",
            "Der Editor vergleicht, was in das Manuskript eingefügt oder getippt wird, mit den protokollierten KI-Antworten und hat keine daraus übernommene Textstelle gefunden.",
        )
    } else if de {
        format!(
            "Der Editor vergleicht, was in das Manuskript eingefügt oder getippt wird, mit den protokollierten KI-Antworten. Gefunden wurden {passages} von der KI formulierte {} und {corrections} übernommene {}",
            if passages == 1 { "Textstelle" } else { "Textstellen" },
            if corrections == 1 { "Sprachkorrektur" } else { "Sprachkorrekturen" }
        )
    } else {
        format!(
            "The editor compares what is pasted or typed into the manuscript with the AI's logged answers. It found {passages} {} in the AI's wording and {corrections} language {} taken over",
            if passages == 1 { "passage" } else { "passages" },
            if corrections == 1 { "correction" } else { "corrections" }
        )
    };
    if passages + corrections > 0 {
        taken += &match (still, de) {
            (Some(still), true) => format!("; davon noch im Text: {still}. Sie sind im KI-Verzeichnis einzeln aufgeführt."),
            (Some(still), false) => format!("; still in the text: {still}. They are listed one by one in the AI register."),
            (None, true) => ". Sie sind im KI-Verzeichnis einzeln aufgeführt.".to_string(),
            (None, false) => ". They are listed one by one in the AI register.".to_string(),
        };
    }
    // a change to the manuscript during a tool call is never left out, however short the form
    let changed = entries.iter().filter(|e| matches!(e, LogEntry::Guard(g) if !g.refused && !manuscript_files(g, Profile::Editor).is_empty())).count();
    if changed > 0 {
        taken += &if de {
            format!(" Während KI-Werkzeugaufrufen festgestellte Änderungen am Manuskript: {changed}; auch sie stehen im KI-Verzeichnis.")
        } else {
            format!(" Changes to the manuscript detected during AI tool calls: {changed}; they too are in the AI register.")
        };
    }
    paragraphs.push(taken);

    // how the answers were checked: what the author said became of them, and how many they have not yet spoken of
    let uses = most_common(asked.iter().filter(|t| t.annotation.is_some() || t.is_open).map(|t| t.annotation.map_or("open", |a| a.use_.as_str())));
    if !uses.is_empty() {
        let counted = uses.iter().map(|(u, n)| format!("{}: {n}", use_label(lang, u))).collect::<Vec<_>>().join(", ");
        paragraphs.push(if de {
            format!("Was aus den Antworten der KI wurde, wie die Autorin bzw. der Autor es festgehalten hat: {counted}.")
        } else {
            format!("What became of the AI's answers, as the author recorded it: {counted}.")
        });
    }

    // AI use outside the editor is part of the same statement, in the author's own words
    let stated = crate::types::external_uses(entries);
    if !stated.is_empty() {
        let ended = |text: &str| if text.ends_with(['.', '!', '?']) { text.to_string() } else { format!("{text}.") };
        let lines: Vec<String> = stated
            .iter()
            .map(|stated| {
                let model = if stated.model.trim().is_empty() { String::new() } else { format!(" ({})", stated.model.trim()) };
                let date = if stated.date.trim().is_empty() { String::new() } else { format!(", {}", stated.date.trim()) };
                let checked = if stated.checked.trim().is_empty() {
                    String::new()
                } else {
                    format!(" {} {}", pick("Checked by:", "Geprüft durch:"), ended(&py_squash(&stated.checked, None)))
                };
                format!("{}{model}{date}: {}{checked}", stated.tool.trim(), ended(&py_squash(&stated.purpose, None)))
            })
            .collect();
        paragraphs.push(format!(
            "{} {}",
            pick(
                "Outside the editor, by the author's own statement, which the editor cannot see:",
                "Außerhalb des Editors, nach eigener Angabe der Autorin oder des Autors, die der Editor nicht sehen kann:"
            ),
            lines.join(" ")
        ));
    }
    let title = pick("Statement on the use of AI", "Erklärung zur KI-Nutzung");
    let resp = pick(
        "The author bears full responsibility for content, sources and wording. Adapt this statement to the journal's rules.",
        "Die Verantwortung für Inhalt, Quellen und Formulierungen liegt vollständig bei der Autorin bzw. dem Autor. Bitte an die Vorgaben der Zeitschrift anpassen.",
    );
    let mut out: Vec<String> = Vec::new();
    match format {
        DocFormat::Md => {
            out.extend([format!("# {title}"), String::new()]);
            for paragraph in &paragraphs {
                out.extend([paragraph.clone(), String::new()]);
            }
            out.extend([format!("*{resp}*"), String::new()]);
        }
        DocFormat::Tex => {
            out.extend(tex_note(lang));
            out.extend([format!("\\section*{{{}}}", tex_escape(&title)), String::new()]);
            for paragraph in &paragraphs {
                out.extend([tex_escape(paragraph), String::new()]);
            }
            out.extend([format!("\\textit{{{}}}", tex_escape(&resp)), String::new()]);
        }
    }
    out.join("\n")
}

/// The prompts appendix some universities ask for: every AI input in order, with the author's classification.
pub fn prompts_appendix(entries: &[LogEntry], name: &str, lang: Lang, format: DocFormat, with_answers: bool, profile: Profile) -> String {
    let de = lang == Lang::De;
    let pick = |en: &str, german: &str| if de { german.to_string() } else { en.to_string() };
    let all = turns(entries);
    let title = pick("Appendix: AI prompts", "Anhang: KI-Prompts");
    let started_by = if profile == Profile::Plugin { "plugin" } else { "editor" };
    let intro = if de {
        format!(
            "Alle Eingaben an das KI-System für die Arbeit „{name}“, in zeitlicher Reihenfolge, mit der Einordnung durch die Autorin bzw. den Autor. \
             Automatisch gestartete Live-Reviews und Abgleiche sind als solche gekennzeichnet."
        )
    } else {
        format!("Every input to the AI system for “{name}”, in order, with the author's classification. Live reviews and checks the {started_by} started on its own are marked as such.")
    };
    let answer_head = pick("Answer", "Antwort");
    let note_head = pick("Comment", "Kommentar");
    let when_of: HashMap<&str, String> = all.iter().map(|t| (t.prompt.id.as_str(), minute(&t.prompt.ts))).collect();

    let heading = |t: &Turn| -> String {
        let (p, a) = (t.prompt, t.annotation);
        let use_ = use_label(lang, a.map_or(if t.is_auto { "auto" } else { "open" }, |a| a.use_.as_str()));
        let chapter = a.and_then(|a| a.chapter.as_deref()).filter(|c| !c.is_empty()).map(|c| format!(" ({c})")).unwrap_or_default();
        let report = if p.origin.as_deref() == Some("agent") {
            format!(" · {}{}", if de { "Bericht von " } else { "report from " }, p.agent.as_deref().unwrap_or("?"))
        } else {
            String::new()
        };
        // a reply thread: the author's reply names the input it answers, the persona's answer names the reply
        let reply = p
            .reply_to
            .as_deref()
            .filter(|r| !r.is_empty())
            .map(|r| format!(" · {}{}", if de { "Antwort auf " } else { "in reply to " }, when_of.get(r).map_or(r, String::as_str)))
            .unwrap_or_default();
        let flag = if t.response.ai_text_flag { " · [AI-TEXT]" } else { "" };
        // a review of a part of the document names the part, so that it is not read as one of the whole
        let part = crate::turn::part_of(p)
            .map(|part| {
                format!(" · {}{}{}", if de { "nur " } else { "only " }, part.label(lang), if part.alone { pick(", sent alone", ", allein gesendet") } else { String::new() })
            })
            .unwrap_or_default();
        format!("{} · {}{report}{reply}{part} · {use_}{chapter}{flag}", minute(&p.ts), category_label(lang, &t.category))
    };
    let or_dash = |text: &str| if text.is_empty() { "–".to_string() } else { text.to_string() };
    let quoted = |text: &str| -> Vec<String> { py_splitlines(&or_dash(py_strip(text))).iter().map(|line| format!("> {line}")).collect() };
    let note_of = |t: &Turn| t.annotation.and_then(|a| a.note.clone()).filter(|n| !n.is_empty());
    // a report's points, each with what became of it
    let said = crate::report::states(entries);
    let points_head = pick("Points", "Punkte");
    let points_of = |t: &Turn| -> Option<(String, Vec<String>)> {
        let report = t.response.report.as_ref().filter(|report| !report.points.is_empty())?;
        let of_turn = said.get(t.prompt.id.as_str());
        Some((counts_line(&crate::report::Counts::of(report, of_turn), lang), point_lines(report, of_turn, lang)))
    };

    let mut out: Vec<String> = Vec::new();
    match format {
        DocFormat::Md => {
            out.extend([format!("# {title}"), String::new(), intro, String::new()]);
            for t in &all {
                out.extend([format!("### {}", heading(t)), String::new()]);
                out.extend(quoted(&t.prompt.text));
                out.push(String::new());
                if with_answers {
                    out.extend([format!("**{answer_head} ({}):**", t.response.model.as_deref().unwrap_or("?")), String::new()]);
                    out.extend(quoted(&t.response.answer));
                    out.push(String::new());
                }
                if let Some((counts, lines)) = points_of(t) {
                    out.extend([format!("**{points_head} ({counts}):**"), String::new()]);
                    out.extend(lines.iter().map(|line| format!("- {line}")));
                    out.push(String::new());
                }
                if let Some(note) = note_of(t) {
                    out.extend([format!("*{note_head}:* {note}"), String::new()]);
                }
            }
        }
        DocFormat::Tex => {
            let e = tex_escape;
            if profile == Profile::Editor {
                out.extend(tex_note(lang));
            }
            out.extend([format!("\\section*{{{}}}", e(&title)), String::new(), e(&intro), String::new(), "\\begin{enumerate}".to_string()]);
            for t in &all {
                out.push(format!("  \\item \\textbf{{{}}} \\\\", e(&heading(t))));
                out.push(format!("  {}", or_dash(&e(&py_squash(&t.prompt.text, None)))));
                if with_answers {
                    out.push(format!("  \\\\ \\textit{{{} ({}):}} {}", e(&answer_head), e(t.response.model.as_deref().unwrap_or("?")), e(&py_squash(&t.response.answer, None))));
                }
                if let Some((counts, lines)) = points_of(t) {
                    out.push(format!("  \\\\ \\textit{{{} ({}):}}", e(&points_head), e(&counts)));
                    out.push("  \\begin{itemize}".to_string());
                    out.extend(lines.iter().map(|line| format!("    \\item {}", e(line))));
                    out.push("  \\end{itemize}".to_string());
                }
                if let Some(note) = note_of(t) {
                    out.push(format!("  \\\\ \\textit{{{}:}} {}", e(&note_head), e(&py_squash(&note, None))));
                }
            }
            out.extend(["\\end{enumerate}".to_string(), String::new()]);
        }
    }
    out.join("\n")
}

/// One kept file as the disclosure names it. The register has the beginning of the hash, the appendix all of it.
/// What the author did with a kept chat or pasted text, as the disclosure says it; None for any
/// other file, which is no exchange with an AI that could be used or not.
fn kept_use(attachment: &Attachment, uses: &HashMap<String, AnnotationEntry>, lang: Lang) -> Option<String> {
    if attachment.kind == "file" {
        return None;
    }
    let head = if lang == Lang::De { "Verwendung" } else { "use" };
    Some(match uses.get(&attachment.file) {
        Some(annotation) => {
            let note = annotation.note.as_deref().map(|note| py_squash(note, None)).filter(|note| !note.is_empty());
            format!("{head}: {}{}", use_label(lang, &annotation.use_), note.map(|note| format!(" ({note})")).unwrap_or_default())
        }
        None => format!("{head}: {}", use_label(lang, "open")),
    })
}

fn attachment_line(attachment: &Attachment, lang: Lang, whole_hash: bool) -> String {
    let de = lang == Lang::De;
    let hash = if whole_hash { attachment.sha256.clone() } else { format!("{}…", attachment.sha256.chars().take(12).collect::<String>()) };
    let name = if attachment.title.is_empty() { attachment.file.clone() } else { attachment.title.clone() };
    let from = if attachment.from.is_empty() { String::new() } else { format!("{}, ", crate::chats::form_label(&attachment.from, de)) };
    // a chat without a title is named by its file only
    let titled = match (attachment.title.is_empty(), de) {
        (true, _) => String::new(),
        (false, false) => format!(" “{name}”"),
        (false, true) => format!(" „{name}“"),
    };
    let exchanges = match (attachment.turns, de) {
        (1, false) => "1 exchange".to_string(),
        (n, false) => format!("{n} exchanges"),
        (1, true) => "1 Wechsel".to_string(),
        (n, true) => format!("{n} Wechsel"),
    };
    match (attachment.kind.as_str(), de) {
        ("chat", false) => format!("chat{titled} ({from}{exchanges}, file {}, SHA-256 {hash})", attachment.file),
        ("chat", true) => format!("Chat{titled} ({from}{exchanges}, Datei {}, SHA-256 {hash})", attachment.file),
        ("text", false) => format!("pasted text (file {}, SHA-256 {hash})", attachment.file),
        ("text", true) => format!("eingefügter Text (Datei {}, SHA-256 {hash})", attachment.file),
        (_, false) => format!("file “{name}” ({}, SHA-256 {hash})", attachment.file),
        (_, true) => format!("Datei „{name}“ ({}, SHA-256 {hash})", attachment.file),
    }
}

/// A kept file as it is found when the appendix is written.
#[derive(Debug, Clone, PartialEq)]
pub enum Kept {
    /// A conversation the editor read when it was kept.
    Chat(Chat),
    /// Pasted text, as it was.
    Text(String),
    /// Another file: named, not printed.
    File,
    /// The file is no longer what the log says it was.
    Changed,
    Missing,
}

/// The appendix of AI use outside the editor: every statement that has files kept with it, each
/// file by name and SHA-256, and the chats among them in full. `kept` gives a file as it is now.
/// None of this was seen by the editor, and the appendix says so. Editor profile only.
pub fn outside_appendix(entries: &[LogEntry], kept: &dyn Fn(&Attachment) -> Kept, name: &str, lang: Lang, format: DocFormat) -> String {
    let de = lang == Lang::De;
    let pick = |en: &str, german: &str| if de { german.to_string() } else { en.to_string() };
    let title = pick("Appendix: AI use outside the editor", "Anhang: KI-Nutzung außerhalb des Editors");
    let intro = if de {
        format!(
            "Chats und Dateien aus anderen KI-Werkzeugen zur Arbeit „{name}“, wie die Autorin oder der Autor sie abgelegt hat. Der Editor hat diese Nutzung nicht gesehen. \
             Die Prüfsumme (SHA-256) zeigt, dass eine Datei seit dem Ablegen unverändert ist, nicht, dass der Chat so stattgefunden hat. \
             Werkzeugaufrufe, Dateien und Bilder innerhalb eines Chats sind ausgelassen und gezählt."
        )
    } else {
        format!(
            "Chats and files from other AI tools for “{name}”, as the author kept them. The editor did not see this use. \
             The checksum (SHA-256) shows that a file is unchanged since it was kept, not that the chat took place as it says. \
             Tool calls, files and pictures inside a chat are left out and counted."
        )
    };
    let (asked_head, answer_head) = (pick("Asked", "Gefragt"), pick("Answered", "Geantwortet"));
    let changed = pick("This file was changed after it was kept; it is not printed.", "Diese Datei wurde nach dem Ablegen verändert; sie wird nicht abgedruckt.");
    let missing = pick("This file is no longer there.", "Diese Datei ist nicht mehr vorhanden.");
    let not_printed = pick("Kept as a file; not printed here.", "Als Datei abgelegt; hier nicht abgedruckt.");
    let about = |chat: &Chat| -> String {
        let mut parts: Vec<String> = Vec::new();
        if !chat.model.is_empty() {
            parts.push(format!("{} {}", pick("Model:", "Modell:"), chat.model));
        }
        if !chat.date.is_empty() {
            parts.push(format!("{} {}", pick("Begun:", "Begonnen:"), chat.date));
        }
        if chat.left_out() > 0 {
            parts.push(format!("{} {}", pick("Tool calls, files and pictures left out:", "Ausgelassene Werkzeugaufrufe, Dateien und Bilder:"), chat.left_out()));
        }
        if chat.other_branches > 0 {
            parts.push(format!("{} {}", pick("Messages on branches not continued, left out:", "Ausgelassene Nachrichten auf nicht fortgeführten Zweigen:"), chat.other_branches));
        }
        parts.join(" · ")
    };
    let or_dash = |text: &str| if text.trim().is_empty() { "–".to_string() } else { text.trim().to_string() };
    let quoted = |text: &str| -> Vec<String> { py_splitlines(&or_dash(text)).iter().map(|line| format!("> {line}")).collect() };
    let statements: Vec<ExternalEntry> = crate::types::external_uses(entries).into_iter().filter(|stated| !stated.attachments.is_empty()).collect();
    let kept_uses = crate::types::kept_uses(entries);
    // what the author did with a chat, under its heading
    let used = |attachment: &Attachment| {
        kept_use(attachment, &kept_uses, lang).map(|use_| {
            let mut chars = use_.chars();
            chars.next().map(|first| format!("{}{}.", first.to_uppercase(), chars.as_str())).unwrap_or_default()
        })
    };
    let heading = |stated: &ExternalEntry| {
        let model = if stated.model.trim().is_empty() { String::new() } else { format!(" ({})", stated.model.trim()) };
        let date = if stated.date.trim().is_empty() { String::new() } else { format!("{}: ", stated.date.trim()) };
        format!("{date}{}{model}", stated.tool.trim())
    };

    let mut out: Vec<String> = Vec::new();
    match format {
        DocFormat::Md => {
            out.extend([format!("# {title}"), String::new(), intro, String::new()]);
            for stated in &statements {
                out.extend([
                    format!("## {}", heading(stated)),
                    String::new(),
                    format!("{} {}", pick("Used for:", "Verwendet für:"), py_squash(&stated.purpose, None)),
                    String::new(),
                ]);
                for attachment in &stated.attachments {
                    out.extend([format!("### {}", attachment_line(attachment, lang, true)), String::new()]);
                    if let Some(used) = used(attachment) {
                        out.extend([used, String::new()]);
                    }
                    match kept(attachment) {
                        Kept::Chat(chat) => {
                            if !about(&chat).is_empty() {
                                out.extend([about(&chat), String::new()]);
                            }
                            for (number, turn) in chat.turns.iter().enumerate() {
                                let when = if turn.at.is_empty() { String::new() } else { format!(" · {}", minute(&turn.at)) };
                                out.extend([format!("**{}. {asked_head}{when}:**", number + 1), String::new()]);
                                out.extend(quoted(&turn.prompt));
                                out.extend([String::new(), format!("**{answer_head}:**"), String::new()]);
                                out.extend(quoted(&turn.answer));
                                out.push(String::new());
                            }
                        }
                        Kept::Text(text) => {
                            out.extend(quoted(&text));
                            out.push(String::new());
                        }
                        Kept::File => out.extend([not_printed.clone(), String::new()]),
                        Kept::Changed => out.extend([changed.clone(), String::new()]),
                        Kept::Missing => out.extend([missing.clone(), String::new()]),
                    }
                }
            }
        }
        DocFormat::Tex => {
            let e = tex_escape;
            out.extend(tex_note(lang));
            out.extend([format!("\\section*{{{}}}", e(&title)), String::new(), e(&intro), String::new()]);
            for stated in &statements {
                out.extend([
                    format!("\\subsection*{{{}}}", e(&heading(stated))),
                    format!("{} {}", e(&pick("Used for:", "Verwendet für:")), e(&py_squash(&stated.purpose, None))),
                    String::new(),
                ]);
                for attachment in &stated.attachments {
                    // a checksum has no place to break; the line is ragged so it need not be stretched
                    out.extend(["{\\raggedright\\sloppy".to_string(), format!("\\textbf{{{}}}\\par}}", breakable_hash(&e(&attachment_line(attachment, lang, true))))]);
                    if let Some(used) = used(attachment) {
                        out.push(format!("{}\\par", e(&used)));
                    }
                    match kept(attachment) {
                        Kept::Chat(chat) => {
                            if !about(&chat).is_empty() {
                                out.push(format!("{}\\par", e(&about(&chat))));
                            }
                            out.push("\\begin{enumerate}".into());
                            for turn in &chat.turns {
                                let when = if turn.at.is_empty() { String::new() } else { format!(" ({})", minute(&turn.at)) };
                                out.push(format!("  \\item \\textit{{{}{}:}} {}", e(&asked_head), e(&when), e(&py_squash(&or_dash(&turn.prompt), None))));
                                out.push(format!("  \\\\ \\textit{{{}:}} {}", e(&answer_head), e(&py_squash(&or_dash(&turn.answer), None))));
                            }
                            out.push("\\end{enumerate}".into());
                        }
                        Kept::Text(text) => out.extend(["\\begin{quote}".to_string(), e(&py_squash(&or_dash(&text), None)), "\\end{quote}".to_string()]),
                        Kept::File => out.push(e(&not_printed)),
                        Kept::Changed => out.push(e(&changed)),
                        Kept::Missing => out.push(e(&missing)),
                    }
                    out.push(String::new());
                }
            }
        }
    }
    out.join("\n")
}

/// A checksum may be broken after every eight characters.
fn breakable_hash(escaped: &str) -> String {
    let mut out = String::new();
    let mut run = 0;
    for c in escaped.chars() {
        run = if c.is_ascii_hexdigit() { run + 1 } else { 0 };
        out.push(c);
        if run > 0 && run % 8 == 0 {
            out.push_str("\\allowbreak{}");
        }
    }
    out
}
