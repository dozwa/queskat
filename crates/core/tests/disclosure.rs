//! The register of a document written in the editor (`Profile::Editor`), where it says something
//! else than the plugin's: the golden tests hold the plugin's wording.

use queskat_core::disclosure::{disclosure, register, statement, DocFormat, Kept, Lang, Profile, Written};
use queskat_core::log::parse_log;
use queskat_core::types::LogEntry;
use std::path::PathBuf;

fn full_log() -> Vec<LogEntry> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/logs/full.jsonl");
    parse_log(&std::fs::read_to_string(path).unwrap())
}

fn full_register(lang: Lang, format: DocFormat) -> String {
    disclosure(&full_log(), "thesis.md", lang, format, Profile::Editor)
}

#[test]
fn requests_of_one_day_have_a_date_and_those_of_several_a_range() {
    let (english, german) = (full_register(Lang::En, DocFormat::Md), full_register(Lang::De, DocFormat::Md));
    assert!(english.contains("| 2 requests, 2026-10-07 |") && english.contains("| 2 requests, 2026-10-01 to 2026-10-07 |"), "{english}");
    assert!(german.contains("| 2 Anfragen, 2026-10-07 |") && german.contains("| 2 Anfragen, 2026-10-01 bis 2026-10-07 |"), "{german}");
    assert!(!english.contains("2026-10-07 to 2026-10-07") && !german.contains("2026-10-07 bis 2026-10-07"));
    assert!(full_register(Lang::De, DocFormat::Tex).contains("2 Anfragen, 2026-10-07 &"));
}

#[test]
fn a_heading_in_latex_is_set_ragged_and_the_german_one_on_the_log_is_short() {
    let german = full_register(Lang::De, DocFormat::Tex);
    assert!(german.contains("\\subsection*{\\raggedright Rückgängig gemachte Änderungen am KI-Protokoll}"), "{german}");
    assert!(full_register(Lang::De, DocFormat::Md).contains("## Rückgängig gemachte Änderungen am KI-Protokoll\n"));
    for text in [german, full_register(Lang::En, DocFormat::Tex)] {
        let headings: Vec<&str> = text.lines().filter(|line| line.starts_with("\\subsection")).collect();
        assert!(headings.len() >= 5 && headings.iter().all(|line| line.starts_with("\\subsection*{\\raggedright ")), "{headings:?}");
    }
}

#[test]
fn the_table_in_latex_is_as_wide_as_the_line() {
    for text in [full_register(Lang::De, DocFormat::Tex), full_register(Lang::En, DocFormat::Tex)] {
        let open = text.lines().find(|line| line.contains("\\begin{tabular}")).unwrap();
        // every column is its share of the line less the space LaTeX puts on both of its sides, and the shares are the whole line
        let columns: Vec<&str> = open.split("p{\\dimexpr").skip(1).collect();
        assert!(
            columns.len() == 5 && columns.iter().all(|column| column.ends_with("\\linewidth-2\\tabcolsep\\relax}") || column.ends_with("\\linewidth-2\\tabcolsep\\relax}}")),
            "{open}"
        );
        let shares: f64 = columns.iter().map(|column| column.split_once("\\linewidth").unwrap().0.parse::<f64>().unwrap()).sum();
        assert!((shares - 1.0).abs() < 1e-9, "{open}");
        // it starts at the margin, and no cell is justified or keeps its first word in one piece
        assert!(open.starts_with("{\\footnotesize\\noindent\\begin{tabular}"), "{open}");
        // the table of purposes; the table of single exchanges comes after it and runs over pages
        let rows: Vec<&str> = text.split("\\end{tabular}").next().unwrap().lines().filter(|line| line.ends_with("\\tabularnewline")).collect();
        assert_eq!(rows.len(), 8, "the head and seven purposes");
        assert!(rows.iter().all(|row| row.split(" & ").count() == 5 && row.split(" & ").all(|cell| cell.starts_with("\\raggedright\\hspace{0pt}"))), "{rows:?}");
        assert!(text.contains("\\end{tabular}}\n"));
    }
    // a model's name can be broken where it has no space
    let log = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/logs/full.jsonl"))
        .unwrap()
        .replace("claude-opus-5-5", "hf.co/some_one/model:latest");
    let named = disclosure(&parse_log(&log), "thesis.md", Lang::En, DocFormat::Tex, Profile::Editor);
    assert!(named.contains("hf.co/\\allowbreak{}some\\_\\allowbreak{}one/\\allowbreak{}model:\\allowbreak{}latest"), "{named}");
}

