//! Text typed since the last save is kept aside while it is unsaved, and offered when the
//! document is opened after the editor stopped without asking.

use queskat_app::{unsaved, Session};
use queskat_core::host::{Host, MemoryHost};
use std::sync::Arc;

const DOCUMENT: &str = "/work/thesis.md";
const PROJECTS: &str = "/config/projects";
const TEXT: &str = "# Walking breaks\n\nWe recruited 48 subjects from two offices.\n";
const TYPED: &str = "# Walking breaks\n\nWe recruited 48 subjects from two offices.\n\nThey walked for five minutes in every hour.\n";

mod memory;
use memory::Memory;

fn written() -> Arc<Memory> {
    let host = Arc::new(Memory(MemoryHost::default()));
    host.write(DOCUMENT, TEXT).unwrap();
    host
}

fn copies(host: &MemoryHost) -> Vec<String> {
    host.files().keys().filter(|path| path.ends_with("/unsaved.txt")).cloned().collect()
}

#[test]
fn what_was_typed_and_not_saved_is_offered_when_the_document_is_opened_after_the_editor_stopped() {
    let host = written();
    let (session, opened) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    assert_eq!(opened.unsaved, None);
    session.keep_unsaved(TYPED).unwrap();
    // in the editor's own folder, and nothing beside the document: the author did not save
    assert!(copies(&host).iter().all(|path| path.starts_with(PROJECTS)) && copies(&host).len() == 1, "{:?}", copies(&host));
    assert_eq!(host.read(DOCUMENT).unwrap(), TEXT);
    // the editor stops here without a word: the session is gone, the copy is not
    drop(session);

    let (session, opened) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    assert_eq!((opened.text.as_str(), opened.unsaved.as_deref()), (TEXT, Some(TYPED)));
    // it is offered until the author has chosen, also after a second stop
    let (_, again) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    assert_eq!(again.unsaved.as_deref(), Some(TYPED));
    // the author drops it
    session.drop_unsaved();
    assert_eq!(Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap().1.unsaved, None);
}

#[test]
fn a_save_and_taking_the_files_text_leave_no_copy_behind() {
    let host = written();
    let (session, _) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    session.keep_unsaved(TYPED).unwrap();
    session.save(TYPED).unwrap();
    assert_eq!(copies(&host), Vec::<String>::new());

    // typed on, and back to what is saved: there is nothing to keep
    session.keep_unsaved("more\n").unwrap();
    session.keep_unsaved(TYPED).unwrap();
    assert_eq!(copies(&host), Vec::<String>::new());

    // another program writes the file, and the author takes its text
    session.keep_unsaved("mine\n").unwrap();
    host.write(DOCUMENT, "theirs\n").unwrap();
    session.reload(Some("mine\n")).unwrap();
    assert_eq!(copies(&host), Vec::<String>::new());
}

#[test]
fn a_copy_that_says_what_the_file_says_is_not_offered_and_without_a_folder_of_its_own_the_editor_keeps_none() {
    let host = written();
    let (session, _) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    session.keep_unsaved(TYPED).unwrap();
    // saved by other means in the meantime: a sync brought the same text
    host.write(DOCUMENT, TYPED).unwrap();
    assert_eq!(Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap().1.unsaved, None);
    assert_eq!(copies(&host), Vec::<String>::new());

    let (session, _) = Session::open(host.clone(), DOCUMENT).unwrap();
    session.keep_unsaved("typed\n").unwrap();
    assert_eq!(host.files().keys().filter(|path| path.contains("unsaved")).count(), 0);
}

#[test]
fn going_to_another_document_leaves_no_copy_of_the_one_left_but_a_copy_on_offer_waits() {
    let host = written();
    const OTHER: &str = "/work/notes.md";
    host.write(OTHER, "notes\n").unwrap();
    let open = |path: &str| Session::open_in(host.clone(), path, Some(PROJECTS)).unwrap();

    // typed, and then on to another document: the window asked before, so the changes are given up
    let (thesis, _) = open(DOCUMENT);
    thesis.keep_unsaved(TYPED).unwrap();
    let (notes, mut opened) = open(OTHER);
    unsaved::hand_over(Some(&thesis), &notes, &mut opened);
    assert_eq!(copies(&host), Vec::<String>::new());

    // opened anew over itself, as when the window alone stopped and was loaded again: the copy is offered
    let (thesis, _) = open(DOCUMENT);
    thesis.keep_unsaved(TYPED).unwrap();
    let (anew, mut opened) = open(DOCUMENT);
    unsaved::hand_over(Some(&thesis), &anew, &mut opened);
    assert_eq!((opened.unsaved.as_deref(), copies(&host).len()), (Some(TYPED), 1));
    anew.drop_unsaved();

    // a copy from before a stop, and the author goes on to another document without choosing: it waits
    anew.keep_unsaved(TYPED).unwrap();
    let (offered, opened) = open(DOCUMENT);
    assert_eq!(opened.unsaved.as_deref(), Some(TYPED));
    let (notes, mut there) = open(OTHER);
    unsaved::hand_over(Some(&offered), &notes, &mut there);
    assert_eq!(open(DOCUMENT).1.unsaved.as_deref(), Some(TYPED));

    // a move takes the text along and leaves no copy to travel with the settings
    let (thesis, _) = open(DOCUMENT);
    thesis.drop_unsaved();
    thesis.keep_unsaved(TYPED).unwrap();
    thesis.move_document("/work/moved.md", TYPED).unwrap();
    assert_eq!((copies(&host), open("/work/moved.md").1.unsaved), (Vec::new(), None));
}

