//! A report: what an expert, or the assistant on a request for feedback, answers with. It is a
//! verdict on the whole and single points, each a problem or an observation with its place, its
//! finding, why it matters and a hint. The model writes it as plain lines (`rules`), the editor
//! reads them (`parse`) and keeps the points with the answer in the log, so that the author can
//! say of each point what became of it (`set_points`). What the author did with the answer as a
//! whole follows from its points (`derived`), and is not asked for a second time.
//!
//! An expert asks the author no questions: questions are the author's.

use crate::turn::Workspace;
use crate::types::{AnnotationEntry, LogEntry, PointEntry};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

/// How many points a report may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Extent {
    /// The three that matter most.
    Few,
    /// Up to seven.
    #[default]
    Several,
    /// Whatever is noticed.
    All,
}

/// From which weight on something is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Threshold {
    /// Major problems only.
    Major,
    /// Major and medium problems.
    Medium,
    /// Minor problems and observations too.
    #[default]
    All,
}

/// How much a point says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Detail {
    /// The finding alone.
    Finding,
    /// The finding and why it matters.
    Why,
    /// The finding, why it matters, and a hint.
    #[default]
    Hint,
}

/// The form of a report, as it holds for one question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Form {
    pub extent: Extent,
    pub threshold: Threshold,
    pub detail: Detail,
}

/// What is set of the form in one place (with a question, for a document): whatever is `None` is as the next place says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FormChoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extent: Option<Extent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<Threshold>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Detail>,
}

/// One of a setting's words ('few', 'major', 'why'…) as the value it names; None for any other word.
pub fn word<T: serde::de::DeserializeOwned>(word: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(word.to_string())).ok()
}

impl Form {
    /// This form with what a choice sets differently.
    pub fn with(self, choice: FormChoice) -> Form {
        Form { extent: choice.extent.unwrap_or(self.extent), threshold: choice.threshold.unwrap_or(self.threshold), detail: choice.detail.unwrap_or(self.detail) }
    }
}

/// Who writes the report: the verdict is in an expert's own voice, and plain from the assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writer {
    Expert,
    Assistant,
}

/// What the model is told about the form of its answer.
pub fn rules(form: Form, writer: Writer) -> String {
    let verdict = match writer {
        Writer::Expert => "one sober sentence on the text as a whole, from your perspective and in your voice",
        Writer::Assistant => "what works in the text and what to take on first, in at most two sober sentences",
    };
    let extent = match form.extent {
        Extent::Few => "Report the 3 points that matter most, and no more.",
        Extent::Several => "Report at most 7 points: the ones that matter most.",
        Extent::All => "Report every point you notice, at most 20.",
    };
    let threshold = match form.threshold {
        Threshold::Major => "Report major problems only: no medium or minor problems and no observations.",
        Threshold::Medium => "Report major and medium problems only: no minor problems and no observations.",
        Threshold::All => "Minor problems and observations are welcome where they help.",
    };
    let (fields, detail) = match form.detail {
        Detail::Finding => ("Finding: what you noticed, in one or two sentences.", "Write the Finding line only: no Why and no Hint."),
        Detail::Why => ("Finding: what you noticed, in one or two sentences.\nWhy: why it matters for the reader or the argument.", "Write the Finding and the Why line: no Hint."),
        Detail::Hint => (
            "Finding: what you noticed, in one or two sentences.\nWhy: why it matters for the reader or the argument.\nHint: where the author can start, or which principle applies.",
            "Write all three lines for a problem. An observation needs its Finding only.",
        ),
    };
    format!(
        "## Output format
Your answer is a report of single points in exactly this form, and nothing else: no greeting, no summary, no closing words.

VERDICT: {verdict}

### Problem | major | line 42
{fields}

### Observation | line 57
Finding: what you noticed.

- The words VERDICT, Problem, Observation, major, medium, minor, line, Finding, Why and Hint are written exactly so, in English, whatever language the rest is in.
- A **Problem** is something the author should change. It has a weight: major (the argument or the result does not hold without a change), medium (a reader stumbles or is misled), minor (a small thing). An **Observation** is something worth knowing that needs no change; it has no weight.
- The place is `line 42` or `lines 42-45`, as read_document numbers them. Where no line fits, a quote of at most 10 words in quotation marks takes its place; a point about the whole text has no place.
- One thing per point. Problems come first, the weightiest first.
- {extent} {threshold} {detail}
- A Hint is a statement, never a question and never a sentence for the manuscript. You ask the author no questions anywhere in the report: questions are the author's to ask.
- If nothing is worth reporting, write the VERDICT line alone."
    )
}