#[test]
fn a_latex_file_says_first_which_fonts_pdflatex_needs() {
    use queskat_core::disclosure::prompts_appendix;
    for (lang, word) in [(Lang::En, "Without lmodern"), (Lang::De, "Ohne lmodern")] {
        let appendix = prompts_appendix(&full_log(), "thesis.md", lang, DocFormat::Tex, true, Profile::Editor);
        for text in [full_register(lang, DocFormat::Tex), appendix] {
            let lines: Vec<&str> = text.lines().collect();
            assert!(lines[..3].iter().all(|line| line.starts_with("% ")) && lines[3].starts_with("\\section*{"), "{:?}", &lines[..4]);
            assert!(lines[0].contains("\\usepackage[T1]{fontenc}") && lines[0].contains("\\usepackage{lmodern}") && lines[1].contains(word) && lines[2].contains("XeLaTeX"));
        }
        // the markdown file has no such note
        assert!(full_register(lang, DocFormat::Md).starts_with("# "));
    }
}

#[test]
fn a_model_on_the_authors_computer_is_named_by_its_program_not_by_its_address() {
    let log = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/logs/full.jsonl")).unwrap();
    let served_by = |provider: &str, lang: Lang| {
        let log = log.replace("\"plugin\": \"0.1.0\", \"claude_code\": \"2.1.300\"", &format!("\"editor\": \"0.1.0\", \"provider\": \"{provider}\""));
        let text = disclosure(&parse_log(&log), "thesis.md", lang, DocFormat::Md, Profile::Editor);
        let (before, after) = if lang == Lang::De { ("die Modelle stellte ", " bereit;") } else { ("the models were served by ", "; they are named") };
        let from = text.find(before).unwrap_or_else(|| panic!("{text}")) + before.len();
        text[from..from + text[from..].find(after).unwrap()].to_string()
    };
    // what the log holds for a local server, with the address it was reached at
    assert_eq!(served_by("a local model server (localhost:11434)", Lang::En), "Ollama (local)");
    assert_eq!(served_by("a local model server (127.0.0.1:11434)", Lang::De), "Ollama (lokal)");
    assert_eq!(served_by("a local model server (localhost:1234)", Lang::En), "LM Studio (local)");
    // another port, or none: local, and no address
    assert_eq!(served_by("a local model server (localhost:8080)", Lang::En), "a local model server");
    assert_eq!(served_by("a local model server (localhost)", Lang::De), "ein lokaler Modellserver");
    // every other provider stands as the log names it
    assert_eq!(served_by("OpenAI-compatible API at llm.uni-example.de", Lang::De), "OpenAI-compatible API at llm.uni-example.de");
    assert_eq!(served_by("Anthropic", Lang::En), "Anthropic");
}

/// A table as its head and its rows, cell by cell.
fn cells(text: &str) -> Vec<Vec<String>> {
    text.lines().filter(|line| line.starts_with("| ")).map(|line| line.trim_matches('|').split(" | ").map(|cell| cell.trim().to_string()).collect()).collect()
}

/// The register's table of purposes, which comes before every heading.
fn table(text: &str) -> Vec<Vec<String>> {
    cells(text.split("\n## ").next().unwrap())
}

/// The table of the exchanges one by one, under its heading.
fn singles(text: &str, heading: &str) -> Vec<Vec<String>> {
    cells(text.split_once(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("{text}")).1)
}

