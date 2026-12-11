//! A LaTeX document open in the editor: read by LaTeX's rules where the editor reads it, and
//! refused in words where the editor's work is markdown's alone.

use queskat_app::{ExportOptions, FileFormat, PdfChoice, Session};
use queskat_core::host::{Host, MemoryHost};
use queskat_core::words::Format;
use std::sync::Arc;

mod memory;
use memory::Memory;

const DOCUMENT: &str = "/work/paper.tex";
const TEXT: &str = "\\documentclass{article}\n\\title{Walking Breaks}\n\\begin{document}\n\\maketitle\n\n\\section{Method}\n\nWe recruited 48 subjects~\\cite{smith2020,ghost1999}. % \\cite{old}\n\n\\begin{thebibliography}{9}\n\\bibitem{smith2020} J.~Smith, Sitting, 2020.\n\\end{thebibliography}\n\\end{document}\n";

fn opened() -> (Arc<Memory>, Session) {
    let host = Arc::new(Memory(MemoryHost::default()));
    host.write(DOCUMENT, TEXT).unwrap();
    let (session, opened) = Session::open(host.clone(), DOCUMENT).unwrap();
    assert_eq!(opened.format, Format::Latex);
    assert_eq!(serde_json::to_value(&opened).unwrap()["format"], "latex");
    (host, session)
}

#[test]
fn a_tex_file_opens_as_latex_and_is_counted_and_cited_by_its_rules() {
    let (_, session) = opened();
    // title (2), heading (1), "We recruited 48 subjects" (4)
    assert_eq!(session.log_view(TEXT).unwrap().words, 7);
    let sources = session.sources_view(TEXT);
    assert_eq!((sources.entries, sources.cited, sources.missing.clone()), (1, 2, vec!["ghost1999".to_string()]));
    assert_eq!(sources.files[0].format, "thebibliography");
    assert!(sources.style.is_none());
}

#[test]
fn a_markdown_file_is_what_it_was() {
    let host = Arc::new(Memory(MemoryHost::default()));
    host.write("/work/thesis.md", "# Thesis\n\nWe cite @smith2020.\n").unwrap();
    let (session, opened) = Session::open(host.clone(), "/work/thesis.md").unwrap();
    assert_eq!(opened.format, Format::Markdown);
    assert_eq!(session.sources_view(&opened.text).cited, 1);
}

#[test]
fn the_export_refuses_latex_in_words_and_a_move_keeps_the_document_latex() {
    let (host, session) = opened();
    let refused = session.export_document(FileFormat::Pdf, "/work/paper.pdf", TEXT, None, &PdfChoice::default()).unwrap_err();
    assert!(refused.contains("its PDF is made by LaTeX itself"), "{refused}");
    assert!(session.move_document("/work/paper.md", TEXT).unwrap_err().contains("ends in .tex"));
    session.move_document("/work/chapters/intro.tex", TEXT).unwrap();
    assert_eq!(host.read("/work/chapters/intro.tex").unwrap(), TEXT);
    assert!(!host.exists(DOCUMENT));
}

#[test]
fn the_disclosure_beside_a_tex_file_is_named_after_it_without_its_ending() {
    let (_, session) = opened();
    let targets = session.disclosure_targets(&ExportOptions { format: "tex".into(), language: "en".into(), ..Default::default() }).unwrap();
    assert_eq!(targets[0].replace('\\', "/"), "/work/paper.ai-register.en.tex");
}

// ------------------------------------------------------------ a document of several files

fn thesis() -> Arc<Memory> {
    let host = Arc::new(Memory(MemoryHost::default()));
    host.write(
        "/work/thesis/main.tex",
        "\\documentclass{book}\n\\title{A Thesis}\n\\begin{document}\n\\maketitle\n\\include{chapters/one}\n\\include{chapters/two}\n\\bibliography{refs}\n\\end{document}\n",
    )
    .unwrap();
    host.write("/work/thesis/chapters/one.tex", "\\chapter{One}\nWe cite~\\cite{smith2020} and \\cite{ghost1999}.\n").unwrap();
    host.write("/work/thesis/chapters/two.tex", "\\chapter{Two}\nThree more words.\n").unwrap();
    host.write("/work/thesis/refs.bib", "@article{smith2020,\n  author = {Smith, J.},\n  title = {Sitting},\n  year = {2020}\n}\n").unwrap();
    host
}