/// What an expert is told about a reply in a conversation: it is no report.
pub const REPLY_RULES: &str = "## Output format
This is a reply in a conversation, not a report: answer directly, in your voice, in a few sentences or a short list. No VERDICT line and no points.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Problem,
    Observation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weight {
    Major,
    Medium,
    Minor,
}

/// One point of a report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Point {
    /// Its name within its report: 'p1', 'p2', … in the order the points are shown.
    pub id: String,
    pub kind: Kind,
    /// A problem's weight; an observation has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<Weight>,
    /// The line of the document it is about; 0 when it names none.
    #[serde(default)]
    pub line: usize,
    /// The last line, where it is about several; else 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub to: usize,
    /// The words of the document it is about, where it names no line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quote: String,
    pub finding: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hint: String,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A report as the log keeps it with its answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Report {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub verdict: String,
    #[serde(default)]
    pub points: Vec<Point>,
    /// What the answer said besides: text that is neither the verdict nor part of a point.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rest: String,
}

static VERDICT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\s#>*_]*(?:verdict|gesamturteil|urteil)[\s*_]*:[\s*_]*(.*)$").unwrap());
static HEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(#{1,6}\s*|\*\*\s*)?(?:\d+[.)]\s*)?(problems?|observations?|beobachtung(?:en)?)\b[\s*_:]*(.*)$").unwrap());
static FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\s\-*•>_]*(finding|why|hint|befund|warum|hinweis)[\s*_]*:[\s*_]*(.*)$").unwrap());
static PLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:lines?|l\.|zeilen?|z\.)\s*(\d+)(?:\s*(?:[-–—]|to|bis)\s*(\d+))?$").unwrap());

/// The words of a part of a heading, without the marks around them.
fn bare(part: &str) -> &str {
    part.trim().trim_matches(|c: char| c == '*' || c == '_' || c == '`' || c.is_whitespace())
}

/// A point's heading after its kind: weight and place, in any order, set apart by `|` or `·`.
fn read_head(point: &mut Point, rest: &str) {
    for part in rest.split(['|', '·']).map(bare).filter(|part| !part.is_empty()) {
        let weight = match part.to_lowercase().as_str() {
            "major" | "schwer" | "high" | "hoch" => Some(Weight::Major),
            "medium" | "mittel" => Some(Weight::Medium),
            "minor" | "klein" | "low" | "gering" => Some(Weight::Minor),
            _ => None,
        };
        if weight.is_some() {
            point.weight = weight;
        } else if let Some(found) = PLACE.captures(part) {
            point.line = found[1].parse().unwrap_or(0);
            point.to = found.get(2).and_then(|to| to.as_str().parse().ok()).filter(|to| *to > point.line).unwrap_or(0);
        } else if !matches!(part.to_lowercase().as_str(), "whole text" | "whole document" | "ganzer text" | "gesamter text") {
            point.quote = part.trim_matches(|c: char| "\"'“”„‚‘’«»".contains(c)).trim().to_string();
        }
    }
}

