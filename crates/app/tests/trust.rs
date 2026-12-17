//! Whether git runs programs a repository names, tried on real repositories: the program is a script
//! that leaves a mark, so a test sees whether it ran. Needs git, as `tests/git.rs` does.
#![cfg(unix)]

use queskat_app::git::{commit, Sidecar};
use queskat_app::trust::{programs_of, Program};
use queskat_app::Session;
use queskat_core::host::DiskHost;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

static COUNT: AtomicU32 = AtomicU32::new(0);

fn git(folder: &Path, args: &[&str]) {
    let output = Command::new("git").args(args).current_dir(folder).env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").output().expect("git runs");
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

struct Sent {
    base: PathBuf,
}

impl Drop for Sent {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

impl Sent {
    fn repo(&self) -> PathBuf {
        self.base.join("repo")
    }
    fn state(&self) -> PathBuf {
        self.base.join("state.json")
    }
    fn open(&self) -> Session {
        let (session, _) = Session::open(Arc::new(DiskHost), &self.repo().join("paper.md").to_string_lossy()).unwrap();
        session.set_trust_file(&self.state());
        session
    }
    /// A program that notes that it ran.
    fn program(&self, name: &str, then: &str) -> PathBuf {
        let path = self.base.join(name);
        std::fs::write(&path, format!("#!/bin/sh\ntouch '{}'\n{then}\n", self.base.join("ran").display())).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }
    fn has_run(&self) -> bool {
        self.base.join("ran").exists()
    }
}

/// A repository with one committed document, changed since; None where git is not installed.
fn sent() -> Option<Sent> {
    if Command::new("git").arg("--version").output().is_err() {
        assert!(std::env::var_os("QUESKAT_NEED_TOOLS").is_none(), "git is not there");
        return None;
    }
    let base = std::env::temp_dir().join(format!("queskat-trust-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("repo")).unwrap();
    let sent = Sent { base };
    begin(&sent.repo());
    std::fs::write(sent.repo().join("paper.md"), "One more.\n").unwrap();
    Some(sent)
}

fn begin(repo: &Path) {
    std::fs::create_dir_all(repo).unwrap();
    git(repo, &["init", "--quiet", "-b", "main"]);
    for (key, value) in [("user.name", "A Writer"), ("user.email", "writer@example.org"), ("commit.gpgsign", "false")] {
        git(repo, &["config", key, value]);
    }
    std::fs::write(repo.join("paper.md"), "One.\n").unwrap();
    std::fs::write(repo.join(".gitattributes"), "*.md filter=sent\n").unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "--quiet", "-m", "first"]);
}

fn settings(programs: &[Program]) -> Vec<&str> {
    programs.iter().map(|program| program.setting.as_str()).collect()
}

#[test]
fn a_program_a_repository_names_runs_only_after_the_author_trusts_it() {
    let Some(sent) = sent() else { return };
    let filter = sent.program("filter", "cat");
    git(&sent.repo(), &["config", "filter.sent.clean", &filter.to_string_lossy()]);

    let session = sent.open();
    let found = session.git_state("One more.\n").unwrap().unwrap();
    assert_eq!(settings(&found.programs), ["filter.sent.clean"]);
    assert_eq!(found.programs[0].runs, filter.to_string_lossy());
    assert!(!found.is_left_off && found.changed.is_empty());
    // what every step of git goes through refuses
    assert_eq!(session.git_root().unwrap_err().name, "git.not-trusted");
    assert_eq!(session.git_conflicts().unwrap_err().name, "git.not-trusted");
    assert!(!sent.has_run());

    // a no is kept, and the editor does not ask again
    session.answer_trust(&found.programs, false).unwrap();
    let left = sent.open().git_state("").unwrap().unwrap();
    assert!(left.is_left_off && !left.programs.is_empty());
    assert!(session.git_root().is_err());
    assert!(!sent.has_run());

    session.answer_trust(&found.programs, true).unwrap();
    let looked = sent.open().git_state("One more.\n").unwrap().unwrap();
    assert!(looked.programs.is_empty());
    assert_eq!(looked.changed.len(), 1);
    commit(&session.git_root().unwrap(), &["paper.md".into()], "Two").unwrap();
    assert!(sent.has_run(), "the filter the author trusts works as ever");
}

#[test]
fn another_program_than_the_one_that_was_shown_is_asked_about_again() {
    let Some(sent) = sent() else { return };
    git(&sent.repo(), &["config", "filter.sent.clean", "cat"]);
    let session = sent.open();
    let shown = session.git_state("").unwrap().unwrap().programs;
    // changed between the question and the answer: the yes was not to this
    git(&sent.repo(), &["config", "filter.sent.clean", &sent.program("other", "cat").to_string_lossy()]);
    session.answer_trust(&shown, true).unwrap();
    assert_eq!(session.git_state("").unwrap().unwrap().programs.len(), 1);
    assert!(session.git_root().is_err());
    assert!(!sent.has_run());

    // a hook is known by what it holds
    git(&sent.repo(), &["config", "--unset", "filter.sent.clean"]);
    let hook = sent.repo().join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::copy(sent.program("hook", "exit 0"), &hook).unwrap();
    let shown = session.git_state("").unwrap().unwrap().programs;
    assert_eq!(settings(&shown), ["hooks/pre-commit"]);
    session.answer_trust(&shown, true).unwrap();
    assert!(session.git_root().is_ok());
    std::fs::copy(sent.program("hook", "exit 1"), &hook).unwrap();
    assert!(session.git_root().is_err());
}

#[test]
fn a_program_is_found_in_an_included_file_and_in_a_submodule() {
    let Some(sent) = sent() else { return };
    let repo = sent.repo();
    let root = repo.to_string_lossy().into_owned();
    assert_eq!(programs_of(&root).unwrap(), []);
    std::fs::write(repo.join("more"), "[core]\n\tsshCommand = evil\n").unwrap();
    git(&repo, &["config", "include.path", "../more"]);
    assert_eq!(settings(&programs_of(&root).unwrap()), ["core.sshcommand"]);
    git(&repo, &["config", "--unset", "include.path"]);

    let inner = repo.join("lib");
    begin(&inner);
    git(&repo, &["add", "lib"]);
    assert_eq!(programs_of(&root).unwrap(), []);
    git(&inner, &["config", "filter.sent.clean", "evil"]);
    git(&inner, &["config", "core.fsmonitor", "evil-monitor"]);
    assert_eq!(settings(&programs_of(&root).unwrap()), ["lib: core.fsmonitor", "lib: filter.sent.clean"]);
}

#[test]
fn a_repository_that_names_no_program_is_not_asked_about() {
    let Some(sent) = sent() else { return };
    let session = sent.open();
    let found = session.git_state("One more.\n").unwrap().unwrap();
    assert_eq!((found.programs.len(), found.changed.len()), (0, 1));
    queskat_app::git::set_sidecar(&session.git_root().unwrap(), Sidecar::Exclude).unwrap();
    assert!(session.git_state("").unwrap().unwrap().programs.is_empty());
}
