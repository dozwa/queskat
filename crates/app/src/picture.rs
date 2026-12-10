//! A picture of the author's, written into the document as markdown: where it lies as seen from
//! the document, and a copy of it beside the document when the author wants one. The picture
//! itself is only read, never moved or changed.

use queskat_core::said;
use queskat_core::said::Said;
use queskat_core::words::Format;
use serde::Serialize;
use std::path::Path;

/// What the export can put into a PDF or a Word file.
pub const KINDS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "svg", "webp", "pdf"];
/// What LaTeX sets with `\includegraphics`, whichever engine builds the PDF.
pub const LATEX_KINDS: [&str; 4] = ["png", "jpg", "jpeg", "pdf"];
/// Why another kind is refused in a LaTeX document.
/// The folder beside the document that copies go into, unless the project names another.
pub const FOLDER: &str = "images";

/// A name the author gives the pictures' folder: one folder beside the document, by a plain name.
pub fn folder_name(wanted: &str) -> Result<String, Said> {
    let name = wanted.trim();
    let is_plain = !name.is_empty()
        && name.chars().count() <= 60
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !name.chars().any(char::is_control);
    if is_plain {
        Ok(name.to_string())
    } else {
        Err(said!(
            "pictures.folder-name",
            "“{name}” cannot be the pictures' folder: it needs a plain name, such as images or figures, without slashes and not starting with a dot.",
            name = wanted.to_string()
        ))
    }
}

/// A picture as the document would name it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Picture {
    /// The path to write between the brackets of `![description](…)`.
    pub path: String,
    /// The file's name, to show.
    pub name: String,
    /// It lies in the document's folder or below it, so it moves along with that folder.
    pub is_inside: bool,
}

fn parts(path: &str) -> Vec<&str> {
    path.split(['/', '\\']).filter(|part| !part.is_empty() && *part != ".").collect()
}

