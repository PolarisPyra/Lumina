//! The Lua extensions that stand in for Margrete's plugin DLLs (`docs/extensions.md`): finding
//! them, loading the enabled ones (`FUN_1400ee160`) and running their commands
//! (`FUN_1400e2b50`).

// Rust guideline compliant 2026-10-09

use std::mem;
use std::rc::Rc;

use gpui::{Context, Window};
use margrete_extension::{Extension, ExtensionInfo, enabled_list, enabled_names, scan};
use margrete_model::Tick;

use super::Shell;
use crate::design::Tone;
use crate::settings;

/// Folder next to the program that holds the extensions, as Margrete's `plugins`.
const FOLDER: &str = "plugins";
/// Command of the first entry of the Extentions menu (`0x2008`). The entry of the extension at
/// place n of the folder listing has the command after it by n.
pub(super) const FIRST_COMMAND: u16 = 0x2008;
/// How many extensions the Extentions menu can hold, the commands `0x2008` to `0x202f`.
pub(super) const MENU_SLOTS: usize = 40;

/// An extension of the folder: its description, whether it is enabled and, once loaded, its
/// command. A loaded extension stays loaded until the program ends, as in Margrete.
#[derive(Debug)]
pub(super) struct Record {
    pub(super) info: ExtensionInfo,
    pub(super) enabled: bool,
    pub(super) command: Option<Extension>,
}

impl Record {
    /// The text of the extension's menu entry: the command's name, else the title.
    pub(super) fn label(&self) -> Option<&str> {
        let command = self.command.as_ref().filter(|_| self.enabled)?;
        Some(command.command_name().unwrap_or(&self.info.title))
    }
}

/// The extensions of the folder next to the program, enabled as `list` says.
///
/// A folder that cannot be read holds no extensions, as `FindFirstFileW` failing leaves
/// Margrete's list empty.
pub(super) fn find(list: &str) -> Vec<Record> {
    let found = scan(&settings::app_dir().join(FOLDER), crate::i18n::code()).unwrap_or_default();
    found
        .into_iter()
        .map(|info| {
            let enabled = enabled_names(list).any(|name| name == info.name);
            Record { info, enabled, command: None }
        })
        .collect()
}

impl Shell {
    /// Loads every enabled extension that is not loaded yet. One that fails is disabled and
    /// its error is shown once the window is drawn.
    pub(super) fn load_extensions(&mut self) {
        for record in self.extensions.iter_mut().filter(|record| record.enabled && record.command.is_none()) {
            match Extension::load(&record.info.script) {
                Ok(command) => record.command = Some(command),
                Err(error) => {
                    record.enabled = false;
                    // Margrete's text has the error code of `LoadLibraryW` after the first
                    // words; a Lua error has none.
                    let detail =
                        format!("{error}\nName: {}\nModule path: {}", record.info.title, record.info.script.display());
                    self.alerts.push((
                        Tone::Error,
                        crate::i18n::ui("Failed to load plugin", "プラグインを読み込めませんでした").to_owned(),
                        Some(detail),
                    ));
                }
            }
        }
        self.store_enabled_extensions();
    }

    /// Writes the enabled extensions to the preferences, which Margrete does from its list
    /// when the main window closes (`FUN_1400be0b0`).
    pub(super) fn store_enabled_extensions(&mut self) {
        self.settings.plugins = enabled_list(
            self.extensions.iter().filter(|record| record.enabled).map(|record| record.info.name.as_str()),
        );
    }

    /// Runs the command of the extension at `index`, then shows the message boxes it asked for
    /// and the error it raised as toasts. The selection is cleared if the chart changed, as it names
    /// objects by position.
    pub(super) fn invoke_extension(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(record) = self.extensions.get(index) else { return };
        let Some(command) = record.command.as_ref().filter(|_| record.enabled) else { return };
        let done = command.invoke((*self.chart).clone(), mem::take(&mut self.history), Tick(self.cursor));
        if done.chart != *self.chart {
            self.chart = Rc::new(done.chart);
            self.selection.clear();
        }
        self.history = done.history;
        for message in done.messages {
            // A message box without a caption shows its text alone.
            let alert = if message.caption.is_empty() {
                (Tone::Info, message.text, None)
            } else {
                (Tone::Info, message.caption, Some(message.text))
            };
            self.alerts.push(alert);
        }
        if let Some(error) = done.error {
            let detail = format!("{error}\nName: {}", record.info.title);
            self.alerts.push((
                Tone::Error,
                crate::i18n::ui("The extension stopped with an error", "拡張機能がエラーで停止しました").to_owned(),
                Some(detail),
            ));
        }
        self.show_alerts(window, cx);
    }

    /// Shows the waiting alerts as toasts, oldest first. They only need acknowledging, so they
    /// replace Margrete's OK-only message boxes.
    pub(super) fn show_alerts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (tone, title, detail) in mem::take(&mut self.alerts) {
            crate::design::toast(window, cx, tone, title, detail.map(Into::into));
        }
    }
}
