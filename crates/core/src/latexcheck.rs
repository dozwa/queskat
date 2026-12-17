//! Hints on a LaTeX text, before LaTeX is run on it: what does not match (a brace, an
//! environment) and what leads nowhere (a reference, a citation, a file, a picture). They are the
//! editor's own reading of the few cases an author runs into, as `exportcheck` in the window is
//! for markdown; they do not replace LaTeX's, and a document that defines its own commands for
//! these things can have a hint where LaTeX would be content.
//!
//! The text is the open file's. What the rest of the document holds (its other files' labels,
//! the keys its bibliography lacks) is given by the app, which reads the files.

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

/// One hint: its rule, where it is in the text, and what it is about.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Hint {
    /// The rule's name, as the window knows it: `braceOpen`, `braceClose`, `beginOpen`, `endAlone`,
    /// `labelTwice`, `refNothing`, `citeNothing`, `fileMissing`, `pictureMissing`, `chktex`.
    pub rule: &'static str,
    /// The line, counted from 1.
    pub line: usize,
    /// What is marked, as places in the text counted as the window counts them (UTF-16).
    pub from: usize,
    pub to: usize,
    /// What the hint is about: the environment, the label, the key, the file; for ChkTeX the number of its warning.
    pub name: String,
    /// What else there is to say: the other file a label is in; for ChkTeX its sentence.
    pub more: String,
}

/// What the app knows of the document beyond the open file.
pub struct Known<'a> {
    /// The labels the document's other files define, each with its file.
    pub labels_elsewhere: &'a [(String, String)],
    /// The keys cited that no bibliography of the document has; None where it has no bibliography to look in.
    pub unknown_keys: Option<&'a [String]>,
    /// The files taken in that are not there, as `latex::taken_in` names them.
    pub missing_files: &'a [String],
    /// Whether a picture, as the text names it, is there; None where that cannot be said (the document sets `\graphicspath`).
    pub has_picture: Option<&'a dyn Fn(&str) -> bool>,
}

/// The most hints one look gives: a text that is broken throughout is not helped by a thousand.
pub const MOST: usize = 200;

/// Environments whose content is not LaTeX to read.
const VERBATIM: [&str; 8] = ["verbatim", "verbatim*", "Verbatim", "lstlisting", "minted", "comment", "filecontents", "filecontents*"];

static COMMAND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\(begin|end)\s*\{([^{}\s]*)\}").unwrap());
static LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\label\s*\{([^{}]*)\}").unwrap());
static LABEL_OPTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\[,]\s*label\s*=\s*\{?([^,\]{}]+)").unwrap());
static REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\(?:ref|eqref|pageref|autoref|nameref|cref|Cref|vref|Vref)\*?\s*\{([^{}]*)\}").unwrap());
static CITE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[A-Za-z]*[Cc]ite[A-Za-z]*\*?\s*(?:\[[^\]]*\]\s*){0,2}\{([^{}]*)\}").unwrap());
static TAKEN_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\(?:input|include|subfile)\s*\{([^{}]*)\}").unwrap());
static PICTURE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\includegraphics\*?\s*(?:\[[^\]]*\]\s*)?\{([^{}]*)\}").unwrap());

fn is_escaped(text: &str, at: usize) -> bool {
    text.as_bytes()[..at].iter().rev().take_while(|b| **b == b'\\').count() % 2 == 1
}