/// The report an answer holds; None when it has neither a verdict nor a point, so that an answer
/// in free words stays the text it is.
pub fn parse(answer: &str) -> Option<Report> {
    let mut report = Report::default();
    let mut rest: Vec<&str> = Vec::new();
    /// What the line being read goes on: the verdict, a field of the last point, or nothing.
    #[derive(Clone, Copy, PartialEq)]
    enum Open {
        None,
        Verdict,
        Finding,
        Why,
        Hint,
    }
    let mut open = Open::None;
    let mut is_fenced = false;
    for line in answer.lines() {
        if line.trim_start().starts_with("```") {
            is_fenced = !is_fenced;
            open = Open::None;
            rest.push(line);
            continue;
        }
        if is_fenced {
            rest.push(line);
            continue;
        }
        if line.trim().is_empty() {
            open = Open::None;
            if rest.last().is_some_and(|last| !last.is_empty()) {
                rest.push("");
            }
            continue;
        }
        if let (Some(found), true) = (VERDICT.captures(line), report.verdict.is_empty() && report.points.is_empty()) {
            report.verdict = bare(&found[1]).to_string();
            open = Open::Verdict;
            continue;
        }
        // a heading, or a line in bold, or a bare line with its parts set apart: "Problem | major | line 4"
        if let Some(found) = HEAD.captures(line).filter(|found| found.get(1).is_some() || found[3].contains(['|', '·']) || found[3].trim().is_empty()) {
            let mut point = Point { kind: if found[2].to_lowercase().starts_with('p') { Kind::Problem } else { Kind::Observation }, ..Default::default() };
            read_head(&mut point, &found[3]);
            report.points.push(point);
            open = Open::None;
            continue;
        }
        if let (Some(found), Some(point)) = (FIELD.captures(line), report.points.last_mut()) {
            let said = found[2].trim();
            let (field, now) = match found[1].to_lowercase().as_str() {
                "finding" | "befund" => (&mut point.finding, Open::Finding),
                "why" | "warum" => (&mut point.why, Open::Why),
                _ => (&mut point.hint, Open::Hint),
            };
            if field.is_empty() {
                *field = said.to_string();
            } else if !said.is_empty() {
                field.push(' ');
                field.push_str(said);
            }
            open = now;
            continue;
        }
        // a line that goes on with what the line before began
        let more = line.trim();
        let field = match (open, report.points.last_mut()) {
            (Open::Verdict, _) => Some(&mut report.verdict),
            (Open::Finding, Some(point)) => Some(&mut point.finding),
            (Open::Why, Some(point)) => Some(&mut point.why),
            (Open::Hint, Some(point)) => Some(&mut point.hint),
            _ => None,
        };
        match field {
            Some(field) => {
                if !field.is_empty() {
                    field.push(' ');
                }
                field.push_str(more);
            }
            None => rest.push(line),
        }
    }
    // a point says something, or it is none; what it says first is its finding
    for point in &mut report.points {
        if point.finding.is_empty() {
            point.finding = std::mem::take(if point.why.is_empty() { &mut point.hint } else { &mut point.why });
        }
        match point.kind {
            Kind::Problem => point.weight = point.weight.or(Some(Weight::Medium)),
            Kind::Observation => point.weight = None,
        }
    }
    report.points.retain(|point| !point.finding.is_empty());
    if report.verdict.is_empty() && report.points.is_empty() {
        return None;
    }
    // problems first, the weightiest first; within a weight in the order they were written
    report.points.sort_by_key(|point| (point.kind == Kind::Observation, point.weight));
    for (n, point) in report.points.iter_mut().enumerate() {
        point.id = format!("p{}", n + 1);
    }
    report.rest = rest.join("\n").trim().to_string();
    Some(report)
}

/// What the author can say became of a point: taken up, solved another way, not taken up, or open again.
pub const STATES: [&str; 4] = ["adopted", "adapted", "rejected", "open"];

/// What the author said of one point.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct Said {
    /// 'adopted', 'adapted' or 'rejected'.
    #[serde(rename = "use")]
    pub use_: String,
    pub note: String,
    pub ts: String,
}

/// What the author said of the points of every report, by turn and point: the last word counts,
/// and a point set back to open is not in it.
pub fn states(entries: &[LogEntry]) -> HashMap<&str, BTreeMap<&str, Said>> {
    let mut out: HashMap<&str, BTreeMap<&str, Said>> = HashMap::new();
    for entry in entries {
        let LogEntry::Point(said) = entry else { continue };
        let of_turn = out.entry(&said.reference).or_default();
        if said.use_ == "open" {
            of_turn.remove(said.point.as_str());
        } else {
            of_turn.insert(&said.point, Said { use_: said.use_.clone(), note: said.note.clone().unwrap_or_default(), ts: said.ts.clone() });
        }
    }
    out
}

/// What the author did with a report as a whole, as its points say it: None while a problem is
/// open. Observations may stay open; with nothing said of any point there was nothing to take up.
pub fn derived(report: &Report, said: Option<&BTreeMap<&str, Said>>) -> Option<&'static str> {
    let of = |point: &Point| said.and_then(|said| said.get(point.id.as_str())).map(|said| said.use_.as_str());
    if report.points.iter().any(|point| point.kind == Kind::Problem && of(point).is_none()) {
        return None;
    }
    let uses: Vec<&str> = report.points.iter().filter_map(of).collect();
    Some(match uses.as_slice() {
        [] => "info",
        all if all.iter().all(|use_| *use_ == "adopted") => "adopted",
        all if all.iter().all(|use_| *use_ == "rejected") => "rejected",
        _ => "adapted",
    })
}

