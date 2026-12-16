//! What the author typed and did not save, kept aside so that a crash, a power cut or a forced
//! quit does not cost it. The window hands the text over every few seconds while it holds unsaved
//! changes; a save, or giving the changes up knowingly, removes the copy. When a document is
//! opened and a copy is still there, the editor stopped without asking: the copy is offered.
//!
//! The copy lies in the editor's own folder for the document, never beside the document: the
//! author did not save, so nothing of it belongs into a synced folder or a repository. It is
//! manuscript text and goes nowhere else: not into the technical log, not into any request.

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
