//! Beginning something new (#87): what the dialog "New" asked becomes files an author can work in
//! at once, a LaTeX document builds as it is made, and nothing that is there is written over.

use queskat_app::begin::{begin, in_file_name, in_latex, Begin, Citing, Kind};
use queskat_app::Session;
use queskat_core::host::{DiskHost, Host, MemoryHost};
use queskat_core::project_file::ProjectFile;
use std::sync::Arc;

mod memory;
use memory::Memory;

/// What `begin` made, by one spelling of its path: on Windows the editor names it with backslashes.
fn one(path: String) -> String {
    path.replace('\\', "/")
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_new_latex_document_has_its_title_its_language_and_a_first_section() {
    let host = Memory(MemoryHost::default());
    let asked = Begin { kind: Kind::Latex, title: "Walking & Sitting".into(), author: names(&["Ada Lovelace", " ", "Max_Muster"]), language: "de".into(), ..Default::default() };
    // a name without an ending gets the one of its kind
    assert_eq!(one(begin(&host, "/work/paper", &asked).unwrap()), "/work/paper.tex");
    let expected = "\\documentclass{article}\n\n\\usepackage[ngerman]{babel}\n\n\\title{Walking \\& Sitting}\n\\author{Ada Lovelace \\and Max\\_Muster}\n\\date{\\today}\n\n\\begin{document}\n\n\\maketitle\n\n\\section{Einleitung}\n\n\n\n\\end{document}\n";
    assert_eq!(host.read("/work/paper.tex").unwrap(), expected);
    assert!(!host.exists("/work/references.bib"), "no file of sources unless it was asked for");
    // with nothing said it is the fewest lines that build, in English
    begin(&host, "/work/bare.tex", &Begin { kind: Kind::Latex, document_class: "book".into(), ..Default::default() }).unwrap();
    assert_eq!(
        host.read("/work/bare.tex").unwrap(),
        "\\documentclass{article}\n\n\\usepackage[english]{babel}\n\n\\begin{document}\n\n\\section{Introduction}\n\n\n\n\\end{document}\n"
    );
}

#[test]
fn a_new_latex_document_that_cites_gets_a_file_of_sources_and_keeps_one_that_is_there() {
    let host = Memory(MemoryHost::default());
    begin(&host, "/work/a.tex", &Begin { kind: Kind::Latex, bibliography: Citing::Bibtex, ..Default::default() }).unwrap();
    let text = host.read("/work/a.tex").unwrap();
    assert!(text.contains("\\usepackage{natbib}") && text.contains("\\bibliographystyle{plainnat}\n\\bibliography{references}\n\n\\end{document}"), "{text}");
    assert!(host.read("/work/references.bib").unwrap().starts_with("% The sources"));
    host.write("/work/references.bib", "@book{mine}").unwrap();
    begin(&host, "/work/b.tex", &Begin { kind: Kind::Latex, bibliography: Citing::Biblatex, ..Default::default() }).unwrap();
    let text = host.read("/work/b.tex").unwrap();
    assert!(text.contains("\\usepackage[backend=biber]{biblatex}\n\\addbibresource{references.bib}") && text.contains("\\printbibliography"), "{text}");
    assert_eq!(host.read("/work/references.bib").unwrap(), "@book{mine}");
}

#[test]
fn a_new_markdown_document_begins_with_its_title_and_authors_or_with_nothing() {
    let host = Memory(MemoryHost::default());
    assert_eq!(one(begin(&host, "/work/notes", &Begin::default()).unwrap()), "/work/notes.md");
    assert_eq!(host.read("/work/notes.md").unwrap(), "");
    // markdown cites by its own means: nothing of LaTeX's is written beside it
    begin(&host, "/work/essay.md", &Begin { title: "On \"Rest\"".into(), author: names(&["Ada"]), bibliography: Citing::Bibtex, ..Default::default() }).unwrap();
    assert_eq!(host.read("/work/essay.md").unwrap(), "---\ntitle: \"On \\\"Rest\\\"\"\nauthor:\n  - \"Ada\"\n---\n\n");
    assert!(!host.exists("/work/references.bib"));
}

#[test]
fn a_file_or_a_folder_that_is_there_is_never_written_over() {
    let host = Memory(MemoryHost::default());
    host.write("/work/paper.tex", "mine").unwrap();
    host.write("/work/thesis/old.md", "mine").unwrap();
    let refused = begin(&host, "/work/paper.tex", &Begin { kind: Kind::Latex, ..Default::default() }).unwrap_err();
    assert!(refused.contains("is there already"), "{refused}");
    for kind in [Kind::LatexProject, Kind::MarkdownProject] {
        let refused = begin(&host, "/work/thesis", &Begin { kind, ..Default::default() }).unwrap_err();
        assert!(refused.contains("holds files"), "{refused}");
    }
    assert_eq!((host.read("/work/paper.tex").unwrap(), host.list("/work/thesis").unwrap()), ("mine".to_string(), vec!["old.md".to_string()]));
    assert!(begin(&host, "/", &Begin { kind: Kind::LatexProject, ..Default::default() }).unwrap_err().contains("needs a name"));
    // a folder with nothing but what the system keeps there is free
    host.write("/work/empty/.DS_Store", "").unwrap();
    begin(&host, "/work/empty/", &Begin { kind: Kind::LatexProject, ..Default::default() }).unwrap();
    assert!(host.exists("/work/empty/main.tex"));
}

#[test]
fn a_new_latex_project_is_a_main_file_that_takes_in_its_chapters() {
    let host = Memory(MemoryHost::default());
    let asked = Begin {
        kind: Kind::LatexProject,
        title: "Thesis".into(),
        author: names(&["Ada"]),
        document_class: "report".into(),
        chapters: names(&["Einführung", "", "Methods & Data", "§§"]),
        bibliography: Citing::Bibtex,
        language: "en".into(),
    };
    assert_eq!(one(begin(&host, "/work/thesis", &asked).unwrap()), "/work/thesis/main.tex");
    let main = host.read("/work/thesis/main.tex").unwrap();
    let expected = "\\maketitle\n\n\\tableofcontents\n\n\\input{chapters/01-einfuehrung}\n\\input{chapters/02-methods-data}\n\\input{chapters/03-chapter}\n\n\\bibliographystyle{plainnat}\n\\bibliography{references}\n\n\\end{document}\n";
    assert!(main.starts_with("\\documentclass{report}\n") && main.ends_with(expected), "{main}");
    assert_eq!(host.read("/work/thesis/chapters/02-methods-data.tex").unwrap(), "% !TEX root = ../main.tex\n\\chapter{Methods \\& Data}\n\n");
    assert!(host.exists("/work/thesis/references.bib"));
    // the editor reads it as one document, from the main file and from a chapter
    let host = Arc::new(host);
    let (session, opened) = Session::open(host.clone(), "/work/thesis/chapters/01-einfuehrung.tex").unwrap();
    assert_eq!(session.build_setup(&opened.text).unwrap().document.main, "../main.tex");
    // an article has sections and no list of contents; without chapters the main file is the whole document
    begin(host.as_ref(), "/work/paper", &Begin { kind: Kind::LatexProject, chapters: names(&["One"]), ..Default::default() }).unwrap();
    assert!(!host.read("/work/paper/main.tex").unwrap().contains("tableofcontents"));
    assert_eq!(host.read("/work/paper/chapters/01-one.tex").unwrap(), "% !TEX root = ../main.tex\n\\section{One}\n\n");
    begin(host.as_ref(), "/work/alone", &Begin { kind: Kind::LatexProject, document_class: "book".into(), ..Default::default() }).unwrap();
    assert!(host.read("/work/alone/main.tex").unwrap().contains("\\begin{document}\n\n\\chapter{Introduction}\n"));
    assert!(host.list("/work/alone").unwrap() == vec!["main.tex".to_string()]);
}

#[test]
fn a_new_markdown_project_lists_its_chapters_and_has_its_title_page() {
    let host = Arc::new(Memory(MemoryHost::default()));
    let asked = Begin {
        kind: Kind::MarkdownProject,
        title: "A Book".into(),
        author: names(&["Ada", "Max"]),
        chapters: names(&["Intro", "Method"]),
        bibliography: Citing::Biblatex,
        ..Default::default()
    };
    assert_eq!(one(begin(host.as_ref(), "/work/My Book", &asked).unwrap()), "/work/My Book/chapters/01-intro.md");
    assert_eq!(host.read("/work/My Book/chapters/02-method.md").unwrap(), "# Method\n\n");
    let project = ProjectFile::load(host.as_ref(), "/work/My Book/My Book.queskat.json").unwrap();
    assert_eq!(project.files, names(&["chapters/01-intro.md", "chapters/02-method.md"]));
    assert_eq!((project.title_page.title.as_str(), project.title_page.author.clone(), project.id.is_empty()), ("A Book", names(&["Ada", "Max"]), false));
    assert!(!host.exists("/work/My Book/references.bib"));
    // the chapter opens as a file of that project
    let (session, opened) = Session::open(host.clone(), "/work/My Book/chapters/01-intro.md").unwrap();
    assert_eq!(session.project_overview(&opened.text).unwrap().unwrap().files.len(), 2);
    // without chapters it is one empty file named after the project
    assert_eq!(one(begin(host.as_ref(), "/work/Über uns", &Begin { kind: Kind::MarkdownProject, ..Default::default() }).unwrap()), "/work/Über uns/ueber-uns.md");
    assert_eq!(ProjectFile::load(host.as_ref(), "/work/Über uns/Über uns.queskat.json").unwrap().files, names(&["ueber-uns.md"]));
}

#[test]
fn names_are_written_so_that_latex_prints_them_and_files_can_carry_them() {
    assert_eq!(in_latex("50% of A_B {x} #1 $5 a\\b ~ ^"), "50\\% of A\\_B \\{x\\} \\#1 \\$5 a\\textbackslash{}b \\textasciitilde{} \\textasciicircum{}");
    assert_eq!((in_file_name("  Größe & Maß: 2. Teil "), in_file_name("???"), in_file_name("Résumé")), ("groesse-mass-2-teil".to_string(), String::new(), "r-sum".to_string()));
}

#[test]
fn a_new_latex_project_builds_as_it_was_made_with_and_without_latexmk() {
    if !queskat_app::build::tools().engines.iter().any(|engine| engine == "pdflatex") {
        eprintln!("no pdflatex on this computer: the build is not tried");
        return;
    }
    let root = std::env::temp_dir().join(format!("queskat-begin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (at, (language, may_use_latexmk)) in [("en", true), ("de", false)].into_iter().enumerate() {
        let folder = root.join(format!("thesis-{at}")).to_string_lossy().into_owned();
        let asked = Begin {
            kind: Kind::LatexProject,
            title: "Thesis & more".into(),
            author: names(&["Ada", "Max"]),
            document_class: "report".into(),
            chapters: names(&["Introduction", "Method"]),
            bibliography: Citing::Bibtex,
            language: language.into(),
        };
        // nothing is cited yet: the list of sources is empty, and that is no failure
        let main = begin(&DiskHost, &folder, &asked).unwrap();
        let built = queskat_app::build::build_with(&main, "pdflatex", false, may_use_latexmk, &Default::default()).unwrap();
        assert!(std::fs::read(&built.path).unwrap().starts_with(b"%PDF"), "{language}");
    }
    let single = root.join("paper.tex").to_string_lossy().into_owned();
    begin(&DiskHost, &single, &Begin { kind: Kind::Latex, title: "Paper".into(), ..Default::default() }).unwrap();
    assert!(queskat_app::build::build(&single, "pdflatex", false, &Default::default()).is_ok());
    let _ = std::fs::remove_dir_all(&root);
}