/// The log with what follows from the points of its reports: for every report whose problems the
/// author has all spoken of, an annotation of the whole answer, as if the author had made it.
/// Everything that counts, lists or discloses reads the log this way (`Log::read`); the files
/// hold the points only.
pub fn settled(mut entries: Vec<LogEntry>) -> Vec<LogEntry> {
    let mut follow: Vec<LogEntry> = Vec::new();
    {
        let said = states(&entries);
        for entry in &entries {
            let LogEntry::Response(response) = entry else { continue };
            let Some(report) = &response.report else { continue };
            let of_turn = said.get(response.reference.as_str());
            let Some(use_) = derived(report, of_turn) else { continue };
            let ts = of_turn.and_then(|points| points.values().map(|said| said.ts.as_str()).max()).unwrap_or(&response.ts);
            let mut extra = serde_json::Map::new();
            extra.insert("fromPoints".into(), serde_json::Value::Bool(true));
            follow.push(LogEntry::Annotation(AnnotationEntry { reference: response.reference.clone(), ts: ts.to_string(), use_: use_.to_string(), extra, ..Default::default() }));
        }
    }
    entries.extend(follow);
    entries
}

/// How many points of a report, or of several, stand how.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub struct Counts {
    pub problems: usize,
    pub observations: usize,
    pub adopted: usize,
    pub adapted: usize,
    pub rejected: usize,
    pub open: usize,
}

impl Counts {
    pub fn add(&mut self, report: &Report, said: Option<&BTreeMap<&str, Said>>) {
        for point in &report.points {
            match point.kind {
                Kind::Problem => self.problems += 1,
                Kind::Observation => self.observations += 1,
            }
            match said.and_then(|said| said.get(point.id.as_str())).map(|said| said.use_.as_str()) {
                Some("adopted") => self.adopted += 1,
                Some("adapted") => self.adapted += 1,
                Some("rejected") => self.rejected += 1,
                _ => self.open += 1,
            }
        }
    }

    pub fn of(report: &Report, said: Option<&BTreeMap<&str, Said>>) -> Counts {
        let mut counts = Counts::default();
        counts.add(report, said);
        counts
    }
}

