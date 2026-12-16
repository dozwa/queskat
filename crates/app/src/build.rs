//! The PDF of a LaTeX document, built by the LaTeX the author has on this computer, from the
//! document's own class and packages, in the main file's folder: what `latexmk main.tex` in a
//! terminal would give, and the files it leaves are those LaTeX leaves there anyway.
//!
//! The editor brings no LaTeX and changes none: nothing is installed, no package is fetched by
//! the editor, no setting of TeX is written, and no variable of TeX's is set for the run. What is
//! run is `latexmk` where it is there (it knows how often LaTeX has to run, and runs BibTeX or
//! Biber), else the engine itself with BibTeX or Biber between its runs, or Tectonic.

use crate::export::{find_program, program_dirs};
use queskat_core::latexcheck::Hint;
use queskat_core::said;
use queskat_core::said::Said;
use regex::Regex;
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

/// The programs that set a LaTeX document, in the order they are fallen back to.
const ENGINES: [&str; 4] = ["pdflatex", "xelatex", "lualatex", "tectonic"];

pub const NO_LATEX: &str =
    "No LaTeX was found on this computer. The PDF of a LaTeX document is built by LaTeX itself: install TeX Live, MacTeX, MiKTeX or Tectonic, or build the document in Overleaf.";
pub const STOPPED: &str = "The build was stopped.";

/// The longest a build may take before it is stopped: a document that waits for something never ends by itself.
const LONGEST: Duration = Duration::from_secs(15 * 60);

/// What is there to build with.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct BuildTools {
    /// The engines found on this computer.
    pub engines: Vec<String>,
    pub has_latexmk: bool,
}

pub fn tools() -> BuildTools {
    BuildTools {
        engines: ENGINES.iter().filter(|engine| find_program(engine).is_some()).map(|engine| engine.to_string()).collect(),
        has_latexmk: find_program("latexmk").is_some(),
    }
}

/// What a look for LaTeX on this computer found: asked when a LaTeX document is opened, so that
/// an author learns at the beginning and not at the first build that there is none.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LatexHere {
    /// The engines found, as `BuildTools` has them.
    pub engines: Vec<String>,
    /// The folder the first of them is in; empty when there is none.
    pub folder: String,
    /// The first of them was started and answered: it is not only there, it runs.
    pub works: bool,
    /// What happened when it was started, where it did not answer.
    pub why: String,
    /// ChkTeX is beside it: the hints in the text can have its remarks too.
    pub has_chktex: bool,
}

/// The engines in the folders `dirs`, in the order of `ENGINES`, each with its file.
fn engines_among(dirs: &[PathBuf]) -> Vec<(String, PathBuf)> {
    ENGINES
        .iter()
        .filter_map(|engine| {
            let names = [engine.to_string(), format!("{engine}.exe")];
            dirs.iter().flat_map(|dir| names.iter().map(move |name| dir.join(name))).find(|path| path.is_file()).map(|path| (engine.to_string(), path))
        })
        .collect()
}

/// Starts an engine once to ask for its version: a LaTeX that is there and does not run (a link to
/// a removed installation, a broken update) is found here. It is given twenty seconds.
fn answers(engine: &Path) -> Result<(), String> {
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let watch = stop.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(20));
        watch.store(true, Ordering::SeqCst);
    });
    let folder = std::env::temp_dir().to_string_lossy().into_owned();
    match run(engine, &["--version"], &folder, &stop) {
        Ok(ran) if ran.is_ok => Ok(()),
        Ok(ran) => Err(ran.said.lines().map(str::trim).filter(|line| !line.is_empty()).take(3).collect::<Vec<_>>().join(" ")),
        Err(said) if said.name == "build.stopped" => Err("it did not answer within twenty seconds".into()),
        Err(said) => Err(said.english),
    }
}

fn here(found: Vec<(String, PathBuf)>, has_chktex: bool) -> LatexHere {
    let Some((_, first)) = found.first() else { return LatexHere::default() };
    let answered = answers(first);
    LatexHere {
        engines: found.iter().map(|(name, _)| name.clone()).collect(),
        folder: first.parent().map(|folder| folder.to_string_lossy().into_owned()).unwrap_or_default(),
        works: answered.is_ok(),
        why: answered.err().unwrap_or_default(),
        has_chktex,
    }
}

/// Looks for LaTeX where the editor looks for programs, and starts what it finds.
pub fn latex_here() -> LatexHere {
    here(engines_among(&program_dirs()), find_program("chktex").is_some())
}