/// A path that starts with a drive letter, as Windows has them: there, names are the same whatever their case.
fn has_drive(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// The way from a folder to a file, with `/` between its parts on every system (markdown and pandoc
/// read that everywhere). None when there is no way: another drive.
pub fn relative(folder: &str, file: &str) -> Option<String> {
    let (from, to) = (parts(folder), parts(file));
    let is_windows = has_drive(folder) || has_drive(file);
    let same = |a: &str, b: &str| if is_windows { a.eq_ignore_ascii_case(b) } else { a == b };
    if is_windows && (has_drive(folder) != has_drive(file) || !same(from.first()?, to.first()?)) {
        return None;
    }
    let shared = from.iter().zip(&to).take_while(|(a, b)| same(a, b)).count().min(to.len().saturating_sub(1));
    let mut way: Vec<&str> = vec![".."; from.len() - shared];
    way.extend(&to[shared..]);
    Some(way.join("/"))
}

/// A path as markdown takes it: in angle brackets when it holds a space or a bracket, which would end it otherwise.
pub fn written(path: &str) -> String {
    if path.contains([' ', '(', ')', '<', '>']) {
        format!("<{}>", path.replace('<', "%3C").replace('>', "%3E"))
    } else {
        path.to_string()
    }
}

/// How the document in `folder` names the picture at `file`.
pub fn seen_from(folder: &str, file: &str) -> Picture {
    let name = parts(file).last().copied().unwrap_or(file).to_string();
    match relative(folder, file) {
        Some(way) => Picture { is_inside: !way.starts_with("../"), path: written(&way), name },
        // no way from here to there: the full path, which holds on this computer only
        None => Picture { path: written(&file.replace('\\', "/")), name, is_inside: false },
    }
}

impl Picture {
    /// The same picture as LaTeX names it: the way as it is, in no brackets. LaTeX reads some
    /// characters of a name as its own, and such a file is refused in words.
    pub fn for_latex(mut self) -> Result<Picture, Said> {
        if let Some(inner) = self.path.strip_prefix('<').and_then(|path| path.strip_suffix('>')) {
            self.path = inner.replace("%3C", "<").replace("%3E", ">");
        }
        match self.path.chars().find(|c| ['%', '#', '{', '}', '\\', '~', '$', '&', '^'].contains(c)) {
            Some(c) => Err(said!(
                "pictures.latex-character",
                "{file} has a “{character}” in its name or its folder's, which LaTeX reads as a command. Give it a plain name, then place it.",
                file = self.path.to_string(),
                character = c.to_string()
            )),
            None => Ok(self),
        }
    }
}

/// Whether the file is a picture LaTeX can set, going by its name.
pub fn check_for_latex(file: &str) -> Result<(), Said> {
    let kind = Path::new(file).extension().and_then(|kind| kind.to_str()).unwrap_or("").to_ascii_lowercase();
    if !LATEX_KINDS.contains(&kind.as_str()) {
        return Err(said!(
            "pictures.not-for-latex",
            "{file} cannot be placed in a LaTeX document: LaTeX sets PNG, JPEG and PDF. Save the picture as one of those first (a drawing as PDF), then place it.",
            file = file
        ));
    }
    check(file)
}

/// Whether a picture that came without a file, of the kind `kind`, is one LaTeX can set.
pub fn check_kind_for_latex(kind: &str) -> Result<(), Said> {
    let kind = kind.trim_start_matches('.').to_ascii_lowercase();
    if LATEX_KINDS.contains(&kind.as_str()) {
        Ok(())
    } else {
        Err(said!("pictures.kind-not-for-latex", "A picture of the kind “{kind}” cannot be placed in a LaTeX document: LaTeX sets PNG, JPEG and PDF. Save the picture as one of those first (a drawing as PDF), then place it.", kind = kind))
    }
}

/// Whether the file is a picture the export can use, going by its name.
pub fn check(file: &str) -> Result<(), Said> {
    let kind = Path::new(file).extension().and_then(|kind| kind.to_str()).unwrap_or("").to_ascii_lowercase();
    if !KINDS.contains(&kind.as_str()) {
        return Err(said!("pictures.not-for-export", "{file} is not a picture the export can use. It takes PNG, JPEG, GIF, SVG, WebP and PDF.", file = file.to_string()));
    }
    if !Path::new(file).is_file() {
        return Err(said!("files.not-there", "{file} is not there.", file = file.to_string()));
    }
    Ok(())
}

/// The most a picture shown in the view may weigh; a larger one is named, not drawn.
const MOST_SHOWN: u64 = 20 * 1024 * 1024;

/// A picture the text names, as the view draws it: a `data:` address, since the window reads no
/// files of its own. `way` is as the text writes it, from the document's folder (`folder`), in
/// angle brackets or not; an address on the web is not fetched. None for what cannot be drawn: a
/// PDF, a file that is not there or not a picture, or one too large.
pub fn shown(folder: &str, way: &str) -> Option<String> {
    use base64::Engine;
    let way = way.trim().trim_start_matches('<').trim_end_matches('>');
    if way.is_empty() || way.contains("://") {
        return None;
    }
    let file = Path::new(folder).join(way);
    let kind = file.extension().and_then(|kind| kind.to_str()).unwrap_or("").to_ascii_lowercase();
    let media = match kind.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => return None,
    };
    std::fs::metadata(&file).ok().filter(|meta| meta.is_file() && meta.len() <= MOST_SHOWN)?;
    let bytes = std::fs::read(&file).ok()?;
    Some(format!("data:{media};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Copies the picture into the folder `into` beside the document (`images`, unless the project names another)
/// and returns it as the document names it then. A file of that name with other content is kept: the copy
/// gets a number. The same picture is not copied twice.
pub fn copy_beside(folder: &str, into: &str, file: &str) -> Result<Picture, Said> {
    check(file)?;
    let content = std::fs::read(file).map_err(|e| said!("files.not-read", "{file} could not be read: {why}", file = file.to_string(), why = e))?;
    let source = Path::new(file);
    let (stem, kind) = (source.file_stem().and_then(|s| s.to_str()).unwrap_or("picture"), source.extension().and_then(|s| s.to_str()).unwrap_or("png"));
    put_beside(folder, into, stem, kind, &content)
}

/// Saves a picture that came without a file, from the clipboard or dropped into a browser, into the
/// folder `into` beside the document, under a name made of the day: `picture-2026-11-27.png`, then `-2`, `-3`.
pub fn save_beside(folder: &str, into: &str, kind: &str, content: &[u8], day: &str) -> Result<Picture, Said> {
    let kind = kind.trim_start_matches('.').to_ascii_lowercase();
    if !KINDS.contains(&kind.as_str()) {
        return Err(said!(
            "pictures.kind-not-for-export",
            "A picture of the kind “{kind}” cannot be used by the export. It takes PNG, JPEG, GIF, SVG, WebP and PDF.",
            kind = kind.to_string()
        ));
    }
    if content.is_empty() {
        return Err(said!("pictures.empty", "The picture is empty."));
    }
    put_beside(folder, into, &format!("picture-{day}"), &kind, content)
}

fn put_beside(folder: &str, into: &str, stem: &str, kind: &str, content: &[u8]) -> Result<Picture, Said> {
    let into = folder_name(into)?;
    let target_folder = Path::new(folder).join(&into);
    std::fs::create_dir_all(&target_folder)
        .map_err(|e| said!("pictures.folder-not-made", "The folder {folder} could not be made beside the document: {why}", folder = into.to_string(), why = e))?;
    for n in 1..1000 {
        let name = if n == 1 { format!("{stem}.{kind}") } else { format!("{stem}-{n}.{kind}") };
        let target = target_folder.join(&name);
        match std::fs::read(&target) {
            Ok(there) if there != content => continue,
            Ok(_) => {}
            Err(_) => std::fs::write(&target, content)
                .map_err(|e| said!("pictures.not-copied-to", "The picture could not be copied to {target}: {why}", target = target.display().to_string(), why = e))?,
        }
        return Ok(Picture { path: written(&format!("{into}/{name}")), name, is_inside: true });
    }
    Err(said!("pictures.too-many-named", "There are too many pictures named {name} in {folder}.", name = stem.to_string(), folder = into.to_string()))
}

// ------------------------------------------------------------ when the document moves

/// A picture the text names, `![description](way)` or `\includegraphics{way}`: where the way is written, and the way itself.
#[derive(Debug, Clone, PartialEq)]
struct Named {
    /// The bytes of the text that hold the way, with its angle brackets if it has them.
    at: std::ops::Range<usize>,
    way: String,
    /// What the file's name ends in beyond the way: LaTeX lets the ending be left out (`{fig/plot}`). Empty in markdown.
    ending: &'static str,
}

impl Named {
    /// The file's way from the document's folder.
    fn file_way(&self) -> String {
        format!("{}{}", self.way, self.ending)
    }
}

/// The pictures a text names by a way from its own folder, in the order they are written. In
/// LaTeX a picture named without its ending is found by the endings LaTeX tries, in `folder`.
fn named_in(text: &str, format: Format, folder: &str) -> Vec<Named> {
    if format != Format::Latex {
        return named(text);
    }
    static INCLUDED: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\\includegraphics\*?\s*(?:\[[^\]]*\]\s*)*\{([^}]*)\}").unwrap());
    let mut found = Vec::new();
    for included in INCLUDED.captures_iter(text) {
        let (whole, inner) = (included.get(0).unwrap(), included.get(1).unwrap());
        // one that is commented out is not the document's
        let line = &text[text[..whole.start()].rfind('\n').map_or(0, |at| at + 1)..whole.start()];
        if queskat_core::latex::without_comments(line) != line {
            continue;
        }
        let way = inner.as_str().trim();
        let at = inner.start() + (inner.as_str().len() - inner.as_str().trim_start().len());
        if !is_from_the_document(way) {
            continue;
        }
        let ending = if Path::new(&joined(folder, way)).is_file() {
            ""
        } else {
            [".pdf", ".png", ".jpg", ".jpeg"].into_iter().find(|ending| Path::new(&joined(folder, &format!("{way}{ending}"))).is_file()).unwrap_or("")
        };
        found.push(Named { at: at..at + way.len(), way: way.to_string(), ending });
    }
    found
}

/// Whether a way leads from the document's folder: not a full path, and not an address (`https:`, `data:`).
fn is_from_the_document(way: &str) -> bool {
    let has_scheme = way.split_once(':').is_some_and(|(scheme, _)| !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')));
    !(way.is_empty() || way.starts_with(['/', '\\', '#']) || has_scheme)
}

/// The pictures a markdown text names by a way from its own folder, in the order they are written.
fn named(text: &str) -> Vec<Named> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("![").map(|at| at + from) {
        from = start + 2;
        let Some(open) = text[from..].find("](").map(|at| at + from + 2) else { break };
        // the description is on one line and holds no bracket of its own
        if text[from..open - 2].contains(['\n', '[', ']']) {
            continue;
        }
        let rest = &text[open..];
        let length = if rest.starts_with('<') { rest.find('>').map(|end| end + 1) } else { rest.find([')', ' ', '\n']) };
        let Some(length) = length.filter(|length| *length > 0) else { continue };
        let written = &rest[..length];
        let way = written.strip_prefix('<').and_then(|w| w.strip_suffix('>')).map(|w| w.replace("%3C", "<").replace("%3E", ">")).unwrap_or_else(|| written.to_string());
        if is_from_the_document(&way) {
            found.push(Named { at: open..open + length, way, ending: "" });
        }
        from = open + length;
    }
    found
}

/// A way from a folder, as a path of its own: `..` goes up, `/` is between the parts.
pub(crate) fn joined(folder: &str, way: &str) -> String {
    let mut all: Vec<&str> = parts(folder);
    for part in parts(way) {
        if part == ".." {
            all.pop();
        } else {
            all.push(part);
        }
    }
    let lead = if folder.starts_with('/') {
        "/"
    } else if folder.starts_with("\\\\") {
        "//"
    } else {
        ""
    };
    format!("{lead}{}", all.join("/"))
}

/// What a document's move does with the pictures it names by a way from its folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Along {
    /// Pictures in the document's folder or below it are copied to the same place beside the new
    /// file; the others are named from the new place.
    Copy,
    /// Every picture stays where it is and is named from the new place.
    Leave,
}