/// The author's word on points of one report: what became of them, with an optional comment.
/// 'open' takes an earlier word back. One entry per point goes into the log.
pub fn set_points(workspace: &Workspace, turn: &str, points: &[String], use_: &str, note: &str) -> Result<(), crate::said::Said> {
    if !STATES.contains(&use_) {
        return Err(crate::said!("log.use-unknown", "{given} is not one of {uses}.", given = use_, uses = STATES.join(", ")));
    }
    let entries = workspace.log.read().map_err(|e| e.to_string())?;
    let report = entries
        .iter()
        .find_map(|entry| match entry {
            LogEntry::Response(response) if response.reference == turn => Some(response.report.as_ref()),
            _ => None,
        })
        .ok_or_else(|| crate::said!("log.no-turn", "The log has no turn {turn}.", turn = turn))?
        .ok_or_else(|| crate::said!("log.answer-no-report", "The answer {turn} is no report with points.", turn = turn))?;
    if let Some(unknown) = points.iter().find(|id| !report.points.iter().any(|point| &point.id == *id)) {
        return Err(crate::said!("log.report-no-point", "The report {turn} has no point {point}.", turn = turn, point = unknown));
    }
    let note = note.trim();
    for point in points {
        let entry = PointEntry {
            reference: turn.to_string(),
            point: point.clone(),
            ts: workspace.host.now(),
            use_: use_.to_string(),
            note: (!note.is_empty() && use_ != "open").then(|| note.to_string()),
            ..Default::default()
        };
        workspace.log.append(&LogEntry::Point(entry)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: &str = "VERDICT: The argument holds, the evidence in section 3 does not.

### Observation | line 57
Finding: The term changes from participants to subjects.

### Problem | minor | \"in recent years\"
Finding: The time is not said.
Why: A reader cannot place the claim.
Hint: A year or a source fixes it.

### Problem | major | lines 42-45
Finding: The number has no source.
Why: A reader cannot check it,
and the argument rests on it.
Hint: Every number needs its source where it stands.";

    #[test]
    fn a_report_is_read_into_its_points_with_problems_first_and_the_weightiest_first() {
        let report = parse(REPORT).unwrap();
        assert_eq!(report.verdict, "The argument holds, the evidence in section 3 does not.");
        let heads: Vec<_> = report.points.iter().map(|p| (p.id.as_str(), p.kind, p.weight, p.line, p.to, p.quote.as_str())).collect();
        assert_eq!(
            heads,
            [
                ("p1", Kind::Problem, Some(Weight::Major), 42, 45, ""),
                ("p2", Kind::Problem, Some(Weight::Minor), 0, 0, "in recent years"),
                ("p3", Kind::Observation, None, 57, 0, "")
            ]
        );
        assert_eq!(report.points[0].why, "A reader cannot check it, and the argument rests on it.");
        assert_eq!(report.points[0].hint, "Every number needs its source where it stands.");
        assert_eq!(report.points[2].why, "");
        assert_eq!(report.rest, "");
    }

    #[test]
    fn a_model_that_writes_the_form_its_own_way_is_still_read() {
        let german = "**Gesamturteil:** Trägt.\n\n**Problem · schwer · Zeile 4**\n- **Befund:** Kein Beleg.\n- **Warum:** Nicht prüfbar.\n\n2. Beobachtung | Z. 9\n* Befund: Begriff wechselt.\n\nThanks for reading.\n\n[The answer is incomplete: The author stopped it.]";
        let report = parse(german).unwrap();
        assert_eq!(report.verdict, "Trägt.");
        assert_eq!(report.points.len(), 2);
        assert_eq!(
            (report.points[0].weight, report.points[0].line, report.points[0].finding.as_str(), report.points[0].why.as_str()),
            (Some(Weight::Major), 4, "Kein Beleg.", "Nicht prüfbar.")
        );
        assert_eq!((report.points[1].kind, report.points[1].line), (Kind::Observation, 9));
        // what is no part of the form is kept beside it, the note of an answer cut short too
        assert_eq!(report.rest, "Thanks for reading.\n\n[The answer is incomplete: The author stopped it.]");
        // a problem without a weight is a medium one; a point that says nothing is none
        let bare = parse("### Problem | line 2\nFinding: Unclear.\n\n### Problem | line 3\n").unwrap();
        assert_eq!(bare.points.len(), 1);
        assert_eq!(bare.points[0].weight, Some(Weight::Medium));
    }

    #[test]
    fn an_answer_in_free_words_is_no_report() {
        assert_eq!(parse("On line 3: why subjects and not participants?\n\n1. **Top issue** l.4: Problem with the claim."), None);
        assert_eq!(parse("The problem is the claim in line 4.\nFinding: none."), None);
        // a verdict alone is a report with nothing to take up
        assert_eq!(parse("VERDICT: Nothing to report.").unwrap().points.len(), 0);
    }

    #[test]
    fn what_became_of_the_answer_follows_from_its_points() {
        let report = parse(REPORT).unwrap();
        let said = |uses: &[(&'static str, &str)]| -> BTreeMap<&'static str, Said> {
            uses.iter().map(|(point, use_)| (*point, Said { use_: use_.to_string(), ..Default::default() })).collect()
        };
        assert_eq!(derived(&report, None), None);
        // an open problem keeps the answer open; an open observation does not
        assert_eq!(derived(&report, Some(&said(&[("p1", "adopted"), ("p3", "adopted")]))), None);
        assert_eq!(derived(&report, Some(&said(&[("p1", "adopted"), ("p2", "adopted")]))), Some("adopted"));
        assert_eq!(derived(&report, Some(&said(&[("p1", "rejected"), ("p2", "rejected")]))), Some("rejected"));
        assert_eq!(derived(&report, Some(&said(&[("p1", "adopted"), ("p2", "rejected")]))), Some("adapted"));
        assert_eq!(derived(&report, Some(&said(&[("p1", "adopted"), ("p2", "adopted"), ("p3", "adapted")]))), Some("adapted"));
        // nothing but observations, and none spoken of: there was nothing to take up
        assert_eq!(derived(&parse("### Observation\nFinding: Fine.").unwrap(), None), Some("info"));
        let counts = Counts::of(&report, Some(&said(&[("p1", "adopted"), ("p2", "rejected")])));
        assert_eq!(counts, Counts { problems: 2, observations: 1, adopted: 1, adapted: 0, rejected: 1, open: 1 });
    }

    #[test]
    fn the_form_is_said_in_the_rules_and_a_choice_changes_only_what_it_names() {
        let form = Form::default().with(FormChoice { extent: word("few"), threshold: None, detail: word("why") });
        assert_eq!(form, Form { extent: Extent::Few, threshold: Threshold::All, detail: Detail::Why });
        assert_eq!(word::<Extent>("many"), None);
        let said = rules(form, Writer::Expert);
        assert!(said.contains("Report the 3 points that matter most") && said.contains("no Hint") && !said.contains("\nHint: where"));
        assert!(rules(Form::default(), Writer::Assistant).contains("Hint: where the author can start"));
        // the example the rules give is itself a report the editor reads
        assert_eq!(parse(&rules(Form::default(), Writer::Expert)).map(|report| report.points.len()), Some(2));
    }
}
