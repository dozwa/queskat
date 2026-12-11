//! Beginning something new (#87): a single document, markdown or LaTeX, or a project of several
//! files in a folder of its own. What the author says in the dialog "New" (a title, who writes,
//! the chapters) is written into the files, so that the first thing they see is their own work
//! laid out and, for LaTeX, a document that builds at once.
//!
//! A LaTeX project is what LaTeX itself knows: `main.tex` that takes in its chapters with
//! `\input`, and a `references.bib`. It needs no file of the editor's and builds in any other
//! LaTeX editor too. A markdown project is the editor's own: the chapters and a
//! `<name>.queskat.json` that lists them (`queskat_core::project_file`).
//!
//! Nothing that is there already is written over: a file under the chosen name and a folder that
//! holds something are refused in words.

use crate::picture::joined;
use crate::project_files::native;
use queskat_core::host::Host;
use queskat_core::project_file::{ProjectFile, TitlePage, ENDING};
use queskat_core::said;
use queskat_core::said::Said;
use serde::Deserialize;

/// What is begun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    #[default]
    Markdown,
    Latex,
    MarkdownProject,
    LatexProject,
}

impl Kind {
    fn is_latex(self) -> bool {
        matches!(self, Kind::Latex | Kind::LatexProject)
    }
}

/// How a LaTeX document cites: not at all yet, with BibTeX and natbib (there in every usual
/// installation), or with biblatex and Biber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Citing {
    #[default]
    None,
    Bibtex,
    Biblatex,
}

/// What the dialog "New" asked. Everything but the kind may be left empty.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Begin {
    pub kind: Kind,
    pub title: String,
    /// Who writes it, one name each.
    pub author: Vec<String>,
    /// For a LaTeX project: `article`, `report` or `book`. A single LaTeX document is an article.
    pub document_class: String,
    /// For a project: the names of its chapters in their order.
    pub chapters: Vec<String>,
    /// For LaTeX.
    pub bibliography: Citing,
    /// The language the author writes in: `de`, or anything else for English.
    pub language: String,
}

impl Begin {
    fn tidied(&self) -> Begin {
        let class = match (self.kind, self.document_class.as_str()) {
            (Kind::LatexProject, class @ ("report" | "book")) => class,
            _ => "article",
        };
        Begin {
            kind: self.kind,
            title: self.title.trim().to_string(),
            author: self.author.iter().map(|name| name.trim().to_string()).filter(|name| !name.is_empty()).collect(),
            document_class: class.to_string(),
            chapters: self.chapters.iter().map(|name| name.trim().to_string()).filter(|name| !name.is_empty()).collect(),
            bibliography: if self.kind.is_latex() { self.bibliography } else { Citing::None },
            language: if self.language == "de" { "de" } else { "en" }.to_string(),
        }
    }

    fn is_german(&self) -> bool {
        self.language == "de"
    }

    fn title_page(&self) -> TitlePage {
        TitlePage { title: self.title.clone(), author: self.author.clone(), ..Default::default() }
    }

    /// The heading a document begins with when the author named none.
    fn first_heading(&self) -> &'static str {
        if self.is_german() {
            "Einleitung"
        } else {
            "Introduction"
        }
    }
}

/// The file of sources a new LaTeX document gets.
pub const BIBLIOGRAPHY: &str = "references.bib";

/// The main file of a new LaTeX project.
pub const MAIN: &str = "main.tex";

/// The folder a new project's chapters lie in.
pub const CHAPTERS: &str = "chapters";

/// A text as LaTeX sets it: the signs LaTeX reads as its own are written so that they are printed.
pub fn in_latex(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for sign in text.chars() {
        match sign {
            '&' | '%' | '$' | '#' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(sign);
            }
            '\\' => out.push_str("\\textbackslash{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            other => out.push(other),
        }
    }
    out
}

/// A name as part of a file's name: small letters, figures and hyphens of the plain alphabet,
/// since LaTeX and other programs stumble over the rest. German umlauts are written out.
pub fn in_file_name(name: &str) -> String {
    let mut out = String::new();
    for sign in name.trim().to_lowercase().chars() {
        match sign {
            'a'..='z' | '0'..='9' => out.push(sign),
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            _ if !out.is_empty() && !out.ends_with('-') => out.push('-'),
            _ => {}
        }
    }
    out.trim_end_matches('-').to_string()
}

