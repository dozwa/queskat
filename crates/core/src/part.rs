//! A part of the document to review: the author marks a selection or sections by their headings,
//! and an expert or an action comments on those lines only. Lines keep the numbers they have in the
//! whole document, so a point's place still leads to the right line. The rest of the document is
//! context the AI may read, unless the author sends the part alone.

use crate::disclosure::Lang;
use crate::tools::numbered;
use crate::words::Format;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// A section as its heading opens it: its lines run to the next heading of its level or above,
/// so a section holds its subsections.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub title: String,
    /// 1 for the document's highest headings.
    pub level: usize,
    /// The heading's line, and the section's last line; both count from 1.
    pub from: usize,
    pub to: usize,
}

static MD_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*?)\s*#*\s*$").unwrap());

/// (rank, title, line) of every heading; a smaller rank is a higher heading.
fn headings(text: &str, format: Format) -> Vec<(usize, String, usize)> {
    if format == Format::Latex {
        return crate::latex::headings(&crate::latex::without_comments(text)).into_iter().map(|heading| (heading.rank, heading.title, heading.line)).collect();
    }
    let mut found = Vec::new();
    let mut fence: Option<&str> = None;
    let mut in_front_matter = false;
    for (n, line) in text.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if n == 0 && line.trim_end() == "---" {
            in_front_matter = true;
        } else if in_front_matter {
            in_front_matter = !matches!(line.trim_end(), "---" | "...");
        } else if let Some(open) = fence {
            if trimmed.starts_with(open) {
                fence = None;
            }
        } else if trimmed.starts_with("```") {
            fence = Some("```");
        } else if trimmed.starts_with("~~~") {
            fence = Some("~~~");
        } else if let Some(heading) = MD_HEADING.captures(line) {
            found.push((heading[1].len(), heading[2].to_string(), n + 1));
        }
    }
    found
}

/// The document's sections, in the order of their headings.
pub fn sections(text: &str, format: Format) -> Vec<Section> {
    let found = headings(text, format);
    let last = text.split('\n').count();
    let top = found.iter().map(|(rank, _, _)| *rank).min().unwrap_or(0);
    found
        .iter()
        .enumerate()
        .map(|(n, (rank, title, line))| Section {
            title: title.clone(),
            level: rank - top + 1,
            from: *line,
            to: found[n + 1..].iter().find(|(next, _, _)| next <= rank).map_or(last, |(_, _, next)| next - 1),
        })
        .collect()
}

/// What the author marked for a review.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Part {
    /// The lines, as (first, last) counted from 1, both in.
    pub ranges: Vec<(usize, usize)>,
    /// The headings of the sections marked; none when the lines are a selection.
    pub sections: Vec<String>,
    /// The AI is given these lines alone, and not the rest of the document as context.
    pub alone: bool,
}

fn span((from, to): (usize, usize)) -> String {
    if from == to {
        format!("{from}")
    } else {
        format!("{from}–{to}")
    }
}

impl Part {
    /// The part in order, within a document of `lines` lines, with ranges that touch put together;
    /// None when nothing is marked.
    pub fn within(mut self, lines: usize) -> Option<Part> {
        let mut ranges: Vec<(usize, usize)> = self.ranges.iter().map(|(from, to)| ((*from).max(1), (*to).min(lines))).filter(|(from, to)| from <= to).collect();
        ranges.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (from, to) in ranges {
            match merged.last_mut() {
                Some(last) if from <= last.1 + 1 => last.1 = last.1.max(to),
                _ => merged.push((from, to)),
            }
        }
        self.ranges = merged;
        (!self.ranges.is_empty()).then_some(self)
    }

    pub fn holds(&self, line: usize) -> bool {
        self.ranges.iter().any(|(from, to)| (*from..=*to).contains(&line))
    }

    /// The part in words: "lines 40–88 (Discussion)".
    pub fn label(&self, lang: Lang) -> String {
        let one = self.ranges.len() == 1 && self.ranges[0].0 == self.ranges[0].1;
        let word = match (lang, one) {
            (Lang::De, true) => "Zeile",
            (Lang::De, false) => "Zeilen",
            (Lang::En, true) => "line",
            (Lang::En, false) => "lines",
        };
        let lines = self.ranges.iter().copied().map(span).collect::<Vec<_>>().join(", ");
        if self.sections.is_empty() {
            format!("{word} {lines}")
        } else {
            format!("{word} {lines} ({})", self.sections.join("; "))
        }
    }