#[test]
fn a_chapter_is_read_with_the_bibliography_its_main_file_names() {
    let host = thesis();
    let chapter = "/work/thesis/chapters/one.tex";
    let (session, opened) = Session::open(host.clone(), chapter).unwrap();
    let sources = session.sources_view(&opened.text);
    // found from the main file's folder, not from the chapter's
    // (on Windows the folder is spelled with backslashes; it is the same file)
    assert_eq!(sources.files.iter().map(|file| (file.path.replace('\\', "/"), file.entries)).collect::<Vec<_>>(), [("/work/thesis/refs.bib".to_string(), 1)]);
    assert_eq!((sources.cited, sources.missing), (2, vec!["ghost1999".to_string()]));
    assert_eq!(session.search_bibliography("sitting", &opened.text).len(), 1);
}

#[test]
fn the_hints_on_a_chapter_know_the_labels_of_the_other_files_the_bibliography_and_what_is_on_disk() {
    let host = thesis();
    host.write("/work/thesis/chapters/two.tex", "\\chapter{Two}\\label{ch:two}\nThree more words.\n").unwrap();
    host.write("/work/thesis/figures/plot.pdf", "%PDF").unwrap();
    let chapter = "/work/thesis/chapters/one.tex";
    let text = "\\chapter{One}\\label{ch:two}\nSee~\\ref{ch:two} and \\ref{ch:three}; we cite~\\cite{smith2020, ghost1999}.\n\\includegraphics{figures/plot}\n\\includegraphics{figures/gone.png}\n\\begin{itemize}\n";
    host.write(chapter, text).unwrap();
    let (session, _) = Session::open(host.clone(), chapter).unwrap();
    let found = session.latex_hints(text, false).unwrap();
    assert_eq!(found.chktex, "off");
    assert_eq!(
        found.hints.iter().map(|hint| (hint.rule, hint.line, hint.name.as_str(), hint.more.as_str())).collect::<Vec<_>>(),
        [
            // the label is the second chapter's too; a picture is looked for from the main file's folder, with the endings LaTeX tries
            ("labelTwice", 1, "ch:two", "chapters/two.tex"),
            ("refNothing", 2, "ch:three", ""),
            ("citeNothing", 2, "ghost1999", ""),
            ("pictureMissing", 4, "figures/gone.png", ""),
            ("beginOpen", 5, "itemize", ""),
        ]
    );

    // a markdown document has none
    host.write("/work/notes.md", "# Notes\n").unwrap();
    assert!(Session::open(host.clone(), "/work/notes.md").unwrap().0.latex_hints("# Notes\n", true).is_none());
}

#[test]
fn the_whole_document_is_its_main_file_and_what_that_takes_in_with_all_their_words() {
    let host = thesis();
    let (session, opened) = Session::open(host.clone(), "/work/thesis/chapters/two.tex").unwrap();
    let whole = session.latex_view(&opened.text).unwrap();
    assert_eq!((whole.main.as_str(), whole.is_main), ("../main.tex", false));
    assert_eq!(whole.files, ["main.tex", "chapters/one.tex", "chapters/two.tex"]);
    // the title (2), chapter one (1 + 3), chapter two (1 + 3): and what is typed in the window counts at once
    assert_eq!(whole.words, 10);
    assert_eq!(session.latex_view("\\chapter{Two}\nThree more words here.\n").unwrap().words, 11);
    assert!(whole.missing.is_empty() && whole.needs_graphicx);
    let (main, opened) = Session::open(host.clone(), "/work/thesis/main.tex").unwrap();
    let whole = main.latex_view(&opened.text).unwrap();
    assert_eq!((whole.main.as_str(), whole.is_main, whole.words), ("main.tex", true, 10));
    // a document alone is a whole of one file, and markdown is none
    let (session, _) = opened_alone();
    assert_eq!(session.latex_view(TEXT).unwrap().files, ["paper.tex"]);
    host.write("/work/notes.md", "# Notes\n").unwrap();
    assert_eq!(Session::open(host.clone(), "/work/notes.md").unwrap().0.latex_view("# Notes\n"), None);
}

fn opened_alone() -> (Session, ()) {
    (opened().1, ())
}

// ------------------------------------------------------------ pictures

struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("queskat-latex-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        // the folder as the system names it: on macOS the temporary folder is behind a link.
        // On Windows that name begins with `\\?\`, which no file dialog gives: it is taken off
        let named = path.canonicalize().unwrap().to_string_lossy().into_owned();
        Folder(std::path::PathBuf::from(named.strip_prefix(r"\\?\").unwrap_or(&named)))
    }

    fn path(&self, relative: &str) -> String {
        self.0.join(relative).to_string_lossy().into_owned()
    }

    fn write(&self, relative: &str, text: &str) -> String {
        let path = self.path(relative);
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }

    fn picture(&self, relative: &str) -> String {
        let path = self.path(relative);
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pictures/picture.png"), &path).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn disk() -> Arc<queskat_core::host::DiskHost> {
    Arc::new(queskat_core::host::DiskHost)
}

#[test]
fn a_picture_is_named_as_latex_names_it_and_one_latex_cannot_set_is_refused_in_words() {
    let folder = Folder::new("picture");
    let document = folder.write("paper/paper.tex", "\\documentclass{article}\n\\begin{document}\nText.\n\\end{document}\n");
    let (session, _) = Session::open(disk(), &document).unwrap();
    // no brackets around a name with a space: that is markdown's way
    let seen = session.picture(&folder.picture("paper/my figures/plot (1).png")).unwrap();
    assert_eq!((seen.path.as_str(), seen.is_inside), ("my figures/plot (1).png", true));
    assert!(!session.picture(&folder.picture("shared/logo.png")).unwrap().is_inside);
    std::fs::write(folder.path("paper/moving.gif"), b"GIF89a").unwrap();
    let refused = session.picture(&folder.path("paper/moving.gif")).unwrap_err();
    assert!(refused.contains("LaTeX sets PNG, JPEG and PDF"), "{refused}");
    assert!(session.picture(&folder.picture("paper/50%.png")).unwrap_err().contains("reads as a command"));
    assert!(session.paste_picture("webp", b"RIFF").unwrap_err().contains("LaTeX sets PNG, JPEG and PDF"));
    // a copy goes into the pictures' folder beside the document, as in markdown
    assert_eq!(session.copy_picture(&folder.path("shared/logo.png")).unwrap().path, "images/logo.png");
    assert!(std::path::Path::new(&folder.path("paper/images/logo.png")).is_file());
    assert_eq!(session.paste_picture("png", b"\x89PNG").unwrap().path, format!("images/picture-{}.png", &queskat_core::host::Host::now(&queskat_core::host::DiskHost)[..10]));
}

#[test]
fn in_a_chapter_a_picture_is_named_and_copied_from_the_main_files_folder() {
    let folder = Folder::new("chapter");
    folder.write("thesis/main.tex", "\\documentclass{book}\n\\usepackage{graphicx}\n\\begin{document}\n\\input{chapters/one}\n\\end{document}\n");
    let chapter = folder.write("thesis/chapters/one.tex", "\\chapter{One}\nText.\n");
    let (session, opened) = Session::open(disk(), &chapter).unwrap();
    assert_eq!(session.picture(&folder.picture("thesis/chapters/plot.png")).unwrap().path, "chapters/plot.png");
    assert_eq!(session.copy_picture(&folder.picture("elsewhere/logo.png")).unwrap().path, "images/logo.png");
    assert!(std::path::Path::new(&folder.path("thesis/images/logo.png")).is_file() && !std::path::Path::new(&folder.path("thesis/chapters/images")).exists());
    assert!(!session.latex_view(&opened.text).unwrap().needs_graphicx);
    // a chapter's move leaves its pictures where LaTeX looks for them: from the main file
    assert_eq!(session.pictures_to_move(&folder.path("thesis/parts/one.tex"), "\\includegraphics{chapters/plot.png}"), Default::default());
}

#[test]
fn a_moved_latex_document_takes_its_pictures_along_or_names_them_from_its_new_place() {
    use queskat_app::picture::Along;
    let folder = Folder::new("moved");
    let text = "\\documentclass{article}\n\\usepackage{graphicx}\n\\begin{document}\n\\includegraphics[width=0.6\\linewidth]{fig/plot}\n% \\includegraphics{fig/old.png}\n\\includegraphics{ ../shared/logo.png }\n\\includegraphics{gone.png}\n\\end{document}\n";
    let document = folder.write("paper/paper.tex", text);
    folder.picture("paper/fig/plot.png");
    folder.picture("paper/fig/old.png");
    folder.picture("shared/logo.png");
    let (session, _) = Session::open(disk(), &document).unwrap();
    let found = session.pictures_to_move(&folder.path("elsewhere/deep/paper.tex"), text);
    assert_eq!((found.inside, found.outside), (vec!["fig/plot".to_string()], vec!["../shared/logo.png".to_string()]));
    let moved = session.move_with_pictures(&folder.path("elsewhere/deep/paper.tex"), text, Along::Copy).unwrap();
    // the copied picture keeps its way, without the ending the author left out; the other is named from the new place
    assert_eq!(moved, text.replace("{ ../shared/logo.png }", "{ ../../shared/logo.png }"));
    assert!(std::path::Path::new(&folder.path("elsewhere/deep/fig/plot.png")).is_file() && !std::path::Path::new(&folder.path("elsewhere/deep/fig/old.png")).exists());
    let (session, _) = Session::open(disk(), &folder.path("elsewhere/deep/paper.tex")).unwrap();
    let back = session.move_with_pictures(&folder.path("paper/again.tex"), &moved, Along::Leave).unwrap();
    assert!(back.contains("{../elsewhere/deep/fig/plot}") && back.contains("{ ../shared/logo.png }"), "{back}");
}

// ------------------------------------------------------------ the PDF

/// The folder of a document to build, or None where this computer has no LaTeX: the build is then not tried.
fn with_latex(name: &str) -> Option<Folder> {
    if queskat_app::build::tools().engines.iter().any(|engine| engine == "pdflatex") {
        Some(Folder::new(name))
    } else {
        eprintln!("no pdflatex on this computer: the build is not tried");
        None
    }
}

#[test]
fn the_pdf_is_built_beside_the_main_file_with_its_references_and_what_latex_could_not_resolve() {
    let Some(folder) = with_latex("build") else { return };
    let main =
        folder.write("thesis/main.tex", "\\documentclass{article}\n\\begin{document}\n\\input{chapters/one}\n\\bibliographystyle{plain}\n\\bibliography{refs}\n\\end{document}\n");
    let chapter = folder.write("thesis/chapters/one.tex", "\\section{One}\nWe cite~\\cite{smith2020} and \\cite{ghost1999}, see Figure~\\ref{fig:none}.\n");
    folder.write("thesis/refs.bib", "@article{smith2020,\n  author = {Smith, Jane},\n  title = {Sitting},\n  journal = {Journal},\n  year = {2020}\n}\n");
    // asked for in the chapter: what is built is the document it belongs to
    let (session, opened) = Session::open(disk(), &chapter).unwrap();
    let setup = session.build_setup(&opened.text).unwrap();
    assert_eq!((setup.engine.as_deref(), setup.pdf.as_str(), setup.document.main.as_str()), (Some("pdflatex"), folder.path("thesis/main.pdf").as_str(), "../main.tex"));
    assert!(session.build_pdf("\\section{One}\nNot saved.\n", None).unwrap_err().contains("not saved"));
    let built = session.build_pdf(&opened.text, None).unwrap();
    assert_eq!((built.path.as_str(), built.engine.as_str(), built.pages), (folder.path("thesis/main.pdf").as_str(), "pdflatex", Some(1)));
    assert!(std::fs::read(&built.path).unwrap().starts_with(b"%PDF"));
    assert_eq!((built.undefined_citations, built.undefined_references), (vec!["ghost1999".to_string()], vec!["fig:none".to_string()]));
    // the reference that is there was set: BibTeX ran, and LaTeX again after it
    assert!(std::fs::read_to_string(folder.path("thesis/main.bbl")).unwrap().contains("Jane Smith"));
    assert!(session.build_pdf(&opened.text, Some("tectonic-of-nowhere")).unwrap_err().contains("not installed"));
    let _ = main;
}

#[test]
fn a_build_that_fails_says_where_latex_stopped_and_which_package_is_missing() {
    let Some(folder) = with_latex("fails") else { return };
    let text = "\\documentclass{article}\n\\begin{document}\nA \\wrongcommand here.\n\\end{document}\n";
    let (session, _) = Session::open(disk(), &folder.write("paper.tex", text)).unwrap();
    let failed = session.build_pdf(text, None).unwrap_err();
    assert!(failed.contains("paper.tex, line 3: Undefined control sequence") && failed.contains("l.3 A \\wrongcommand"), "{failed}");
    let text = "\\documentclass{article}\n\\usepackage{nosuchpackageqk}\n\\begin{document}\nText.\n\\end{document}\n";
    let (session, _) = Session::open(disk(), &folder.write("other.tex", text)).unwrap();
    let failed = session.build_pdf(text, None).unwrap_err();
    assert!(failed.contains("the package nosuchpackageqk") && failed.contains("installs nothing"), "{failed}");
    // a file the document takes in and that is not there is said before LaTeX is run
    let text = "\\documentclass{article}\n\\begin{document}\n\\input{gone}\n\\end{document}\n";
    let (session, _) = Session::open(disk(), &folder.write("third.tex", text)).unwrap();
    assert!(session.build_pdf(text, None).unwrap_err().contains("takes in gone.tex"));
}

#[test]
fn a_document_that_names_its_sources_and_cites_nothing_yet_is_built_all_the_same() {
    let Some(folder) = with_latex("cites-nothing") else { return };
    let main = folder.write("paper/main.tex", "\\documentclass{article}\n\\begin{document}\nNo source yet.\n\\bibliographystyle{plain}\n\\bibliography{refs}\n\\end{document}\n");
    folder.write("paper/refs.bib", "% nothing yet\n");
    // BibTeX ends with an error where nothing is cited; run by the editor itself, that must not stop the build
    let built = queskat_app::build::build_with(&main, "pdflatex", false, false, &Default::default()).unwrap();
    assert!(std::fs::read(&built.path).unwrap().starts_with(b"%PDF"));
    // a file of sources BibTeX cannot find is still said
    let broken =
        folder.write("broken/main.tex", "\\documentclass{article}\n\\begin{document}\nWe cite~\\cite{a}.\n\\bibliographystyle{plain}\n\\bibliography{nowhere}\n\\end{document}\n");
    assert!(queskat_app::build::build_with(&broken, "pdflatex", false, false, &Default::default()).unwrap_err().contains("could not read the references"));
}

#[test]
fn without_latexmk_the_engine_is_run_as_often_as_the_references_need() {
    let Some(folder) = with_latex("byhand") else { return };
    let main = folder.write("paper.tex", "\\documentclass{article}\n\\begin{document}\n\\tableofcontents\n\\section{One}\\label{one}\nSee Section~\\ref{one} and \\cite{smith2020}.\n\\bibliographystyle{plain}\n\\bibliography{refs}\n\\end{document}\n");
    folder.write("refs.bib", "@article{smith2020,\n  author = {Smith, Jane},\n  title = {Sitting},\n  journal = {Journal},\n  year = {2020}\n}\n");
    let built = queskat_app::build::build_with(&main, "pdflatex", false, false, &Default::default()).unwrap();
    assert!(!built.with_latexmk && built.pages == Some(1));
    // nothing is left unresolved: the reference, the citation and the contents all stand
    assert_eq!((built.undefined_citations, built.undefined_references), (Vec::<String>::new(), Vec::<String>::new()));
    assert!(std::fs::read_to_string(folder.path("paper.toc")).unwrap().contains("One"));
}

#[test]
fn a_build_that_never_ends_can_be_stopped() {
    let Some(folder) = with_latex("stopped") else { return };
    let text = "\\documentclass{article}\n\\begin{document}\n\\loop\\iftrue\\repeat\n\\end{document}\n";
    let (session, _) = Session::open(disk(), &folder.write("paper.tex", text)).unwrap();
    let session = Arc::new(session);
    let stopper = session.clone();
    let started = std::time::Instant::now();
    let stop = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        stopper.stop_build();
    });
    assert_eq!(session.build_pdf(text, None).unwrap_err(), queskat_app::build::STOPPED);
    stop.join().unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    // and LaTeX itself is gone with it: no pdflatex is left working on this folder
    std::thread::sleep(std::time::Duration::from_millis(300));
    let left =
        std::process::Command::new("pgrep").args(["-f", &folder.path("")]).output().map(|found| String::from_utf8_lossy(&found.stdout).trim().to_string()).unwrap_or_default();
    assert_eq!(left, "", "a process is left behind");
}