/// A disk on which the writing of the document stops halfway, once the test says so: the file is left cut short.
struct Stopping(Memory, std::sync::atomic::AtomicBool);

impl Host for Stopping {
    fn read(&self, path: &str) -> std::io::Result<String> {
        self.0.read(path)
    }
    fn write(&self, path: &str, text: &str) -> std::io::Result<()> {
        // on Windows the editor names the document with backslashes
        if path.replace('\\', "/") == DOCUMENT && self.1.load(std::sync::atomic::Ordering::Relaxed) {
            self.0.write(path, &text[..text.len() / 2])?;
            return Err(std::io::Error::other("the power went"));
        }
        self.0.write(path, text)
    }
    fn append(&self, path: &str, text: &str) -> std::io::Result<()> {
        self.0.append(path, text)
    }
    fn remove(&self, path: &str) -> std::io::Result<()> {
        self.0.remove(path)
    }
    fn exists(&self, path: &str) -> bool {
        self.0.exists(path)
    }
    fn list(&self, path: &str) -> std::io::Result<Vec<String>> {
        self.0.list(path)
    }
    fn folders(&self, path: &str) -> std::io::Result<Vec<String>> {
        self.0.folders(path)
    }
    fn rename(&self, from: &str, to: &str) -> std::io::Result<()> {
        self.0.rename(from, to)
    }
    fn now(&self) -> String {
        self.0.now()
    }
    fn new_id(&self) -> String {
        self.0.new_id()
    }
}

#[test]
fn a_save_that_is_stopped_while_the_file_is_written_costs_no_text_the_whole_of_it_is_offered_at_the_next_opening() {
    let host = Arc::new(Stopping(Memory(MemoryHost::default()), false.into()));
    host.write(DOCUMENT, TEXT).unwrap();
    let (session, _) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    // the window had not handed the text over yet: the save itself is all that knows it
    host.1.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(session.save_checked(TYPED).is_err());
    assert_eq!(host.read(DOCUMENT).unwrap(), &TYPED[..TYPED.len() / 2], "the file was cut short");

    host.1.store(false, std::sync::atomic::Ordering::Relaxed);
    let (again, opened) = Session::open_in(host.clone(), DOCUMENT, Some(PROJECTS)).unwrap();
    assert_eq!(opened.unsaved.as_deref(), Some(TYPED));
    // and a save that goes through leaves no copy behind, as ever
    again.save_checked(TYPED).unwrap();
    assert_eq!(copies(&host.0), Vec::<String>::new());
}

#[test]
fn unsaved_text_is_found_and_saved_as_a_file_of_its_own_when_its_document_cannot_be_opened() {
    use queskat_core::host::DiskHost;
    let folder = std::env::temp_dir().join(format!("queskat-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let at = |name: &str| folder.join(name).to_string_lossy().into_owned();
    let (document, projects, target) = (at("thesis.md"), at("projects"), at("thesis-unsaved.md"));
    std::fs::write(&document, TEXT).unwrap();
    assert_eq!(unsaved::kept_for(&DiskHost, &document, &projects), None);
    assert_eq!(unsaved::save_kept_as(&DiskHost, &document, &projects, &target).unwrap_err().name, "unsaved.none-kept");
    let (session, _) = Session::open_in(Arc::new(DiskHost), &document, Some(&projects)).unwrap();
    session.keep_unsaved(TYPED).unwrap();
    drop(session);

    let open = || Session::open_in(Arc::new(DiskHost), &document, Some(&projects)).map(|(_, opened)| opened);
    // written in another encoding by another program, then gone
    std::fs::write(&document, b"caf\xe9\n").unwrap();
    assert_eq!(open().unwrap_err().name, "document.not-utf8");
    assert_eq!(unsaved::kept_for(&DiskHost, &document, &projects).as_deref(), Some(TYPED));
    // the file that could not be read is not written over
    assert_eq!(unsaved::save_kept_as(&DiskHost, &document, &projects, &document).unwrap_err().name, "unsaved.needs-other-file");
    assert_eq!(std::fs::read(&document).unwrap(), b"caf\xe9\n");
    std::fs::remove_file(&document).unwrap();
    assert!(open().is_err());

    unsaved::save_kept_as(&DiskHost, &document, &projects, &target).unwrap();
    let (_, opened) = Session::open_in(Arc::new(DiskHost), &target, Some(&projects)).unwrap();
    assert_eq!((opened.text.as_str(), opened.unsaved), (TYPED, None));
    // and when the document is there again, the copy is offered as ever
    std::fs::write(&document, TEXT).unwrap();
    assert_eq!(open().unwrap().unsaved.as_deref(), Some(TYPED));
    let _ = std::fs::remove_dir_all(&folder);
}
