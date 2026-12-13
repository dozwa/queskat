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
