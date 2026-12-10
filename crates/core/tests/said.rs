//! The reports the editor makes by name (`queskat_core::said`), and the list of them the window's languages are held to.

use queskat_core::said;
use queskat_core::said::{Part, Said};
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[test]
fn a_report_says_its_sentence_in_english_and_carries_its_name_and_values() {
    let report = said!("export.name-needs-ending", "The export needs a file name that ends in .{ending}.", ending = "pdf");
    assert_eq!(report.to_string(), "The export needs a file name that ends in .pdf.");
    assert_eq!(report.name, "export.name-needs-ending");
    assert_eq!(report.values["ending"], Part::Text("pdf".into()));
    // what the window receives
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        serde_json::json!({ "name": "export.name-needs-ending", "values": { "ending": "pdf" }, "english": "The export needs a file name that ends in .pdf." })
    );
}

#[test]
fn a_report_inside_a_report_keeps_its_name_and_a_plain_text_inside_one_is_just_text() {
    let reason = said!("files.too-large", "{file} is larger than the editor reads.", file = "notes.txt");
    let outer = said!("test.not-kept", "Nothing was kept: {why}", why = &reason);
    assert_eq!(outer.to_string(), "Nothing was kept: notes.txt is larger than the editor reads.");
    assert_eq!(outer.values["why"], Part::Said(Box::new(reason)));

    let system = Said::from(std::io::Error::other("disk full").to_string());
    let outer = said!("test.not-kept", "Nothing was kept: {why}", why = system);
    assert_eq!(outer.values["why"], Part::Text("disk full".into()));
}

#[test]
fn a_plain_text_and_a_report_turn_into_each_other_so_old_and_new_functions_call_each_other() {
    fn old() -> Result<(), String> {
        Err("The disk is full.".into())
    }
    fn new() -> Result<(), Said> {
        old()?;
        Ok(())
    }
    fn old_again() -> Result<(), String> {
        Err(said!("test.named", "Named, with {number}.", number = 3_usize))?;
        Ok(())
    }
    assert_eq!(new().unwrap_err(), Said { name: String::new(), values: BTreeMap::new(), english: "The disk is full.".into() });
    assert_eq!(old_again().unwrap_err(), "Named, with 3.");
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() && !matches!(name.as_str(), "target" | "node_modules" | "tools" | "gen") {
            rust_files(&path, found);
        } else if name.ends_with(".rs") {
            found.push(path);
        }
    }
}

/// Every report made by name in the editor's own code (not in tests): its name and its English sentence.
fn reports_in_the_code() -> BTreeMap<String, String> {
    let made = Regex::new(r#"said!\(\s*"([^"]+)",\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    let mut files = Vec::new();
    for part in ["crates", "src-tauri/src", "suites/src"] {
        rust_files(&workspace().join(part), &mut files);
    }
    files.sort();
    let mut found = BTreeMap::new();
    for file in files.iter().filter(|file| !file.components().any(|part| part.as_os_str() == "tests") && !file.ends_with("core/src/said.rs")) {
        let code = std::fs::read_to_string(file).unwrap();
        for report in made.captures_iter(&code) {
            let sentence = report[2].replace("\\\"", "\"").replace("\\n", "\n").replace("\\\\", "\\");
            if let Some(other) = found.insert(report[1].to_string(), sentence.clone()) {
                assert_eq!(other, sentence, "the name {} stands for two sentences; a name is one report", &report[1]);
            }
        }
    }
    found
}

/// `fixtures/said.json` is what the window's languages are checked against (`ui/src/said.test.ts`), so it has to be
/// what the code says. After adding or changing a report: `UPDATE_SAID=1 cargo test -p queskat-core --test said`.
#[test]
fn the_list_of_reports_is_what_the_code_makes() {
    let found = reports_in_the_code();
    let name = Regex::new(r"^[a-z]+(-[a-z]+)*\.[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
    let value = Regex::new(r"\{([^{}]*)\}").unwrap();
    let value_name = Regex::new("^[a-z][a-z_]*$").unwrap();
    for (report, sentence) in &found {
        assert!(name.is_match(report), "{report}: a name is its part of the editor, a dot, and what it says, in small letters with dashes");
        for place in value.captures_iter(sentence) {
            assert!(value_name.is_match(&place[1]), "{report}: {{{}}} is no name of a value", &place[1]);
        }
    }
    let file = workspace().join("fixtures/said.json");
    let listed = serde_json::to_string_pretty(&found).unwrap() + "\n";
    if std::env::var("UPDATE_SAID").is_ok() {
        std::fs::write(&file, &listed).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&file).unwrap_or_default(),
        listed,
        "fixtures/said.json is not what the code makes: run UPDATE_SAID=1 cargo test -p queskat-core --test said"
    );
}