#[test]
fn the_editor_and_the_provider_are_said_once_before_the_table_and_its_column_names_the_model() {
    let log = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/logs/full.jsonl")).unwrap();
    let by_editor = log.replace("\"plugin\": \"0.1.0\", \"claude_code\": \"2.1.300\"", "\"editor\": \"0.1.0\", \"provider\": \"a local model server (localhost:11434)\"");
    for (lang, sentence, head) in [
        (Lang::En, "The version used was QuesKat 0.1.0, and the models were served by Ollama (local); they are named in the table.", "Model"),
        (Lang::De, "Eingesetzt wurde QuesKat 0.1.0, die Modelle stellte Ollama (lokal) bereit; sie sind in der Tabelle genannt.", "Modell"),
    ] {
        let text = disclosure(&parse_log(&by_editor), "thesis.md", lang, DocFormat::Md, Profile::Editor);
        assert_eq!(text.matches("Ollama").count(), 1, "the provider is named once:\n{text}");
        assert!(text.contains(sentence), "{text}");
        let rows = table(&text);
        assert!(rows.len() > 2, "the fixture has several rows");
        assert_eq!(rows[0][1], head);
        assert!(rows[1..].iter().all(|row| !row[1].contains("QuesKat") && !row[1].contains("Ollama")), "{rows:?}");
        assert_eq!((rows[1][1].as_str(), rows[2][1].as_str()), ("claude-opus-5-5, m", "claude-opus-5-5"));
        // the LaTeX file says the same
        let tex = disclosure(&parse_log(&by_editor), "thesis.md", lang, DocFormat::Tex, Profile::Editor);
        assert!(tex.contains(sentence) && tex.matches("Ollama").count() == 1, "{tex}");
    }

    // a log without a provider (an early version did not record it): the editor's version alone
    let without = log.replace("\"plugin\": \"0.1.0\", \"claude_code\": \"2.1.300\"", "\"editor\": \"0.1.0\"");
    assert!(
        disclosure(&parse_log(&without), "thesis.md", Lang::En, DocFormat::Md, Profile::Editor).contains("The version used was QuesKat 0.1.0; the models are named in the table.")
    );
}

#[test]
fn rows_that_went_through_different_providers_each_name_their_own() {
    let log = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/logs/full.jsonl")).unwrap();
    // every response through Anthropic, but for those of one purpose, which a local model gave
    let mut local = 0;
    let mixed: String = log
        .lines()
        .map(|line| {
            let is_first_response = line.contains("\"type\": \"response\"") && local == 0;
            local += usize::from(is_first_response);
            let provider = if is_first_response { "a local model server (localhost:11434)" } else { "Anthropic" };
            format!("{}\n", line.replace("\"plugin\": \"0.1.0\", \"claude_code\": \"2.1.300\"", &format!("\"editor\": \"0.1.0\", \"provider\": \"{provider}\"")))
        })
        .collect();
    let text = disclosure(&parse_log(&mixed), "thesis.md", Lang::En, DocFormat::Md, Profile::Editor);
    assert!(text.contains("The models and who served them are named in the table."), "{text}");
    let rows = table(&text);
    assert_eq!(rows[0][1], "Tool / model");
    assert!(rows[1..].iter().all(|row| row[1].starts_with("QuesKat 0.1.0; ")), "{rows:?}");
    assert!(rows[1..].iter().any(|row| row[1].contains("Ollama (local)")) && rows[1..].iter().any(|row| row[1] == "QuesKat 0.1.0; Anthropic (claude-opus-5-5)"), "{rows:?}");
}