/// The chapters' files in their order, without their ending: `01-introduction`.
fn chapter_names(chapters: &[String]) -> Vec<String> {
    chapters
        .iter()
        .enumerate()
        .map(|(at, name)| {
            let plain = in_file_name(name);
            format!("{:02}-{}", at + 1, if plain.is_empty() { "chapter" } else { &plain })
        })
        .collect()
}

/// The head of a LaTeX document up to `\begin{document}` and its title.
fn latex_head(begin: &Begin) -> String {
    let mut lines = vec![format!("\\documentclass{{{}}}", begin.document_class), String::new()];
    lines.push(format!("\\usepackage[{}]{{babel}}", if begin.is_german() { "ngerman" } else { "english" }));
    match begin.bibliography {
        Citing::None => {}
        Citing::Bibtex => lines.push("\\usepackage{natbib}".to_string()),
        Citing::Biblatex => {
            lines.push("\\usepackage[backend=biber]{biblatex}".to_string());
            lines.push(format!("\\addbibresource{{{BIBLIOGRAPHY}}}"));
        }
    }
    lines.push(String::new());
    let has_title = !begin.title.is_empty() || !begin.author.is_empty();
    if has_title {
        lines.push(format!("\\title{{{}}}", in_latex(&begin.title)));
        lines.push(format!("\\author{{{}}}", begin.author.iter().map(|name| in_latex(name)).collect::<Vec<_>>().join(" \\and ")));
        lines.push("\\date{\\today}".to_string());
        lines.push(String::new());
    }
    lines.push("\\begin{document}".to_string());
    lines.push(String::new());
    if has_title {
        lines.push("\\maketitle".to_string());
        lines.push(String::new());
    }
    lines.join("\n") + "\n"
}

/// The end of a LaTeX document: its list of sources, where it cites.
fn latex_foot(begin: &Begin) -> String {
    let sources = match begin.bibliography {
        Citing::None => "",
        Citing::Bibtex => "\\bibliographystyle{plainnat}\n\\bibliography{references}\n\n",
        Citing::Biblatex => "\\printbibliography\n\n",
    };
    format!("{sources}\\end{{document}}\n")
}

/// How a chapter is headed in this class: an article has sections, a report and a book chapters.
fn heading(begin: &Begin, name: &str) -> String {
    format!("\\{}{{{}}}", if begin.document_class == "article" { "section" } else { "chapter" }, in_latex(name))
}

/// What a new single LaTeX document holds.
fn latex_document(begin: &Begin) -> String {
    format!("{}{}\n\n\n\n{}", latex_head(begin), heading(begin, begin.first_heading()), latex_foot(begin))
}

/// What a new single markdown document holds: its title and authors as front matter, or nothing.
fn markdown_document(begin: &Begin) -> String {
    let front = begin.title_page().front_matter();
    if front.is_empty() {
        front
    } else {
        front + "\n"
    }
}

/// What a new file of sources holds: a line that says what goes here, which BibTeX and Biber pass over.
fn bibliography(begin: &Begin) -> &'static str {
    if begin.is_german() {
        "% Die Quellen dieses Dokuments als BibTeX-Einträge.\n"
    } else {
        "% The sources of this document, as BibTeX entries.\n"
    }
}

fn written(host: &dyn Host, path: &str, text: &str) -> Result<(), Said> {
    host.write(path, text).map_err(|e| said!("files.not-created", "{file} could not be created: {why}", file = path.to_string(), why = e))
}

/// Whether a folder holds anything an author would miss; what the system keeps there for itself (`.DS_Store`) does not count.
fn holds_something(host: &dyn Host, folder: &str) -> bool {
    if !host.exists(folder) {
        return false;
    }
    let seen = |names: std::io::Result<Vec<String>>| names.map_or(true, |names| names.iter().any(|name| !name.starts_with('.')));
    seen(host.list(folder)) || seen(host.folders(folder))
}

/// The last part of a path: the name a project's folder was given.
fn name_of(folder: &str) -> &str {
    folder.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default()
}

/// Makes what the author asked for at `path` (a file for a single document, a folder for a
/// project) and returns the document to open: the new file, a LaTeX project's main file, a
/// markdown project's first chapter.
pub fn begin(host: &dyn Host, path: &str, asked: &Begin) -> Result<String, Said> {
    let begin = asked.tidied();
    match begin.kind {
        Kind::Markdown | Kind::Latex => single(host, path, &begin),
        Kind::LatexProject => latex_project(host, path, &begin),
        Kind::MarkdownProject => markdown_project(host, path, &begin),
    }
}