/// Looks for LaTeX in a folder the author names: the folder of the programs or of the whole
/// installation. Nothing is kept by this; the window keeps the folder when it holds one.
pub fn latex_in(folder: &str) -> Result<LatexHere, Said> {
    let dirs = crate::export::latex_dirs_in(Path::new(folder.trim()));
    let found = engines_among(&dirs);
    if folder.trim().is_empty() || found.is_empty() {
        return Err(said!(
            "latex.none-in-folder",
            "No LaTeX was found in {folder}. Choose the folder that holds pdflatex, xelatex, lualatex or tectonic, or the folder of the installation (for instance the texlive folder of a year).",
            folder = folder.to_string()
        ));
    }
    let has_chktex = dirs.iter().any(|dir| dir.join("chktex").is_file() || dir.join("chktex.exe").is_file());
    Ok(here(found, has_chktex))
}

/// ChkTeX's warnings the editor's own hints say already (what does not match): not said twice.
const CHKTEX_SAID_ALREADY: [&str; 4] = ["9", "10", "15", "17"];

/// What ChkTeX, the checker that comes with a LaTeX, remarks on `text`: each warning as a hint
/// with its number and its sentence, which is English. None where ChkTeX is not installed or did
/// not answer; the text is handed to it, no file is read or written, and it follows no `\input`.
/// It reads its own settings (`chktexrc`), so an author who has switched warnings off there
/// does not get them here.
pub fn chktex(text: &str, folder: &str) -> Option<Vec<Hint>> {
    use std::io::Write;
    let program = find_program("chktex")?;
    let mut command = Command::new(program);
    // line, column, length, number, sentence: one warning a line
    command.args(["-q", "-v0", "-I0", "-f", "%l\t%c\t%d\t%n\t%m\n"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    if Path::new(folder).is_dir() {
        command.current_dir(folder);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let mut child = command.spawn().ok()?;
    let mut stdin = child.stdin.take()?;
    let handed = text.to_string();
    // written beside the reading: a long text fills the pipe before ChkTeX has read it all
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(handed.as_bytes());
    });
    let mut out = String::new();
    let read = child.stdout.take()?.read_to_string(&mut out);
    let _ = writer.join();
    let _ = child.wait();
    read.ok()?;
    let lines: Vec<&str> = text.split('\n').collect();
    let starts: Vec<usize> = lines.iter().scan(0, |at, line| Some(std::mem::replace(at, *at + line.len() + 1))).collect();
    let mut found = Vec::new();
    for warning in out.lines() {
        let fields: Vec<&str> = warning.splitn(5, '\t').collect();
        let [line, column, length, number, sentence] = fields[..] else { continue };
        let (Ok(line), Ok(column), Ok(length)) = (line.parse::<usize>(), column.parse::<usize>(), length.parse::<usize>()) else { continue };
        let Some(its) = lines.get(line.wrapping_sub(1)) else { continue };
        if CHKTEX_SAID_ALREADY.contains(&number) {
            continue;
        }
        // ChkTeX counts a column in bytes; a place that is none in this line marks the line
        let from = column.saturating_sub(1);
        let (from, to) =
            if its.is_char_boundary(from) && its.is_char_boundary(from + length) && from + length <= its.len() && length > 0 { (from, from + length) } else { (0, its.len()) };
        found.push(queskat_core::latexcheck::hint(text, starts[line - 1] + from, starts[line - 1] + to, "chktex", number.to_string(), sentence.trim().to_string()));
        if found.len() >= queskat_core::latexcheck::MOST {
            break;
        }
    }
    Some(found)
}

static PROGRAM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?mi)^[ \t]*%+[ \t]*!\s*TEX\s+(?:TS-)?program\s*=[ \t]*([A-Za-z]+)").unwrap());
static UNICODE_PACKAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\(?:usepackage|RequirePackage)\s*(?:\[[^\]]*\]\s*)?\{[^}]*\b(?:fontspec|unicode-math|polyglossia|xeCJK|mathspec)\b").unwrap());
static LUA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\directlua\b|\\(?:usepackage|RequirePackage)\s*(?:\[[^\]]*\]\s*)?\{[^}]*\b(?:luacode|luatextra|luaotfload)\b").unwrap());