#[test]
fn a_hint_of_the_live_review_is_open_in_the_editors_register_until_the_author_classifies_it() {
    let prompt = |id: &str| {
        format!(
            r#"{{"type": "prompt", "id": "{id}", "ts": "2026-11-23T10:00:00.000Z", "session": "s", "paper": "thesis.md", "category": "language", "origin": "watch", "text": "Live review (grammar-guy) of thesis.md l.5–5"}}"#
        )
    };
    let response = |id: &str, answer: &str| {
        format!(
            r#"{{"type": "response", "ref": "{id}", "ts": "2026-11-23T10:00:01.000Z", "model": "m", "editor": "0.2.0", "provider": "Anthropic", "personas": ["grammar-guy"], "answer": "{answer}"}}"#
        )
    };
    let log = [
        prompt("w1"),
        response("w1", "grammar-guy l.5: a comma is missing"),
        prompt("w2"),
        response("w2", "grammar-guy l.7: two claims"),
        prompt("w3"),
        response("w3", "(no hints)"),
    ]
    .join("\n");
    let row = |log: &str, profile: Profile| {
        let text = disclosure(&parse_log(log), "thesis.md", Lang::En, DocFormat::Md, profile);
        text.lines().find(|line| line.contains("Live review")).unwrap_or_else(|| panic!("{text}")).to_string()
    };
    assert_eq!(parse_log(&log).len(), 6);
    // two hints wait for the author; the review that found nothing has nothing to classify
    assert!(row(&log, Profile::Editor).contains("not annotated: 2"), "{}", row(&log, Profile::Editor));
    let noted = format!("{log}\n{}", r#"{"type": "annotation", "ref": "w1", "ts": "2026-11-23T10:05:00.000Z", "use": "adopted"}"#);
    let after = row(&noted, Profile::Editor);
    assert!(after.contains("adopted: 1") && after.contains("not annotated: 1"), "{after}");
    // the plugin's register is as it was: such entries need no classification there
    assert!(row(&log, Profile::Plugin).contains("hints only, no classification required"), "{}", row(&log, Profile::Plugin));
}

fn written() -> Written<'static> {
    Written::default()
}

#[test]
fn the_register_says_for_each_purpose_and_each_exchange_which_part_of_the_text_it_was_about_where_the_log_says_it() {
    let english = register(&full_log(), "thesis.md", Lang::En, DocFormat::Md, &written());
    // by purpose: the chapters the author named, the lines of a live review, the whole document for the check of the plan
    let purposes = table(&english);
    assert_eq!(purposes[0][4], "Part of the text");
    let part_of = |purpose: &str| purposes.iter().find(|row| row[0].starts_with(purpose)).unwrap_or_else(|| panic!("{purposes:?}"))[4].clone();
    assert_eq!(part_of("Structure and argumentation feedback"), "Methods; Discussion");
    assert_eq!(part_of("Live review while writing"), "lines 1–3");
    assert_eq!(part_of("Check of the planned points"), "the whole document");
    // a question the author typed names no part, and the editor does not guess one
    assert_eq!(part_of("Grammar, spelling"), "not recorded");

    // one by one: date, model, what was asked, the part, and what the author did with the answer
    let rows = singles(&english, "The exchanges one by one");
    assert_eq!(rows[0], ["Date", "Model", "Request", "Part of the text", "Use"]);
    assert!(
        rows.contains(&["2026-10-03", "haiku", "Live review (grammar-guy) of main.tex l.1–3", "lines 1–3", "hints only, no classification required"].map(String::from).to_vec()),
        "{rows:?}"
    );
    assert!(rows.contains(&["2026-10-02", "claude-opus-5-5", "Korrigiere Rechtschreibung", "not recorded", "not annotated"].map(String::from).to_vec()), "{rows:?}");
    assert!(rows.contains(&["2026-10-07", "claude-opus-5-5", "Check the outline", "Discussion", "adopted"].map(String::from).to_vec()), "{rows:?}");
    // a turn that only launched a reviewer is no exchange of its own: its report is
    assert_eq!(rows.len() - 1, queskat_core::disclosure::turns(&full_log()).iter().filter(|turn| !turn.is_launch).count());
    assert!(english.contains("A question the author typed names none, and the editor does not guess."));

    let german = register(&full_log(), "thesis.md", Lang::De, DocFormat::Md, &written());
    assert_eq!(table(&german)[0][4], "Textteil");
    let rows = singles(&german, "Die Anfragen im Einzelnen");
    assert_eq!(rows[0], ["Datum", "Modell", "Anfrage", "Textteil", "Verwendung"]);
    assert!(
        rows.iter().any(|row| row[3] == "Zeilen 1–3") && rows.iter().any(|row| row[3] == "das ganze Dokument") && rows.iter().any(|row| row[3] == "nicht festgehalten"),
        "{rows:?}"
    );

    // the plugin's register keeps its chapters and has no such table: its form is frozen
    let plugin = disclosure(&full_log(), "thesis.md", Lang::En, DocFormat::Md, Profile::Plugin);
    assert!(plugin.contains("| Chapters |") && !plugin.contains("The exchanges one by one") && !plugin.contains("not recorded"), "{plugin}");
}

