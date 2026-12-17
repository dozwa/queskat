//! The real disk as the core's host: what a file of the editor's own is after it was written.

use queskat_core::host::{DiskHost, Host};
use queskat_core::log::Log;
use queskat_core::types::{LogEntry, RestoreEntry};
use std::sync::Arc;

fn folder(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("queskat-host-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn a_file_written_whole_takes_the_place_of_the_one_before_and_nothing_else_is_left_beside_it() {
    let folder = folder("whole");
    let file = folder.join("deep/settings.json").to_string_lossy().into_owned();
    DiskHost.write_whole(&file, "{\"a\": 1}\n").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{\"a\": 1}\n");
    DiskHost.write_whole(&file, "{}\n").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{}\n");
    assert_eq!(names(&folder.join("deep")), ["settings.json"]);
    let _ = std::fs::remove_dir_all(&folder);
}

#[cfg(unix)]
#[test]
fn a_file_written_whole_keeps_who_may_read_it_and_a_link_to_it_stays_a_link() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("kept");
    let file = folder.join("state.json");
    std::fs::write(&file, "before").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    let link = folder.join("link.json");
    std::os::unix::fs::symlink(&file, &link).unwrap();

    DiskHost.write_whole(&link.to_string_lossy(), "after").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "after");
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(names(&folder), ["link.json", "state.json"]);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_log_file_that_was_cut_inside_a_character_is_read_without_that_line_and_written_on() {
    let folder = folder("cut");
    let dir = folder.join("ai-log").to_string_lossy().into_owned();
    let log = Log::new(Arc::new(DiskHost), dir.clone(), folder.join("rewrites").to_string_lossy().into_owned());
    let entry = |id: &str| LogEntry::Restore(RestoreEntry { id: id.into(), ts: DiskHost.now(), ..Default::default() });
    log.append(&entry("first")).unwrap();
    // the editor stopped in the middle of the next line, inside the two bytes of an "ü"
    let month = folder.join("ai-log").join(&names(&folder.join("ai-log"))[0]);
    let mut bytes = std::fs::read(&month).unwrap();
    bytes.extend_from_slice(b"{\"type\":\"prompt\",\"text\":\"f\xc3");
    std::fs::write(&month, bytes).unwrap();
    assert!(std::fs::read_to_string(&month).is_err(), "the file is no text any more");

    assert_eq!(log.read_all().unwrap().len(), 1);
    log.append(&entry("second")).unwrap();
    assert_eq!(log.read_all().unwrap().len(), 2);
    assert!(log.snapshot().unwrap().values().next().unwrap().contains("first"));
    let _ = std::fs::remove_dir_all(&folder);
}
