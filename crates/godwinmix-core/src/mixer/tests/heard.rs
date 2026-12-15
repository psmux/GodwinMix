//! What the mixer logged during a test, for the test's own failure message.
//!
//! The rig drives the mixer on the test's thread, so a subscriber set for
//! that thread alone hears this test's mixer and no other test's: the whole
//! suite runs in one process, and a global subscriber would mix them.

use std::io::Write;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Heard(Arc<Mutex<Vec<u8>>>);

impl Write for Heard {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Heard {
    /// Start hearing the mixer's lines at info and above on this thread,
    /// until the guard is dropped.
    pub fn start() -> (Self, tracing::subscriber::DefaultGuard) {
        let heard = Self::default();
        let writer = heard.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .with_writer(move || writer.clone())
            .finish();
        (heard, tracing::subscriber::set_default(subscriber))
    }

    /// How many lines have been heard so far: a mark to read from later.
    pub fn mark(&self) -> usize {
        self.lines_from(0).len()
    }

    /// The lines heard since `mark` that contain `needle`.
    pub fn since(&self, mark: usize, needle: &str) -> Vec<String> {
        self.lines_from(mark).into_iter().filter(|l| l.contains(needle)).collect()
    }

    fn lines_from(&self, mark: usize) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        text.lines().skip(mark).map(str::to_owned).collect()
    }
}