/// A log of the editor: a review of two sections with a reply, a typed question, and text of an answer found in the document.
fn editors_log() -> Vec<LogEntry> {
    parse_log(
        r#"{"type":"prompt","id":"r1","ts":"2026-11-02T09:00:00Z","paper":"method.md","category":"methods","agent":"methodologist","text":"Review this part.","part":{"ranges":[[12,40]],"sections":["Method"],"alone":false}}
{"type":"response","ref":"r1","ts":"2026-11-02T09:00:09Z","model":"m-large","editor":"0.3.4","provider":"Anthropic","answer":"Two remarks."}
{"type":"prompt","id":"r2","ts":"2026-11-02T09:05:00Z","paper":"method.md","category":"methods","replyTo":"r1","text":"What do you mean by the second?"}
{"type":"response","ref":"r2","ts":"2026-11-02T09:05:04Z","model":"m-large","editor":"0.3.4","provider":"Anthropic","answer":"The sample."}
{"type":"annotation","ref":"r1","ts":"2026-11-02T09:10:00Z","use":"adapted"}
{"type":"prompt","id":"q1","ts":"2026-11-03T09:00:00Z","paper":"intro.md","category":"language","text":"Is this sentence correct? A | B"}
{"type":"response","ref":"q1","ts":"2026-11-03T09:00:03Z","model":"m-large","editor":"0.3.4","provider":"Anthropic","answer":"Walking breaks restore attention in office work."}
{"type":"ai_text","id":"t1","ts":"2026-11-03T09:02:00Z","paper":"intro.md","ref":"q1","source":"paste","match":"exact","kind":"text","words":7,"share":1.0,"excerpt":"Walking breaks restore attention in office work.","hash":"x","line":42}
{"type":"prompt","id":"f1","ts":"2026-11-04T09:00:00Z","paper":"intro.md","category":"feedback","command":"feedback","text":"Feedback on the whole document."}
{"type":"response","ref":"f1","ts":"2026-11-04T09:00:03Z","model":"m-large","editor":"0.3.4","provider":"Anthropic","answer":"Fine."}
"#,
    )
}

#[test]
fn the_part_is_the_one_a_review_was_asked_of_the_line_ai_text_was_found_at_and_in_a_project_the_file() {
    let entries = editors_log();
    let text = register(&entries, "thesis.md", Lang::En, DocFormat::Md, &written());
    let rows = singles(&text, "The exchanges one by one");
    let part_of = |asked: &str| rows.iter().find(|row| row[2].starts_with(asked)).unwrap_or_else(|| panic!("{rows:?}"))[3].clone();
    assert_eq!(part_of("Review this part."), "lines 12–40 (Method)");
    assert_eq!(part_of("What do you mean"), "lines 12–40 (Method)", "a reply is about what its conversation began with");
    assert_eq!(part_of("Is this sentence correct?"), "line 42 (AI text taken over)");
    assert_eq!(part_of("Feedback on the whole document."), "the whole document");
    // a bar in a question does not break the table's row
    assert!(text.contains("Is this sentence correct? A \\| B |"), "{text}");

    // the log of a whole project: every file has its own log, so the file is known for every exchange
    let of_project = register(&entries, "book", Lang::De, DocFormat::Md, &Written { of_project: true, ..Default::default() });
    let rows = singles(&of_project, "Die Anfragen im Einzelnen");
    let parts: Vec<&str> = rows[1..].iter().map(|row| row[3].as_str()).collect();
    assert_eq!(parts, ["method.md: Zeilen 12–40 (Method)", "method.md: Zeilen 12–40 (Method)", "intro.md: Zeile 42 (übernommener KI-Text)", "intro.md: das ganze Dokument"]);
}

