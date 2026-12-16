//! The real disk as the core's host: what a file of the editor's own is after it was written.

use queskat_core::host::{DiskHost, Host};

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
