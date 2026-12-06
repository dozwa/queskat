//! Shared by the tests that keep their files in memory.

use queskat_core::host::{Host, MemoryHost};

/// Files in memory with a clock the test sets, under one spelling of a path: on Windows the editor
/// names a document with backslashes and what lies beside it with slashes, which a disk takes as one place.
pub struct Memory(pub MemoryHost);

impl std::ops::Deref for Memory {
    type Target = MemoryHost;
    fn deref(&self) -> &MemoryHost {
        &self.0
    }
}

fn one(path: &str) -> String {
    path.replace('\\', "/")
}

impl Host for Memory {
    fn read(&self, path: &str) -> std::io::Result<String> {
        self.0.read(&one(path))
    }
    fn write(&self, path: &str, text: &str) -> std::io::Result<()> {
        self.0.write(&one(path), text)
    }
    fn append(&self, path: &str, text: &str) -> std::io::Result<()> {
        self.0.append(&one(path), text)
    }
    fn remove(&self, path: &str) -> std::io::Result<()> {
        self.0.remove(&one(path))
    }
    fn exists(&self, path: &str) -> bool {
        self.0.exists(&one(path))
    }
    fn list(&self, path: &str) -> std::io::Result<Vec<String>> {
        self.0.list(&one(path))
    }
    fn folders(&self, path: &str) -> std::io::Result<Vec<String>> {
        self.0.folders(&one(path))
    }
    fn rename(&self, from: &str, to: &str) -> std::io::Result<()> {
        self.0.rename(&one(from), &one(to))
    }
    fn now(&self) -> String {
        self.0.now()
    }
    fn new_id(&self) -> String {
        self.0.new_id()
    }
}
