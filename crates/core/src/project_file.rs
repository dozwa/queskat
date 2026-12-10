//! A project of several markdown files: a thesis with its chapters, a book, a long report. One
//! file beside them, `<name>.queskat.json`, lists them in their order. Every file keeps its own
//! log, notes and plan as a single document does; the experts, the linked files, the sources and
//! the other settings are the project's and hold in every file (see `Sidecar::settings_dir`).
//!
//! A markdown file that no such file lists is a project of its own, as before.

use crate::host::Host;
use serde::{Deserialize, Serialize};

/// How the name of a project's file ends.
pub const ENDING: &str = ".queskat.json";

/// How it ended before the editor was called QuesKat: such a project's file is still read, and keeps its name.
pub const LEGACY_ENDING: &str = ".cowriting.json";

/// `<name>.queskat.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectFile {
    /// What the editor keeps the project's shared settings under, so that they stay with it when
    /// the project's file is renamed or its folder moved.
    pub id: String,
    /// The project's files in their order, each by its way from the folder of this file, with `/`.
    pub files: Vec<String>,
    /// What the whole project is to say or reach, in the author's words.
    pub goal: String,
    /// How many words the whole project is to have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<u32>,
    /// Whether the AI, asked in one file, may read the project's other files. Off unless the
    /// author switches it on: asked about a chapter, the AI stays with that chapter.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ai_reads_files: bool,
    /// What stands at the head of the whole project when it is exported: its title, who wrote it.
    #[serde(flatten)]
    pub title_page: TitlePage,
    /// What a newer version of the editor wrote here and this one does not know: kept as it is.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// What a document says of itself in its front matter, said once for a project of several files.
/// A chapter is a file of its own with a front matter of its own, or none; a book has one title
/// and one list of authors, and they belong to no single chapter. In an export of the whole
/// project this is the front matter, and that of the files is left out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TitlePage {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    /// Who wrote it, one name each.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub author: Vec<String>,
    /// As the author writes it: a year, a day, "Winter 2027".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(rename = "abstract", skip_serializing_if = "String::is_empty")]
    pub summary: String,
}

impl TitlePage {
    /// The same with nothing but what an author can have meant: no space around a text, no name that is empty.
    pub fn tidied(self) -> TitlePage {
        TitlePage {
            title: self.title.trim().to_string(),
            subtitle: self.subtitle.trim().to_string(),
            author: self.author.iter().map(|name| name.trim().to_string()).filter(|name| !name.is_empty()).collect(),
            date: self.date.trim().to_string(),
            summary: self.summary.trim().to_string(),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == TitlePage::default()
    }

    /// As front matter for pandoc, with the lines around it; empty when nothing is set. Every value is
    /// written as a quoted text, which YAML reads as JSON writes it: a colon or a quote in a title is just that.
    pub fn front_matter(&self) -> String {
        if self.is_empty() {
            return String::new();
        }
        let quoted = |text: &str| serde_json::Value::from(text).to_string();
        let mut lines = vec!["---".to_string()];
        for (name, value) in [("title", &self.title), ("subtitle", &self.subtitle), ("date", &self.date), ("abstract", &self.summary)] {
            if !value.is_empty() {
                lines.push(format!("{name}: {}", quoted(value)));
            }
        }
        if !self.author.is_empty() {
            lines.push("author:".to_string());
            lines.extend(self.author.iter().map(|name| format!("  - {}", quoted(name))));
        }
        lines.push("---".to_string());
        lines.join("\n") + "\n"
    }
}

/// Whether a path names a project's file and not a document.
pub fn is_project_file(path: &str) -> bool {
    ending_of(path).is_some()
}

/// The ending a project's file has: today's or the one from before the rename.
fn ending_of(path: &str) -> Option<&'static str> {
    let lower = path.to_lowercase();
    [ENDING, LEGACY_ENDING].into_iter().find(|ending| lower.ends_with(ending))
}

impl ProjectFile {
    /// The project's file at `path`; `None` when there is none or it cannot be read.
    pub fn load(host: &dyn Host, path: &str) -> Option<ProjectFile> {
        crate::stored::read_as(host, path, &crate::stored::PROJECT_FILE)
    }

    pub fn save(&self, host: &dyn Host, path: &str) -> std::io::Result<()> {
        crate::stored::write(host, path, &crate::stored::PROJECT_FILE, self)
    }

    /// The project's name: its file's name without the ending.
    pub fn name_of(path: &str) -> &str {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        match ending_of(name) {
            Some(ending) => &name[..name.len() - ending.len()],
            None => name,
        }
    }
}
