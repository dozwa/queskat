//! What the author typed and did not save, kept aside so that a crash, a power cut or a forced
//! quit does not cost it. The window hands the text over every few seconds while it holds unsaved
//! changes; a save, or giving the changes up knowingly, removes the copy. When a document is
//! opened and a copy is still there, the editor stopped without asking: the copy is offered.
//!
//! The copy lies in the editor's own folder for the document, never beside the document: the
//! author did not save, so nothing of it belongs into a synced folder or a repository. It is
//! manuscript text and goes nowhere else: not into the technical log, not into any request.

use crate::project_files::native;
use crate::{Opened, Session};
use queskat_core::host::Host;
use queskat_core::said;
use queskat_core::said::Said;
use queskat_core::sidecar::Sidecar;
use std::sync::atomic::Ordering;

/// Where a document's unsaved text is kept; nowhere when the editor has no folder of its own for it.
pub(crate) fn file(sidecar: &Sidecar) -> Option<String> {
    sidecar.project.as_ref().map(|folder| format!("{folder}/unsaved.txt"))
}

/// The unsaved text left behind for a document that is being opened with `text`. A copy that says
/// nothing the file does not say is removed.
pub(crate) fn left(host: &dyn Host, sidecar: &Sidecar, text: &str) -> Option<String> {
    let file = file(sidecar)?;
    let kept = host.read(&file).ok()?;
    if kept == text {
        let _ = host.remove(&file);
        return None;
    }
    Some(kept)
}

/// The unsaved text kept for a document that could not be opened: the file is gone, cannot be read
/// or is not UTF-8 any more. Found by where the document lay, without reading it.
pub fn kept_for(host: &dyn Host, path: &str, projects: &str) -> Option<String> {
    let path = native(path);
    let folder = format!("{}/{}", projects.trim_end_matches(['/', '\\']), Sidecar::project_key(&path));
    let kept = host.read(&file(&Sidecar::for_document(&path).with_project(&folder))?).ok()?;
    Some(kept).filter(|text| !text.trim().is_empty())
}

/// Writes that text to a file of its own, which the author chose. The document's own file is not
/// written over, since nobody could read what stands in it; and the copy stays, to be offered when
/// the document can be opened again.
pub fn save_kept_as(host: &dyn Host, path: &str, projects: &str, target: &str) -> Result<(), Said> {
    let Some(kept) = kept_for(host, path, projects) else {
        return Err(said!("unsaved.none-kept", "No unsaved text is kept for {file} any more.", file = path.to_string()));
    };
    if native(path) == native(target) || host.same_file(path, target) {
        return Err(said!("unsaved.needs-other-file", "{file} is the file that could not be opened, and it stays as it is. Choose another name.", file = path.to_string()));
    }
    host.write_whole(target, &kept).map_err(|e| said!("files.not-written", "{file} could not be written: {why}", file = target.to_string(), why = e))
}

impl Session {
    /// Keeps the window's text aside while it differs from what is saved. Text that is the saved one needs no copy.
    pub fn keep_unsaved(&self, text: &str) -> Result<(), Said> {
        let Some(file) = file(&self.workspace.sidecar) else { return Ok(()) };
        if *self.saved.lock().unwrap() == text {
            self.drop_unsaved();
            return Ok(());
        }
        // the window hands text over again only once the author has chosen what becomes of an offered copy
        self.unsaved_offered.store(false, Ordering::Relaxed);
        self.workspace
            .host
            .write_whole(&file, text)
            .map_err(|e| said!("unsaved.not-kept", "What you typed since the last save could not be kept aside in case the editor stops: {why}", why = e))
    }

    /// The copy is no longer needed: the text is saved, or the author gave the changes up.
    pub fn drop_unsaved(&self) {
        self.unsaved_offered.store(false, Ordering::Relaxed);
        if let Some(file) = file(&self.workspace.sidecar) {
            if self.workspace.host.exists(&file) {
                let _ = self.workspace.host.remove(&file);
            }
        }
    }
}

/// The window goes from one document to the next (`before` to `now`, just opened as `opened`).
/// The author was asked about unsaved changes before, so the copy of the document that is left
/// goes, unless it is one still on offer: that one waits until it is opened again. A document
/// opened anew over itself keeps its copy and is offered it: the window may have been loaded
/// again without the author's doing (its process ended while the editor went on), and then the
/// copy is all that is left of what was typed.
pub fn hand_over(before: Option<&Session>, now: &Session, _opened: &mut Opened) {
    let Some(before) = before else { return };
    if before.unsaved_offered.load(Ordering::Relaxed) || before.workspace.sidecar.document == now.workspace.sidecar.document {
        return;
    }
    before.drop_unsaved();
}