#[test]
fn the_exchanges_one_by_one_are_a_table_over_pages_in_latex() {
    for (lang, needs) in [(Lang::En, "% This table needs \\usepackage{longtable} in the preamble."), (Lang::De, "% Diese Tabelle braucht \\usepackage{longtable} in der Präambel.")]
    {
        let text = register(&editors_log(), "thesis.md", lang, DocFormat::Tex, &written());
        let table = text.split_once("\\begin{longtable}").unwrap_or_else(|| panic!("{text}")).1.split_once("\\end{longtable}}").unwrap().0;
        assert!(text.contains(needs), "{text}");
        let open = table.lines().next().unwrap();
        let shares: f64 = open.split("p{\\dimexpr").skip(1).map(|column| column.split_once("\\linewidth").unwrap().0.parse::<f64>().unwrap()).sum();
        assert!((shares - 1.0).abs() < 1e-9, "{open}");
        // the head is repeated on every page, and each of the four exchanges is a row of five ragged cells
        assert!(table.contains("\\endhead"));
        let rows: Vec<&str> = table.lines().filter(|line| line.ends_with("\\tabularnewline")).collect();
        assert_eq!(rows.len(), 5);
        assert!(rows.iter().all(|row| row.split(" & ").count() == 5 && row.split(" & ").all(|cell| cell.starts_with("\\raggedright\\hspace{0pt}"))), "{rows:?}");
    }
}

const STATED: &str = r#"{"type":"external","id":"e1","ts":"2026-11-05T10:00:00Z","tool":"ChatGPT","model":"GPT-5","date":"2026-10-20","purpose":"Ideas for the title","checked":"Compared with the literature","attachments":[{"file":"chat-1.json","kind":"chat","bytes":10,"sha256":"abcdefabcdefabcdef","turns":2,"title":"Titles","from":"chatgpt"}]}
{"type":"annotation","ref":"external:chat-1.json","ts":"2026-11-05T10:05:00Z","use":"rejected"}
{"type":"external","id":"e2","ts":"2026-11-05T11:00:00Z","tool":"DeepL Write","date":"October 2026","purpose":"Checked the abstract's English"}
"#;

fn with_outside_use() -> Vec<LogEntry> {
    let mut entries = editors_log();
    entries.extend(parse_log(STATED));
    entries
}

#[test]
fn ai_use_outside_the_editor_stands_in_the_same_overview_with_the_exchanges_of_the_kept_chats() {
    use queskat_core::chats::{Chat, ChatTurn};
    let entries = with_outside_use();
    let kept = |_: &queskat_core::types::Attachment| {
        Kept::Chat(Chat {
            date: "2026-10-20".into(),
            turns: vec![
                ChatTurn { at: "2026-10-20T08:00:00Z".into(), prompt: "Give me five titles".into(), answer: "…".into(), left_out: 0 },
                ChatTurn { at: String::new(), prompt: "Shorter ones".into(), answer: "…".into(), left_out: 0 },
            ],
            ..Default::default()
        })
    };
    let text = register(&entries, "thesis.md", Lang::En, DocFormat::Md, &Written { kept: Some(&kept), ..Default::default() });
    // by purpose: a row for each statement, after the editor's own, and the column names tools as well as models
    let purposes = table(&text);
    assert_eq!(purposes[0][1], "Tool / model");
    assert!(
        purposes
            .contains(&["Outside the editor: Ideas for the title", "ChatGPT (GPT-5)", "2 kept exchanges, 2026-10-20", "rejected: 1", "not recorded"].map(String::from).to_vec()),
        "{purposes:?}"
    );
    assert!(
        purposes.contains(
            &["Outside the editor: Checked the abstract's English", "DeepL Write", "as stated by the author, October 2026", "–", "not recorded"].map(String::from).to_vec()
        ),
        "{purposes:?}"
    );

    // one by one: the exchanges of the kept chat on their day, before the editor's later ones, each with what the author did with the chat
    let rows = singles(&text, "The exchanges one by one");
    assert_eq!(rows[1], ["2026-10-20", "ChatGPT (GPT-5)", "Give me five titles", "not recorded", "rejected"]);
    assert_eq!(rows[2], ["2026-10-20", "ChatGPT (GPT-5)", "Shorter ones", "not recorded", "rejected"]);
    assert_eq!(rows[3][0], "2026-11-02");
    // a statement without a chat is one line, and what has no day comes last
    assert_eq!(rows.last().unwrap(), &["October 2026", "DeepL Write", "Stated: Checked the abstract's English", "not recorded", "–"]);
    assert!(text.contains("the editor did not see them, and a kept chat is classified as one whole."));

    // without the kept file at hand, a chat is one line that names it
    let unread = register(&entries, "thesis.md", Lang::De, DocFormat::Md, &written());
    let rows = singles(&unread, "Die Anfragen im Einzelnen");
    assert!(rows.iter().any(|row| row[1] == "ChatGPT (GPT-5)" && row[2].starts_with("Chat „Titles“ (ChatGPT") && row[4] == "verworfen"), "{rows:?}");
    assert!(table(&unread).iter().any(|row| row[0] == "Außerhalb des Editors: Ideas for the title" && row[2] == "2 abgelegte Wechsel, 2026-10-20"), "{unread}");
}

