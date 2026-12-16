//! The log's files when something other than the editor wrote to them during a turn.

use queskat_core::host::{Host, MemoryHost};
use queskat_core::log::Log;
use queskat_core::types::{LogEntry, RestoreEntry};
use std::sync::Arc;

fn entry(id: &str) -> LogEntry {
    LogEntry::Restore(RestoreEntry { id: id.into(), ts: "2026-11-23T10:00:00.000Z".into(), ..Default::default() })
}

#[test]
fn a_rewritten_log_file_goes_back_with_what_the_editor_itself_added_since() {
    let host = Arc::new(MemoryHost::default());
    host.set_now("2026-11-23T10:00:00.000Z");
    let log = Log::new(host.clone(), "doc/ai-log", "doc/log-rewrites");
    log.append(&entry("earlier")).unwrap();
    let before = log.snapshot().unwrap();

    // the turn's own question, then a program of the backend's that writes the file anew, then a refusal the editor logs
    log.append(&entry("question")).unwrap();
    host.write("doc/ai-log/2026-11.jsonl", "{}\n").unwrap();
    log.append(&entry("refusal")).unwrap();

    let restored = log.restore(&before, &log.snapshot().unwrap()).unwrap();
    assert_eq!(restored, ["2026-11.jsonl"]);
    let ids: Vec<String> = log.read_all().unwrap().iter().map(|e| if let LogEntry::Restore(r) = e { r.id.clone() } else { String::new() }).collect();
    assert_eq!(ids, ["earlier", "question", "refusal"], "nothing of the editor's own is lost");
    assert!(host.files().keys().any(|path| path.starts_with("doc/log-rewrites/") && path.ends_with("2026-11.jsonl")), "what the file had become is kept");

    // a log nobody else touched is left alone
    let before = log.snapshot().unwrap();
    log.append(&entry("next")).unwrap();
    assert!(log.restore(&before, &log.snapshot().unwrap()).unwrap().is_empty());
}

#[test]
fn a_month_file_the_editor_began_itself_is_no_stray_when_the_turn_ends_in_the_next_month() {
    let host = Arc::new(MemoryHost::default());
    host.set_now("2026-11-30T23:59:59.000Z");
    let log = Log::new(host.clone(), "doc/ai-log", "doc/log-rewrites");
    let before = log.snapshot().unwrap();
    log.append(&entry("question")).unwrap();
    host.set_now("2026-12-01T00:00:05.000Z");
    host.write("doc/ai-log/planted.jsonl", "{}\n").unwrap();

    assert_eq!(log.restore(&before, &log.snapshot().unwrap()).unwrap(), ["planted.jsonl"]);
    assert_eq!(log.read_all().unwrap().len(), 1, "the question stays; the file someone else put there is gone");
}