/// The engine the document asks for: the one its main file names (`% !TEX program = xelatex`),
/// XeLaTeX or LuaLaTeX when it loads a package only they have, else pdfLaTeX. Of those on this
/// computer; None when there is none. `text` is the document without comments, `main` its main file as it is.
pub fn engine_for(main: &str, text: &str, here: &[String]) -> Option<String> {
    let has = |name: &str| here.iter().any(|engine| engine == name);
    if let Some(named) = PROGRAM.captures(main).map(|named| named[1].to_lowercase()).filter(|named| has(named)) {
        return Some(named);
    }
    let wanted: &[&str] = if LUA.is_match(text) {
        &["lualatex", "tectonic", "xelatex"]
    } else if UNICODE_PACKAGE.is_match(text) {
        &["xelatex", "lualatex", "tectonic"]
    } else {
        &["pdflatex", "tectonic", "xelatex", "lualatex"]
    };
    wanted.iter().find(|name| has(name)).map(|name| name.to_string()).or_else(|| here.first().cloned())
}

/// What a build made.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Built {
    /// The PDF, beside the main file.
    pub path: String,
    /// The engine that set it.
    pub engine: String,
    pub with_latexmk: bool,
    pub pages: Option<usize>,
    /// Keys the text cites and LaTeX found in no bibliography: set as [?].
    pub undefined_citations: Vec<String>,
    /// Labels the text refers to and nothing defines: set as ??.
    pub undefined_references: Vec<String>,
    /// LaTeX's own record of the build, beside the PDF.
    pub log: String,
}

/// What a program said and whether it ended well.
struct Ran {
    is_ok: bool,
    said: String,
}