#[test]
fn the_short_form_is_a_statement_of_a_few_sentences_from_the_same_log() {
    let entries = with_outside_use();
    let english = statement(&entries, "thesis.md", Lang::En, DocFormat::Md, &Written { document: Some("Nothing of it."), ..Default::default() });
    assert!(english.starts_with("# Statement on the use of AI\n\nFor “thesis.md”, generative AI (m-large, served by Anthropic) was used through QuesKat 0.3.4 in an assisting role only, from 2026-11-02 to 2026-11-04."), "{english}");
    // what it was used for, with the number of requests
    assert!(
        english.contains(
            "Purposes, with the number of requests: Methods and statistics feedback (2); Grammar, spelling and punctuation corrections (1); Feedback and critique of own text (1)."
        ),
        "{english}"
    );
    // what of the AI's wording is in the text, how the answers were checked, and the use outside the editor
    assert!(
        english.contains("It found 1 passage in the AI's wording and 0 language corrections taken over; still in the text: 0. They are listed one by one in the AI register."),
        "{english}"
    );
    assert!(english.contains("What became of the AI's answers, as the author recorded it: not annotated: 3, adapted: 1."), "{english}");
    assert!(english.contains("Outside the editor, by the author's own statement, which the editor cannot see: ChatGPT (GPT-5), 2026-10-20: Ideas for the title. Checked by: Compared with the literature. DeepL Write, October 2026: Checked the abstract's English."), "{english}");
    assert!(english.trim_end().ends_with("*The author bears full responsibility for content, sources and wording. Adapt this statement to the journal's rules.*"));
    // no table and no list: a journal asks for a paragraph
    assert!(!english.contains('|') && !english.contains("\n- ") && english.lines().count() < 14, "{english}");

    let german = statement(&entries, "thesis.md", Lang::De, DocFormat::Tex, &written());
    assert!(german.contains("\\section*{Erklärung zur KI-Nutzung}") && german.contains("ausschließlich assistierend eingesetzt, vom 2026-11-02 bis 2026-11-04."), "{german}");
    assert!(german.contains("Gefunden wurden 1 von der KI formulierte Textstelle und 0 übernommene Sprachkorrekturen. Sie sind im KI-Verzeichnis einzeln aufgeführt."), "{german}");
    assert!(german.starts_with("% Mit pdfLaTeX"), "{german}");

    // a log without any AI use says so, and a change to the manuscript during a tool call is named however short the form
    assert!(statement(&[], "thesis.md", Lang::En, DocFormat::Md, &written()).contains("For “thesis.md”, no generative AI was used through QuesKat."));
    let changed = parse_log(r#"{"type":"guard","ts":"2026-11-06T10:00:00Z","tool":"write_note","files":["thesis.md"]}"#);
    assert!(statement(&changed, "thesis.md", Lang::En, DocFormat::Md, &written())
        .contains("Changes to the manuscript detected during AI tool calls: 1; they too are in the AI register."));
}