/// The text with what LaTeX does not read as LaTeX blanked out: comments, verbatim environments,
/// `\verb`. Every byte keeps its place, so that a place found here is a place in the text.
fn masked(text: &str) -> String {
    let mut out = text.as_bytes().to_vec();
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for byte in &mut out[from..to] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    };
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with('%') && !is_escaped(text, at) {
            let end = rest.find('\n').map_or(text.len(), |n| at + n);
            blank(&mut out, at, end);
            at = end;
        } else if rest.starts_with("\\verb") && !is_escaped(text, at) && !rest[5..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            let after = &rest[5..].trim_start_matches('*');
            let from = text.len() - after.len();
            // up to and with what ends it: the mark again, which may be a character of several bytes, or the line's end
            let end = after
                .chars()
                .next()
                .and_then(|mark| {
                    let inside = &after[mark.len_utf8()..];
                    inside.find([mark, '\n']).map(|n| from + mark.len_utf8() + n + inside[n..].chars().next().map_or(1, char::len_utf8))
                })
                .unwrap_or(text.len());
            blank(&mut out, from.min(end), end);
            at = end.max(at + 5);
        } else if let Some(name) = rest.strip_prefix("\\begin{").and_then(|after| after.split_once('}')).map(|(name, _)| name).filter(|name| VERBATIM.contains(name)) {
            let from = at + "\\begin{}".len() + name.len();
            let closing = format!("\\end{{{name}}}");
            let end = text[from..].find(&closing).map_or(text.len(), |n| from + n);
            blank(&mut out, from, end);
            at = end;
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    // only ASCII spaces were put in, over whole characters: the bytes are still text
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

/// The labels a text defines, as LaTeX would know them: `\label{…}`, and `label=…` among the options of an environment.
pub fn labels(text: &str) -> Vec<String> {
    let read = masked(text);
    // an option stands where a listing begins, which is blanked with the listing: it is read in the text as it is
    LABEL.captures_iter(&read).chain(LABEL_OPTION.captures_iter(text)).map(|found| found[1].trim().to_string()).filter(|label| !label.is_empty()).collect()
}

/// The names in a group that takes several (`\cref{a,b}`), each with its place.
fn names(group: regex::Match) -> Vec<(String, usize, usize)> {
    let mut at = group.start();
    let mut found = Vec::new();
    for part in group.as_str().split(',') {
        let name = part.trim();
        if !name.is_empty() {
            let from = at + (part.len() - part.trim_start().len());
            found.push((name.to_string(), from, from + name.len()));
        }
        at += part.len() + 1;
    }
    found
}

/// The hints on `text`, in the order of the text.
pub fn check(text: &str, known: &Known) -> Vec<Hint> {
    let read = masked(text);
    let mut found: Vec<(usize, usize, &'static str, String, String)> = Vec::new();

    // braces: each one that opens is closed, and none closes that did not open
    let mut open: Vec<usize> = Vec::new();
    for (at, c) in read.char_indices() {
        match c {
            '{' if !is_escaped(&read, at) => open.push(at),
            '}' if !is_escaped(&read, at) && open.pop().is_none() => found.push((at, at + 1, "braceClose", String::new(), String::new())),
            _ => {}
        }
    }
    // marked with the command it belongs to, where there is one: a single brace is hard to see
    let with_command = |at: usize| at - read[..at].bytes().rev().take_while(u8::is_ascii_alphabetic).count();
    found.extend(open.iter().map(|at| {
        (
            Some(with_command(*at)).filter(|from| *from > 0 && *from < *at && read.as_bytes()[from - 1] == b'\\').map_or(*at, |from| from - 1),
            at + 1,
            "braceOpen",
            String::new(),
            String::new(),
        )
    }));

    // environments, in the body: a preamble defines commands out of halves of them
    let body = read.find("\\begin{document}").unwrap_or(0);
    let mut begun: Vec<(String, usize, usize)> = Vec::new();
    for command in COMMAND.captures_iter(&read[body..]) {
        let (whole, name) = (command.get(0).unwrap(), command[2].to_string());
        let (from, to) = (body + whole.start(), body + whole.end());
        if &command[1] == "begin" {
            begun.push((name, from, to));
        } else if let Some(at) = begun.iter().rposition(|(other, _, _)| *other == name) {
            // what was begun after it and not ended is left open
            found.extend(begun.drain(at + 1..).map(|(other, from, to)| (from, to, "beginOpen", other, String::new())));
            begun.pop();
        } else {
            found.push((from, to, "endAlone", name, String::new()));
        }
    }
    found.extend(begun.into_iter().map(|(name, from, to)| (from, to, "beginOpen", name, String::new())));

    // labels: one name, one place
    let mut own: Vec<String> = Vec::new();
    for label in LABEL.captures_iter(&read) {
        let (group, name) = (label.get(1).unwrap(), label[1].trim().to_string());
        if name.is_empty() {
            continue;
        }
        if own.contains(&name) {
            found.push((group.start(), group.end(), "labelTwice", name.clone(), String::new()));
        } else if let Some((_, file)) = known.labels_elsewhere.iter().find(|(other, _)| *other == name) {
            found.push((group.start(), group.end(), "labelTwice", name.clone(), file.clone()));
        }
        own.push(name);
    }
    own.extend(LABEL_OPTION.captures_iter(text).map(|found| found[1].trim().to_string()));
    for reference in REF.captures_iter(&read) {
        for (name, from, to) in names(reference.get(1).unwrap()) {
            // a name made by a command (`\ref{fig:\name}`) is not one to look up
            if !name.contains(['\\', '#']) && !own.contains(&name) && !known.labels_elsewhere.iter().any(|(other, _)| *other == name) {
                found.push((from, to, "refNothing", name, String::new()));
            }
        }
    }

    if let Some(unknown) = known.unknown_keys {
        for citation in CITE.captures_iter(&read) {
            found.extend(
                names(citation.get(1).unwrap()).into_iter().filter(|(key, _, _)| unknown.contains(key)).map(|(key, from, to)| (from, to, "citeNothing", key, String::new())),
            );
        }
    }

    for taken in TAKEN_IN.captures_iter(&read) {
        let (group, name) = (taken.get(1).unwrap(), taken[1].trim());
        let file = if std::path::Path::new(name).extension().is_some() { name.to_string() } else { format!("{name}.tex") };
        if known.missing_files.contains(&file) {
            found.push((group.start(), group.end(), "fileMissing", file, String::new()));
        }
    }
    if let Some(has_picture) = known.has_picture {
        for picture in PICTURE.captures_iter(&read) {
            let (group, name) = (picture.get(1).unwrap(), picture[1].trim());
            if !name.is_empty() && !name.contains(['\\', '#']) && !has_picture(name) {
                found.push((group.start(), group.end(), "pictureMissing", name.to_string(), String::new()));
            }
        }
    }

    found.sort_by_key(|(from, ..)| *from);
    found.truncate(MOST);
    found.into_iter().map(|(from, to, rule, name, more)| hint(text, from, to, rule, name, more)).collect()
}

/// A hint at the bytes `from..to` of `text`, with its place as the window counts it.
pub fn hint(text: &str, from: usize, to: usize, rule: &'static str, name: String, more: String) -> Hint {
    let (from, to) = (from.min(text.len()), to.min(text.len()));
    let units = |until: usize| text[..until].encode_utf16().count();
    Hint { rule, line: text[..from].matches('\n').count() + 1, from: units(from), to: units(to), name, more }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alone() -> Known<'static> {
        Known { labels_elsewhere: &[], unknown_keys: None, missing_files: &[], has_picture: None }
    }

    #[test]
    fn verbatim_text_between_marks_of_several_bytes_is_left_out_like_any_other() {
        // the mark is two bytes long; what follows it is looked at again, and what is between is not
        let text = "\\verb§a_b§ and \\verb*§x§\n\\label{sec:one} \\verb|\\label{no}| \\verb§\\label{no}§ \\label{sec:two}\n\\verb§open to the line's end\n";
        assert_eq!(labels(text), ["sec:one", "sec:two"]);
        assert!(check(text, &alone()).iter().all(|hint| hint.rule != "label"), "nothing in it is taken for LaTeX");
    }

    /// The hints as rule, line, what is marked, and what it is about.
    fn said<'a>(text: &'a str, known: &Known) -> Vec<(&'static str, usize, &'a str, String)> {
        let units: Vec<u16> = text.encode_utf16().collect();
        check(text, known)
            .into_iter()
            .map(|hint| {
                let marked = String::from_utf16(&units[hint.from..hint.to]).unwrap();
                (hint.rule, hint.line, &text[text.find(&marked).unwrap()..][..marked.len()], hint.name)
            })
            .collect()
    }

    #[test]
    fn a_text_in_which_everything_matches_has_no_hints() {
        let text = "\\documentclass{article}\n\\newcommand{\\bi}{\\begin{itemize}}\n\\begin{document}\n\\section{One}\\label{sec:one}\nSee~\\ref{sec:one}, 50\\% of \\{them\\}. % a brace { in a comment\n\\begin{verbatim}\n\\begin{nothing} } }\n\\end{verbatim}\n\\verb|}| and \\begin{itemize}\n\\item x\n\\end{itemize}\n\\end{document}\n";
        assert_eq!(check(text, &alone()), vec![]);
    }

    #[test]
    fn a_brace_or_an_environment_that_does_not_match_is_marked_where_it_stands() {
        let text = "A stray } here.\n\nFür \\emph{one and \\textbf{two}.\n\\begin{itemize}\n\\item \\begin{quote}x\n\\end{itemize}\n\\end{enumerate}\n";
        assert_eq!(
            said(text, &alone()),
            vec![
                ("braceClose", 1, "}", String::new()),
                ("braceOpen", 3, "\\emph{", String::new()),
                ("beginOpen", 5, "\\begin{quote}", "quote".to_string()),
                ("endAlone", 7, "\\end{enumerate}", "enumerate".to_string()),
            ]
        );
        // the place is counted as the window counts it: the ü before the command is one unit, not two bytes
        assert_eq!(check(text, &alone())[1].from, "A stray } here.\n\nFür ".chars().count());
    }

    #[test]
    fn a_label_given_twice_and_a_reference_to_none_are_marked_with_what_the_other_files_hold() {
        let elsewhere = [("sec:method".to_string(), "chapters/02-method.tex".to_string())];
        let known = Known { labels_elsewhere: &elsewhere, ..alone() };
        let text = "\\section{A}\\label{sec:a}\n\\section{B}\\label{sec:a}\n\\label{sec:method}\nSee \\ref{sec:a}, \\cref{sec:method, sec:gone} and \\ref{fig:\\name}.\n\\begin{lstlisting}[caption=x, label=lst:code]\n\\end{lstlisting}\n\\ref{lst:code}\n";
        let found = check(text, &known);
        assert_eq!(
            found.iter().map(|hint| (hint.rule, hint.line, hint.name.as_str(), hint.more.as_str())).collect::<Vec<_>>(),
            vec![("labelTwice", 2, "sec:a", ""), ("labelTwice", 3, "sec:method", "chapters/02-method.tex"), ("refNothing", 4, "sec:gone", "")]
        );
    }

    #[test]
    fn a_citation_a_file_and_a_picture_that_are_not_there_are_marked_where_that_can_be_known() {
        let text = "As shown~\\cite[p.~3]{smith2020, ghost1999} and \\citep{ghost1999}.\n\\input{chapters/intro}\n\\input{chapters/gone}\n\\includegraphics[width=\\linewidth]{figures/plot}\n\\includegraphics{figures/lost.png}\n";
        let (unknown, missing) = (["ghost1999".to_string()], ["chapters/gone.tex".to_string()]);
        let has = |name: &str| name == "figures/plot";
        let known = Known { labels_elsewhere: &[], unknown_keys: Some(&unknown), missing_files: &missing, has_picture: Some(&has) };
        assert_eq!(
            said(text, &known),
            vec![
                ("citeNothing", 1, "ghost1999", "ghost1999".to_string()),
                ("citeNothing", 1, "ghost1999", "ghost1999".to_string()),
                ("fileMissing", 3, "chapters/gone", "chapters/gone.tex".to_string()),
                ("pictureMissing", 5, "figures/lost.png", "figures/lost.png".to_string()),
            ]
        );
        // a document without a bibliography, or one that says itself where its pictures are, gets no hint the editor cannot stand behind
        assert_eq!(check(text, &alone()), vec![]);
    }
}