/// Runs a program in `folder` until it ends, the author stops it, or it takes too long.
fn run(program: &Path, args: &[&str], folder: &str, stop: &AtomicBool) -> Result<Ran, Said> {
    let name = program.file_stem().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let mut command = Command::new(program);
    // the programs LaTeX calls itself (bibtex, kpsewhich, makeindex) are found where it is
    let path = std::env::join_paths(program.parent().map(Path::to_path_buf).into_iter().chain(program_dirs())).map_err(|e| e.to_string())?;
    command.args(args).current_dir(folder).env("PATH", path).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    {
        // a group of its own, so that stopping latexmk stops the LaTeX it started
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let mut child = command.spawn().map_err(|e| said!("build.not-started", "{program} could not be started: {why}", program = name.to_string(), why = e))?;
    let read = |mut from: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = from.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let (out, err) = (read(Box::new(child.stdout.take().expect("piped"))), read(Box::new(child.stderr.take().expect("piped"))));
    let started = Instant::now();
    let kill = |child: &mut std::process::Child| {
        #[cfg(unix)]
        let _ = Command::new("kill").args(["-TERM", &format!("-{}", child.id())]).status();
        #[cfg(windows)]
        let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let _ = child.kill();
        let _ = child.wait();
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if stop.load(Ordering::SeqCst) => {
                kill(&mut child);
                return Err(said!("build.stopped", "The build was stopped."));
            }
            Ok(None) if started.elapsed() > LONGEST => {
                kill(&mut child);
                return Err(said!(
                    "build.too-long",
                    "{program} did not finish within {minutes} minutes and was stopped.",
                    program = name.to_string(),
                    minutes = (LONGEST.as_secs() / 60).to_string()
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(said!("build.not-finished", "{program} did not finish: {why}", program = name.to_string(), why = e)),
        }
    };
    let said = format!("{}{}", out.join().unwrap_or_default(), err.join().unwrap_or_default());
    Ok(Ran { is_ok: status.success(), said })
}

static NOT_FOUND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"LaTeX Error: File `([^']+)' not found").unwrap());
static AT_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\./)?([^:\n]+\.[A-Za-z]+):(\d+): (.*)$").unwrap());
static CITATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Citation `([^']+)'(?: on page \d+)? undefined|entry could be found for\s+`([^']+)'|I didn't find a database entry for .([^\x22\n]+).").unwrap());
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Reference `([^']+)' on page \d+ undefined").unwrap());
static PAGES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)Output written on .{0,300}?\((\d+) pages?").unwrap());

/// Why LaTeX stopped, in words an author can act on; None when its record names no error.
pub fn explain(log: &str) -> Option<Said> {
    if let Some(file) = NOT_FOUND.captures(log).map(|found| found[1].to_string()) {
        let (stem, kind) = file.rsplit_once('.').unwrap_or((&file, ""));
        return Some(match kind {
            "cls" => said!(
                "build.class-missing",
                "The document needs the class {name}, and the LaTeX on this computer does not have it ({file} was not found). Install it with your LaTeX's own package manager (TeX Live and MacTeX: tlmgr install {name}; MiKTeX: the MiKTeX Console), then build again. The editor installs nothing into your LaTeX.",
                name = stem,
                file = &file
            ),
            "sty" => said!(
                "build.package-missing",
                "The document needs the package {name}, and the LaTeX on this computer does not have it ({file} was not found). Install it with your LaTeX's own package manager (TeX Live and MacTeX: tlmgr install {name}; MiKTeX: the MiKTeX Console), then build again. The editor installs nothing into your LaTeX.",
                name = stem,
                file = &file
            ),
            _ => said!("build.file-not-found", "LaTeX did not find {file}, which the document names. It looks for files from the folder of the main file.", file = &file),
        });
    }
    let lines: Vec<&str> = log.lines().collect();
    let at = lines.iter().position(|line| AT_LINE.is_match(line) || line.starts_with("! "))?;
    let first = match AT_LINE.captures(lines[at]) {
        Some(found) => format!("{}, line {}: {}", &found[1], &found[2], &found[3]),
        None => lines[at][2..].to_string(),
    };
    // what LaTeX adds: its hint, and the line it stopped at (`l.12 …`)
    let mut told = vec![first];
    for line in lines[at + 1..].iter().take(8) {
        if line.trim().is_empty() && told.len() > 1 {
            break;
        }
        if !line.trim().is_empty() {
            told.push(line.trim_end().to_string());
        }
        if line.starts_with("l.") {
            break;
        }
    }
    // LaTeX's own words, as it said them
    Some(Said::plain(told.join("\n")))
}

fn unique(found: impl Iterator<Item = String>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for one in found {
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all
}

/// What LaTeX's record says of a build that ended well: the pages, and what it could not resolve.
fn remarks(log: &str) -> (Option<usize>, Vec<String>, Vec<String>) {
    // a record breaks its lines at 79 characters, also inside a key: those are put together again
    let whole = log.replace("\r\n", "\n");
    let mut joined = String::with_capacity(whole.len());
    for line in whole.split('\n') {
        joined.push_str(line);
        if line.chars().count() != 79 {
            joined.push('\n');
        }
    }
    let pages = PAGES.captures_iter(&joined).last().and_then(|found| found[1].parse().ok());
    let citations = unique(CITATION.captures_iter(&joined).filter_map(|found| found.get(1).or(found.get(2)).or(found.get(3)).map(|key| key.as_str().to_string())));
    let references = unique(REFERENCE.captures_iter(&joined).map(|found| found[1].to_string()));
    (pages, citations, references)
}

/// A file as text, whatever it is written in: LaTeX's record is not always UTF-8.
fn read_lossy(path: &Path) -> String {
    std::fs::read(path).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default()
}

/// What to say when a program failed: LaTeX's reason from its record, else the last lines the program said.
fn failure(name: &str, log: &str, said: &str) -> Said {
    match explain(log).or_else(|| explain(said)) {
        Some(why) => said!("build.latex-failed", "LaTeX could not build the PDF.\n{why}", why = why),
        None => {
            let lines: Vec<&str> = said.lines().map(str::trim_end).filter(|line| !line.trim().is_empty()).collect();
            said!("build.program-failed", "{program} could not build the PDF:\n{said}", program = name, said = lines[lines.len().saturating_sub(12)..].join("\n"))
        }
    }
}

/// Whether the folder has a file that tells latexmk how to build: then it is not told an engine unless the author chose one.
fn has_own_rules(folder: &str) -> bool {
    ["latexmkrc", ".latexmkrc"].iter().any(|name| {
        std::fs::read_to_string(Path::new(folder).join(name))
            .is_ok_and(|rules| rules.contains("pdf_mode") || rules.contains("pdflatex") || rules.contains("lualatex") || rules.contains("xelatex"))
    })
}

/// Builds the PDF of the document whose main file is `main`. `engine` is the one to set it with;
/// `is_chosen` when the author chose it and the document's own rules for latexmk are passed over.
/// A file's name as a program is given it. A name that begins with `-` would be read as one of the
/// program's options (`-shell-escape.tex`); with its folder before it, it is a file's name and nothing else.
fn as_file(name: &str) -> String {
    if name.starts_with('-') {
        format!("./{name}")
    } else {
        name.to_string()
    }
}

/// The files are read from disk: the open document has to be saved.
pub fn build(main: &str, engine: &str, is_chosen: bool, stop: &AtomicBool) -> Result<Built, Said> {
    build_with(main, engine, is_chosen, true, stop)
}

/// `build`, with latexmk passed over when `may_use_latexmk` is not set: the engine is then run by the editor.
pub fn build_with(main: &str, engine: &str, is_chosen: bool, may_use_latexmk: bool, stop: &AtomicBool) -> Result<Built, Said> {
    stop.store(false, Ordering::SeqCst);
    let path = Path::new(main);
    let (Some(folder), Some(name), Some(job)) =
        (path.parent().map(|folder| folder.to_string_lossy().into_owned()), path.file_name().and_then(|name| name.to_str()), path.file_stem().and_then(|job| job.to_str()))
    else {
        return Err(said!("build.not-latex", "{file} is not a file LaTeX can build.", file = main.to_string()));
    };
    // from here on the name is what the programs are given
    let named = as_file(name);
    let name = named.as_str();
    if !path.is_file() {
        return Err(said!("build.main-missing", "{file} is not there: LaTeX builds from the file on disk.", file = main.to_string()));
    }
    let program = find_program(engine).ok_or_else(|| said!("programs.not-installed", "{program} is not installed on this computer.", program = engine.to_string()))?;
    let (log, pdf) = (Path::new(&folder).join(format!("{job}.log")), Path::new(&folder).join(format!("{job}.pdf")));
    const QUIET: [&str; 3] = ["-interaction=nonstopmode", "-halt-on-error", "-file-line-error"];
    let latexmk = find_program("latexmk").filter(|_| engine != "tectonic" && may_use_latexmk);
    let mut with_latexmk = false;
    let mut ran = None;
    if engine == "tectonic" {
        ran = Some(("Tectonic", run(&program, &["--keep-logs", name], &folder, stop)?));
    } else if let Some(latexmk) = latexmk {
        let mut args: Vec<&str> = Vec::new();
        if is_chosen || !has_own_rules(&folder) {
            args.push(match engine {
                "xelatex" => "-xelatex",
                "lualatex" => "-lualatex",
                _ => "-pdf",
            });
        }
        args.extend(QUIET);
        args.push(name);
        // latexmk is a Perl program: where Perl is missing (MiKTeX on Windows) it does not start, and the engine is run itself
        match run(&latexmk, &args, &folder, stop) {
            Ok(done) if done.is_ok || log.is_file() => {
                with_latexmk = true;
                ran = Some(("latexmk", done));
            }
            Err(stopped) if stopped == STOPPED => return Err(stopped),
            _ => {}
        }
    }
    let (ran_name, done) = match ran {
        Some(ran) => ran,
        None => (engine, by_hand(&program, name, job, &folder, &QUIET, stop)?),
    };
    let record = read_lossy(&log);
    if !done.is_ok {
        return Err(failure(ran_name, &record, &done.said));
    }
    if !pdf.is_file() {
        return Err(said!("build.no-pdf", "{program} ended without an error, but there is no {job}.pdf beside {file}. If the folder has a latexmkrc that builds elsewhere or builds no PDF, choose the engine here.", program = ran_name.to_string(), job = job.to_string(), file = name.to_string()));
    }
    let (pages, undefined_citations, undefined_references) = remarks(&record);
    Ok(Built {
        path: pdf.to_string_lossy().into_owned(),
        engine: engine.to_string(),
        with_latexmk,
        pages,
        undefined_citations,
        undefined_references,
        log: log.to_string_lossy().into_owned(),
    })
}

/// The engine run as often as the document needs, with BibTeX or Biber after its first run: what latexmk would do.
fn by_hand(engine: &Path, name: &str, job: &str, folder: &str, quiet: &[&str], stop: &AtomicBool) -> Result<Ran, Said> {
    let mut args: Vec<&str> = quiet.to_vec();
    args.push(name);
    let mut done = run(engine, &args, folder, stop)?;
    if !done.is_ok {
        return Ok(done);
    }
    let in_folder = |ending: &str| Path::new(folder).join(format!("{job}.{ending}"));
    // the references: Biber where biblatex asks for it, BibTeX where the document names a database
    let references = if in_folder("bcf").is_file() {
        Some("biber")
    } else if read_lossy(&in_folder("aux")).contains("\\bibdata{") {
        Some("bibtex")
    } else {
        None
    };
    if let Some(tool) = references {
        let program = find_program(tool).ok_or_else(|| {
            said!(
                "build.reference-tool-missing",
                "The document's references are made by {tool}, which was not found beside your LaTeX. Install it there, or build with latexmk.",
                tool = tool.to_string()
            )
        })?;
        let made = run(&program, &[job], folder, stop)?;
        // a document that names its file of sources and cites nothing yet is no failure: BibTeX calls it one, latexmk does not
        let cites_nothing = tool == "bibtex" && made.said.contains("I found no \\citation commands") && made.said.contains("(There was 1 error message)");
        if !made.is_ok && !cites_nothing {
            let lines: Vec<&str> = made.said.lines().filter(|line| !line.trim().is_empty()).collect();
            return Err(said!(
                "build.references-not-read",
                "{tool} could not read the references:\n{said}",
                tool = tool.to_string(),
                said = (lines[lines.len().saturating_sub(10)..].join("\n")).to_string()
            ));
        }
    }
    // again until the numbers stand: twice after new references, once for a table of contents
    for _ in 0..3 {
        done = run(engine, &args, folder, stop)?;
        if !done.is_ok || !read_lossy(&in_folder("log")).contains("Rerun to get") {
            break;
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn the_engine_is_the_one_the_document_asks_for_among_those_installed() {
        let all = here(&["pdflatex", "xelatex", "lualatex"]);
        assert_eq!(engine_for("", "\\documentclass{article}", &all).as_deref(), Some("pdflatex"));
        assert_eq!(engine_for("", "\\usepackage[no-math]{fontspec}", &all).as_deref(), Some("xelatex"));
        assert_eq!(engine_for("", "\\usepackage{amsmath,polyglossia}", &here(&["pdflatex", "lualatex"])).as_deref(), Some("lualatex"));
        assert_eq!(engine_for("", "\\usepackage{luacode}", &all).as_deref(), Some("lualatex"));
        assert_eq!(engine_for("% !TEX TS-program = LuaLaTeX\n", "", &all).as_deref(), Some("lualatex"));
        assert_eq!(engine_for("% !TeX program = xelatex\n", "", &here(&["pdflatex"])).as_deref(), Some("pdflatex"), "a named engine that is not here is passed over");
        assert_eq!(engine_for("", "", &here(&["tectonic"])).as_deref(), Some("tectonic"));
        assert_eq!(engine_for("", "", &[]), None);
    }

    #[test]
    fn a_missing_package_is_named_with_what_to_do_about_it() {
        let log = "(./paper.tex\nLaTeX2e <2024-11-01>\n\n./paper.tex:3: LaTeX Error: File `siunitx.sty' not found.\n\nType X to quit or <RETURN> to proceed,\n";
        let told = explain(log).unwrap();
        assert!(told.contains("the package siunitx") && told.contains("tlmgr install siunitx") && told.contains("installs nothing"), "{told}");
        assert!(explain("! LaTeX Error: File `journal.cls' not found.").unwrap().contains("the class journal"));
        assert!(explain("! LaTeX Error: File `fig/plot.png' not found.").unwrap().contains("did not find fig/plot.png"));
    }

    #[test]
    fn an_error_is_told_with_its_file_its_line_and_what_latex_stopped_at() {
        let log = "This is pdfTeX\n(./paper.tex\n./chapters/one.tex:12: Undefined control sequence.\nl.12 A \\wrong\n             command.\nThe control sequence at the end\n";
        assert_eq!(explain(log).unwrap(), "chapters/one.tex, line 12: Undefined control sequence.\nl.12 A \\wrong");
        assert_eq!(
            explain("text\n! Missing $ inserted.\n<inserted text> \n                $\nl.7 a_b\n\nmore").unwrap(),
            "Missing $ inserted.\n<inserted text>\n                $\nl.7 a_b"
        );
        assert_eq!(explain("Output written on paper.pdf (2 pages, 1234 bytes)."), None);
    }

    #[test]
    fn what_latex_could_not_resolve_is_listed_once_and_the_pages_are_read() {
        let log = "LaTeX Warning: Citation `ghost1999' on page 1 undefined on input line 9.\nPackage natbib Warning: Citation `ghost1999' on page 2 undefined on input line 30.\nLaTeX Warning: Reference `fig:plan' on page 2 undefined on input line 31.\nLaTeX Warning: Citation `other' undefined on input line 4.\nOutput written on paper.pdf (3 pages, 51234 bytes).\n";
        assert_eq!(remarks(log), (Some(3), here(&["ghost1999", "other"]), here(&["fig:plan"])));
        // a key broken over two lines of the record is one key
        let broken = format!("LaTeX Warning: Citation `{}\ntail' on page 1 undefined on input line 2.\n", "k".repeat(54));
        assert_eq!(broken.lines().next().unwrap().chars().count(), 79);
        assert_eq!(remarks(&broken).1, [format!("{}tail", "k".repeat(54))]);
        assert_eq!(remarks("Output written on paper.pdf (1 page, 9 bytes).").0, Some(1));
    }

    #[test]
    fn a_main_file_whose_name_begins_like_an_option_is_given_to_the_programs_as_a_file() {
        assert_eq!(as_file("paper.tex"), "paper.tex");
        assert_eq!(as_file("-shell-escape.tex"), "./-shell-escape.tex");
    }

    /// A folder of its own below the system's temporary one, empty at the start.
    #[cfg(unix)]
    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("queskat-latex-here-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A program that does nothing but end as told.
    #[cfg(unix)]
    fn program(at: &Path, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_latex_in_a_folder_the_author_names_is_found_in_the_installation_too_and_started_once() {
        // the folder of the programs themselves
        let plain = scratch("plain");
        program(&plain.join("xelatex"), "echo XeTeX 3.14");
        let found = latex_in(&plain.to_string_lossy()).unwrap();
        assert_eq!((found.engines.clone(), found.works, found.has_chktex), (vec!["xelatex".to_string()], true, false));
        assert_eq!(found.folder, plain.to_string_lossy());

        // the folder of a TeX Live: the programs are below it, under the year and the system
        let texlive = scratch("texlive");
        for year in ["2024", "2025"] {
            program(&texlive.join(year).join("bin/universal-darwin/pdflatex"), "echo pdfTeX 3.14");
        }
        program(&texlive.join("2025/bin/universal-darwin/chktex"), "exit 0");
        let found = latex_in(&texlive.to_string_lossy()).unwrap();
        assert_eq!((found.engines.clone(), found.works, found.has_chktex), (vec!["pdflatex".to_string()], true, true));
        assert!(found.folder.ends_with("2025/bin/universal-darwin"), "the newest year is taken: {}", found.folder);

        for folder in [plain, texlive] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_latex_that_is_there_and_does_not_start_is_said_with_what_it_answered() {
        let broken = scratch("broken");
        program(&broken.join("bin/pdflatex"), "echo 'kpathsea: cannot find texmf.cnf' >&2; exit 1");
        let found = latex_in(&broken.to_string_lossy()).unwrap();
        assert_eq!((found.engines.len(), found.works), (1, false));
        assert!(found.why.contains("cannot find texmf.cnf"), "{}", found.why);
        let _ = std::fs::remove_dir_all(broken);
    }

    #[test]
    fn a_folder_without_latex_is_refused_with_what_to_choose() {
        let empty = std::env::temp_dir().join(format!("queskat-latex-here-{}-empty", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        for folder in [empty.to_string_lossy().into_owned(), String::new(), "/no/such/folder".to_string()] {
            assert_eq!(latex_in(&folder).unwrap_err().name, "latex.none-in-folder");
        }
        let _ = std::fs::remove_dir_all(empty);
    }

    #[test]
    fn chktex_remarks_come_as_hints_at_their_places_without_what_the_editor_says_itself() {
        // passed over where there is no ChkTeX
        let text = "\\documentclass{article}\n\\begin{document}\nFür Figure \\ref{x} ...\n\\begin{itemize}\n\\item x\n\\end{enumerate}\n\\end{document}\n";
        let Some(found) = chktex(text, "/no/such/folder") else { return };
        let units: Vec<u16> = text.encode_utf16().collect();
        let marked = |hint: &Hint| String::from_utf16(&units[hint.from..hint.to]).unwrap();
        let dots = found.iter().find(|hint| hint.name == "11").expect("the ellipsis is remarked on");
        assert_eq!((dots.rule, dots.line, marked(dots).as_str()), ("chktex", 3, "..."));
        assert!(dots.more.contains("\\ldots"), "{}", dots.more);
        // the environment that does not match is the editor's own hint
        assert!(found.iter().all(|hint| hint.name != "9"), "{found:?}");
    }
}