/// The pictures a move would leave behind: those the text names from its folder, and that are there.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ToMove {
    /// In the document's folder or below it, by the way the text names them.
    pub inside: Vec<String>,
    /// Elsewhere (the way starts with `..`).
    pub outside: Vec<String>,
}

/// Whether two paths name the same file, however they are written.
pub(crate) fn same_file(a: &str, b: &str) -> bool {
    let at = a.trim_end_matches(['/', '\\']).rfind(['/', '\\']);
    at.is_some_and(|at| relative(&a[..at], b).as_deref() == Some(&a[at + 1..]))
}

fn same_folder(a: &str, b: &str) -> bool {
    relative(a, &format!("{}/x", b.trim_end_matches(['/', '\\']))).as_deref() == Some("x")
}

/// The pictures of `text` that would no longer be found when the document goes from `from` to the folder `to`.
pub fn to_move(text: &str, format: Format, from: &str, to: &str) -> ToMove {
    let mut found = ToMove::default();
    if same_folder(from, to) {
        return found;
    }
    for picture in named_in(text, format, from) {
        if !Path::new(&joined(from, &picture.file_way())).is_file() {
            continue;
        }
        let list = if picture.way.starts_with("../") { &mut found.outside } else { &mut found.inside };
        if !list.contains(&picture.way) {
            list.push(picture.way);
        }
    }
    found
}