fn single(host: &dyn Host, path: &str, begin: &Begin) -> Result<String, Said> {
    let lower = path.to_lowercase();
    let is_named = if begin.kind.is_latex() { lower.ends_with(".tex") } else { lower.ends_with(".md") || lower.ends_with(".markdown") };
    let path = if is_named { path.to_string() } else { format!("{path}{}", if begin.kind.is_latex() { ".tex" } else { ".md" }) };
    if host.exists(&path) {
        return Err(said!("begin.file-exists", "{file} is there already. Choose another name, or open that file with \"Open\".", file = path.to_string()));
    }
    written(host, &path, &if begin.kind.is_latex() { latex_document(begin) } else { markdown_document(begin) })?;
    if begin.bibliography != Citing::None {
        // a file of sources that lies there already is the author's and stays as it is
        let sources = native(&joined(&queskat_core::sidecar::Sidecar::for_document(&path).folder, BIBLIOGRAPHY));
        if !host.exists(&sources) {
            written(host, &sources, bibliography(begin))?;
        }
    }
    Ok(path)
}

/// The folder of a new project, once it is sure that nothing is written over.
fn free_folder(host: &dyn Host, path: &str) -> Result<String, Said> {
    let folder = path.trim_end_matches(['/', '\\']).to_string();
    if name_of(&folder).trim().is_empty() {
        return Err(said!("begin.project-needs-name", "The project needs a name: it becomes the name of its folder."));
    }
    if holds_something(host, &folder) {
        return Err(said!(
            "begin.folder-in-use",
            "{folder} is there already and holds files. Choose another name: a new project gets a folder of its own.",
            folder = folder.to_string()
        ));
    }
    Ok(folder)
}

fn latex_project(host: &dyn Host, path: &str, begin: &Begin) -> Result<String, Said> {
    let folder = free_folder(host, path)?;
    let names = chapter_names(&begin.chapters);
    let mut main = latex_head(begin);
    if names.is_empty() {
        main += &format!("{}\n\n\n\n", heading(begin, begin.first_heading()));
    } else {
        if begin.document_class != "article" {
            main += "\\tableofcontents\n\n";
        }
        for name in &names {
            main += &format!("\\input{{{CHAPTERS}/{name}}}\n");
        }
        main += "\n";
    }
    main += &latex_foot(begin);
    for (name, title) in names.iter().zip(&begin.chapters) {
        // the first line tells every LaTeX editor, this one too, which file the chapter belongs to
        written(host, &native(&joined(&folder, &format!("{CHAPTERS}/{name}.tex"))), &format!("% !TEX root = ../{MAIN}\n{}\n\n", heading(begin, title)))?;
    }
    if begin.bibliography != Citing::None {
        written(host, &native(&joined(&folder, BIBLIOGRAPHY)), bibliography(begin))?;
    }
    let main_file = native(&joined(&folder, MAIN));
    written(host, &main_file, &main)?;
    Ok(main_file)
}

fn markdown_project(host: &dyn Host, path: &str, begin: &Begin) -> Result<String, Said> {
    let folder = free_folder(host, path)?;
    let name = name_of(&folder).to_string();
    let files: Vec<(String, String)> = if begin.chapters.is_empty() {
        // a project of one file for now: named after the project, empty, and added to in the Project tab
        vec![(format!("{}.md", if in_file_name(&name).is_empty() { "text".to_string() } else { in_file_name(&name) }), String::new())]
    } else {
        chapter_names(&begin.chapters).iter().zip(&begin.chapters).map(|(file, title)| (format!("{CHAPTERS}/{file}.md"), format!("# {title}\n\n"))).collect()
    };
    for (file, text) in &files {
        written(host, &native(&joined(&folder, file)), text)?;
    }
    let project = ProjectFile { id: host.new_id(), files: files.iter().map(|(file, _)| file.clone()).collect(), title_page: begin.title_page(), ..Default::default() };
    let project_file = native(&joined(&folder, &format!("{name}{ENDING}")));
    project.save(host, &project_file).map_err(|e| said!("files.not-written", "{file} could not be written: {why}", file = project_file.to_string(), why = e))?;
    Ok(native(&joined(&folder, &files[0].0)))
}