    /// What whoever answers is told about the part.
    pub fn rules(&self) -> String {
        let rest = if self.alone {
            "You are given these lines alone, with the numbers they have in the whole document, and the document's headings to place them. \
             You cannot read the rest: do not guess at what it says, and where a remark would depend on it, say so in the remark."
        } else {
            "The rest of the document is context: read it to understand the part, and do not review it."
        };
        format!(
            "# The part to review\n\nThe author asked for a review of one part of the document, not of all of it: {}.\n\
             - Comment on these lines only. Every place you name lies in them.\n\
             - {rest}\n\
             - Say nothing about how the rest is written, and do not judge the document as a whole: what you say holds for this part.",
            self.label(Lang::En)
        )
    }

    /// The lines of the part alone, numbered as in the whole document, after the document's headings.
    pub fn numbered(&self, text: &str, format: Format) -> String {
        let whole = numbered(text);
        let lines: Vec<&str> = whole.split('\n').collect();
        let mut out = String::from("The document's headings, with their lines:\n");
        let outline = sections(text, format);
        if outline.is_empty() {
            out.push_str("(none)\n");
        }
        for section in &outline {
            out.push_str(&format!("{}{} (line {})\n", "  ".repeat(section.level - 1), section.title, section.from));
        }
        for (from, to) in &self.ranges {
            out.push_str(&format!("\nLines {} of {}:\n", span((*from, *to)), lines.len()));
            out.push_str(&lines[from - 1..(*to).min(lines.len())].join("\n"));
            out.push('\n');
        }
        out.push_str("\nYou were not given the other lines.");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "---\ntitle: A\n---\n# Intro\ntext\n## Aim\ntext\n```\n# no heading\n```\n# Methods\ntext\n### Deep\ntext\n# End";

    #[test]
    fn a_section_runs_to_the_next_heading_of_its_level_and_holds_its_subsections() {
        let found: Vec<(String, usize, usize, usize)> = sections(TEXT, Format::Markdown).into_iter().map(|s| (s.title, s.level, s.from, s.to)).collect();
        assert_eq!(
            found,
            vec![
                ("Intro".to_string(), 1, 4, 10),
                ("Aim".to_string(), 2, 6, 10),
                ("Methods".to_string(), 1, 11, 14),
                ("Deep".to_string(), 3, 13, 14),
                ("End".to_string(), 1, 15, 15)
            ]
        );
    }

    #[test]
    fn latex_sections_are_read_by_their_commands() {
        let text = "\\documentclass{article}\n\\begin{document}\n\\section{One}\na\n% \\section{Not}\n\\subsection{Sub}\nb\n\\section{Two}\nc\n\\end{document}";
        let found: Vec<(String, usize, usize, usize)> = sections(text, Format::Latex).into_iter().map(|s| (s.title, s.level, s.from, s.to)).collect();
        assert_eq!(found, vec![("One".to_string(), 1, 3, 7), ("Sub".to_string(), 2, 6, 7), ("Two".to_string(), 1, 8, 10)]);
    }

    #[test]
    fn ranges_are_put_in_order_and_together_and_kept_inside_the_document() {
        let part = Part { ranges: vec![(11, 14), (4, 5), (6, 10), (40, 50), (0, 2)], ..Default::default() }.within(15).unwrap();
        assert_eq!(part.ranges, vec![(1, 2), (4, 14)]);
        assert!(part.holds(9) && !part.holds(3));
        assert_eq!(Part { ranges: vec![(20, 30)], ..Default::default() }.within(15), None);
    }

    #[test]
    fn the_label_names_lines_and_sections() {
        let part = Part { ranges: vec![(4, 10), (15, 15)], sections: vec!["Intro".into(), "End".into()], alone: false };
        assert_eq!(part.label(Lang::En), "lines 4–10, 15 (Intro; End)");
        assert_eq!(Part { ranges: vec![(7, 7)], ..Default::default() }.label(Lang::De), "Zeile 7");
    }

    #[test]
    fn a_part_alone_is_numbered_as_in_the_whole_document() {
        let part = Part { ranges: vec![(11, 12)], sections: vec!["Methods".into()], alone: true };
        let given = part.numbered(TEXT, Format::Markdown);
        assert!(given.contains("Lines 11–12 of 15:\n11| # Methods\n12| text\n"));
        assert!(given.contains("Intro (line 4)\n  Aim (line 6)\n"));
        assert!(!given.contains("5| text"));
    }
}