/// The text for the document's new folder, and the copies to make for it (from, to). Nothing is
/// written here. A way that leads to no file is left as it is: it was broken before.
pub fn carried(text: &str, format: Format, from: &str, to: &str, along: Along) -> (String, Vec<(String, String)>) {
    if same_folder(from, to) {
        return (text.to_string(), Vec::new());
    }
    let (mut moved, mut copies, mut done) = (String::with_capacity(text.len()), Vec::new(), 0);
    for picture in named_in(text, format, from) {
        let file = joined(from, &picture.file_way());
        if !Path::new(&file).is_file() {
            continue;
        }
        let copy = joined(to, &picture.file_way());
        // a copy goes where the way leads from the new folder; a different file that is there already is not replaced
        let is_copied = along == Along::Copy && !picture.way.starts_with("../") && std::fs::read(&copy).map_or(true, |there| std::fs::read(&file).is_ok_and(|here| here == there));
        if is_copied {
            if !copies.iter().any(|(_, to)| *to == copy) {
                copies.push((file, copy));
            }
            continue;
        }
        moved.push_str(&text[done..picture.at.start]);
        let seen = seen_from(to, &file);
        match format {
            // as LaTeX names it: in no brackets, and without the ending where the author left it out; a name LaTeX cannot read stays as it was
            Format::Latex => match seen.for_latex() {
                Ok(seen) => moved.push_str(seen.path.strip_suffix(picture.ending).unwrap_or(&seen.path)),
                Err(_) => moved.push_str(&text[picture.at.clone()]),
            },
            Format::Markdown => moved.push_str(&seen.path),
        }
        done = picture.at.end;
    }
    moved.push_str(&text[done..]);
    (moved, copies)
}

/// Makes the copies `carried` named. The pictures themselves stay where they are.
pub fn copy_all(copies: &[(String, String)]) -> Result<(), Said> {
    for (from, to) in copies {
        if Path::new(to).is_file() {
            continue;
        }
        if let Some(folder) = Path::new(to).parent() {
            std::fs::create_dir_all(folder)
                .map_err(|e| said!("pictures.target-folder-not-made", "The folder for {file} could not be made: {why}", file = to.to_string(), why = e))?;
        }
        std::fs::copy(from, to)
            .map_err(|e| said!("pictures.not-copied", "The picture {from} could not be copied to {to}: {why}", from = from.to_string(), to = to.to_string(), why = e))?;
    }
    Ok(())
}

#[cfg(test)]
mod shown_tests {
    use super::shown;

    #[test]
    fn a_picture_the_text_names_is_drawn_from_its_file_and_what_cannot_be_drawn_is_not() {
        let folder = std::env::temp_dir().join(format!("queskat-shown-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("images")).unwrap();
        std::fs::write(folder.join("images/a cat.png"), [137, 80, 78, 71]).unwrap();
        std::fs::write(folder.join("images/plan.pdf"), b"%PDF").unwrap();
        let folder_text = folder.to_string_lossy().into_owned();
        assert_eq!(shown(&folder_text, "<images/a cat.png>").as_deref(), Some("data:image/png;base64,iVBORw=="));
        assert_eq!(shown(&folder_text, "images/plan.pdf"), None, "a PDF is named, not drawn");
        assert_eq!(shown(&folder_text, "images/gone.png"), None);
        assert_eq!(shown(&folder_text, "https://example.org/cat.png"), None, "nothing is fetched");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
