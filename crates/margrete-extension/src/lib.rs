//! Lua extensions for Margrete, in place of its DLL plugins.
//!
//! Margrete lists every `*.ini` in `<app dir>/plugins`, loads the DLL of the same name for each
//! extension enabled in the settings, and adds the command each one returns to the Extentions
//! menu. The port keeps the folder, the descriptions and the settings, and loads a Lua file of
//! the same name instead. The script returns the command, and the objects it gets mirror the
//! plugin SDK (`MargretePlugin.h`): a context, the document, the chart, notes, events and the
//! undo buffer, with the SDK's method names.
//!
//! ```no_run
//! use std::path::Path;
//! use margrete_extension::{Extension, enabled_names, scan};
//!
//! let found = scan(Path::new("plugins"), "en_US")?;
//! for info in found.iter().filter(|info| enabled_names("MargretePluginSample;").any(|name| name == info.name)) {
//!     let extension = Extension::load(&info.script)?;
//!     println!("{}", extension.command_name().unwrap_or(&info.title));
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! `docs/extensions.md` describes the Lua API and how it differs from the SDK.

// Rust guideline compliant 2026-10-09

mod api;
mod catalog;
mod host;
mod session;

pub use catalog::{ExtensionInfo, SCRIPT_EXTENSION, enabled_list, enabled_names, scan};
pub use host::{Extension, Invocation, LoadError};
pub use session::Message;
