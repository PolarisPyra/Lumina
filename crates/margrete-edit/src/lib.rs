//! UI-free editing operations for Margrete charts.
//!
//! The application keeps a [`Chart`](margrete_model::Chart), a [`Selection`] and a [`History`],
//! and runs each command through [`History::record`] so it can be undone:
//!
//! ```
//! use margrete_edit::{History, NotePath, Object, Selection, transform};
//! use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};
//!
//! let mut chart = Chart::new_default();
//! chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(0), 0, 4));
//! let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
//! let mut history = History::default();
//! history.record(&mut chart, |c| transform::flip_horizontally(c, &selection));
//! history.undo(&mut chart);
//! assert_eq!(chart.notes[0].x, 0);
//! ```
//!
//! `docs/editing.md` describes the Margrete behavior each command reproduces.

// Rust guideline compliant 2026-10-09

pub mod adjust;
pub mod attributes;
pub mod clipboard;
pub mod combo;
pub mod curve;
pub mod events;
mod history;
pub mod insert;
pub mod long;
pub mod ops;
pub mod repeat;
mod selection;
pub mod transform;

pub use history::{History, MAX_STEPS};
pub use selection::{Detached, NotePath, Object, Selection};
