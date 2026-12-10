//! Persistence behind one trait.
//!
//! The trait exists so that account mode (Postgres/Neon) and local mode (SQLite) run the same
//! code paths. Today there is one implementation, [`MemoryStore`], and it is honestly named: it
//! holds a run's state for as long as the process lives. It is what makes the agent loop's
//! persistence path testable and what a future `PgStore` must satisfy.
//!
//! The domain types are here rather than in `mosh-memory` so that this crate stays free of
//! summarisation policy: a store writes bytes, it does not decide what is worth remembering.

use std::collections::BTreeMap;
use std::sync::Mutex;

use mosh_types::{MoshError, MoshResult};

/// One remembered fact about a project, in a kind a person could name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Stable per project; `project_isolation` is what makes one project's notes invisible to
    /// another.
    pub project: String,
    /// `decision`, `convention`, `fact`, `preference` — an open vocabulary, lowercased.
    pub kind: String,
    pub text: String,
}

impl Note {
    pub fn new(project: &str, kind: &str, text: &str) -> Note {
        Note {
            project: project.to_string(),
            kind: kind.to_lowercase(),
            text: text.to_string(),
        }
    }
}

/// The persistence a run and its memory need. Small on purpose: every method here is one an
/// implementation must get right, and a trait nobody can implement in an afternoon is a trait
/// that stays unimplemented.
pub trait Store: Send + Sync {
    /// Append one turn of a run's transcript.
    fn append_turn(&self, run_id: &str, turn: &str) -> MoshResult<()>;

    /// Every turn of a run, in the order they happened.
    fn turns(&self, run_id: &str) -> MoshResult<Vec<String>>;

    /// The run's current state word — `running`, `paused`, `done`, `cancelled`.
    fn set_state(&self, run_id: &str, state: &str) -> MoshResult<()>;
    fn state(&self, run_id: &str) -> MoshResult<Option<String>>;

    /// Remember a note, replacing a byte-identical one so repeats do not pile up.
    fn remember(&self, note: &Note) -> MoshResult<()>;

    /// A project's notes, optionally narrowed to one kind.
    fn notes(&self, project: &str, kind: Option<&str>) -> MoshResult<Vec<Note>>;

    /// Forget one project's notes only. Deleting everything is a separate, deliberate act.
    fn forget(&self, project: &str) -> MoshResult<usize>;
}

/// The in-process store: a `BTreeMap` behind a lock, ordered so tests are not flaky.
#[derive(Default)]
pub struct MemoryStore {
    runs: Mutex<BTreeMap<String, Run>>,
    notes: Mutex<Vec<Note>>,
}

#[derive(Default)]
struct Run {
    turns: Vec<String>,
    state: Option<String>,
}

impl MemoryStore {
    pub fn new() -> MemoryStore {
        MemoryStore::default()
    }
}

impl Store for MemoryStore {
    fn append_turn(&self, run_id: &str, turn: &str) -> MoshResult<()> {
        let mut runs = lock(&self.runs)?;
        runs.entry(run_id.to_string()).or_default().turns.push(turn.to_string());
        Ok(())
    }

    fn turns(&self, run_id: &str) -> MoshResult<Vec<String>> {
        let runs = lock(&self.runs)?;
        Ok(runs.get(run_id).map(|run| run.turns.clone()).unwrap_or_default())
    }

    fn set_state(&self, run_id: &str, state: &str) -> MoshResult<()> {
        let mut runs = lock(&self.runs)?;
        runs.entry(run_id.to_string()).or_default().state = Some(state.to_string());
        Ok(())
    }

    fn state(&self, run_id: &str) -> MoshResult<Option<String>> {
        let runs = lock(&self.runs)?;
        Ok(runs.get(run_id).and_then(|run| run.state.clone()))
    }

    fn remember(&self, note: &Note) -> MoshResult<()> {
        let mut notes = lock(&self.notes)?;
        if !notes.contains(note) {
            notes.push(note.clone());
        }
        Ok(())
    }

    fn notes(&self, project: &str, kind: Option<&str>) -> MoshResult<Vec<Note>> {
        let notes = lock(&self.notes)?;
        Ok(notes
            .iter()
            .filter(|note| note.project == project)
            .filter(|note| kind.map(|kind| note.kind == kind).unwrap_or(true))
            .cloned()
            .collect())
    }

    fn forget(&self, project: &str) -> MoshResult<usize> {
        let mut notes = lock(&self.notes)?;
        let before = notes.len();
        notes.retain(|note| note.project != project);
        Ok(before - notes.len())
    }
}

/// A poisoned lock is a bug in another thread, not a reason to panic the caller: the store
/// reports it like any other internal failure.
fn lock<T>(mutex: &Mutex<T>) -> MoshResult<std::sync::MutexGuard<'_, T>> {
    mutex.lock().map_err(|_| MoshError::Internal("store lock was poisoned".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_keep_their_order_and_a_run_starts_empty() {
        let store = MemoryStore::new();
        assert!(store.turns("run-1").expect("turns").is_empty());
        store.append_turn("run-1", "first").expect("append");
        store.append_turn("run-1", "second").expect("append");
        assert_eq!(store.turns("run-1").expect("turns"), vec!["first", "second"]);
    }

    #[test]
    fn a_run_state_is_readable_and_updatable() {
        let store = MemoryStore::new();
        assert_eq!(store.state("run-1").expect("state"), None);
        store.set_state("run-1", "paused").expect("set");
        store.set_state("run-1", "running").expect("set");
        assert_eq!(store.state("run-1").expect("state").as_deref(), Some("running"));
    }

    #[test]
    fn a_note_is_remembered_once_and_filtered_by_kind() {
        let store = MemoryStore::new();
        let note = Note::new("mosh", "Decision", "the jail is the only path resolver");
        store.remember(&note).expect("remember");
        store.remember(&note).expect("remember again");
        store.remember(&Note::new("mosh", "fact", "built with cargo")).expect("remember");

        let all = store.notes("mosh", None).expect("notes");
        assert_eq!(all.len(), 2, "a repeated note must not pile up");
        assert_eq!(all[0].kind, "decision", "kinds are normalised");
        let decisions = store.notes("mosh", Some("decision")).expect("notes");
        assert_eq!(decisions.len(), 1);
    }

    #[test]
    fn one_projects_notes_are_invisible_to_another() {
        let store = MemoryStore::new();
        store.remember(&Note::new("alpha", "fact", "alpha's secret plan")).expect("remember");
        store.remember(&Note::new("beta", "fact", "beta's plan")).expect("remember");
        let beta = store.notes("beta", None).expect("notes");
        assert_eq!(beta.len(), 1);
        assert!(beta[0].text.contains("beta"));
        assert!(!beta[0].text.contains("alpha"));
    }

    #[test]
    fn forgetting_one_project_leaves_the_others_alone() {
        let store = MemoryStore::new();
        store.remember(&Note::new("alpha", "fact", "one")).expect("remember");
        store.remember(&Note::new("beta", "fact", "two")).expect("remember");
        assert_eq!(store.forget("alpha").expect("forget"), 1);
        assert!(store.notes("alpha", None).expect("notes").is_empty());
        assert_eq!(store.notes("beta", None).expect("notes").len(), 1);
    }
}
