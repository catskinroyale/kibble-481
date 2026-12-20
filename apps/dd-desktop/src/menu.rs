//! The macOS menu bar (D42, D43): Kibble-481 › About Kibble-481 and Preferences… (⌘,;
//! macOS shows it as Settings…) with the usual Services, Hide and Quit; File, with what
//! the window's File and Export menus hold; Window; and Help › Kibble-481 Guide.
//! Elsewhere the window's own menus carry all of it.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use dd_gallery::slideshow::VideoSize;
use eframe::egui;
use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use crate::theme::APP_NAME;

/// What the menu asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    About,
    Preferences,
    Guide,
    /// New notes and, if true, new sections.
    NewPiece(bool),
    /// A new, empty piece.
    NewEmpty,
    Open,
    /// The nth recent file.
    OpenRecent(usize),
    AddMidi,
    Photos,
    Save,
    SaveAs,
    ExportMidi,
    ExportCues,
    ExportWav,
    ExportStems,
    ExportFinalCut,
    ExportResolve,
    ExportVideo(VideoSize),
}

/// Every item with a fixed id, and what it asks for.
const ITEMS: [(&str, Action); 19] = [
    ("about", Action::About),
    ("preferences", Action::Preferences),
    ("guide", Action::Guide),
    ("new-piece", Action::NewPiece(true)),
    ("new-notes", Action::NewPiece(false)),
    ("new-empty", Action::NewEmpty),
    ("open", Action::Open),
    ("add-midi", Action::AddMidi),
    ("photos", Action::Photos),
    ("save", Action::Save),
    ("save-as", Action::SaveAs),
    ("export-midi", Action::ExportMidi),
    ("export-cues", Action::ExportCues),
    ("export-wav", Action::ExportWav),
    ("export-stems", Action::ExportStems),
    ("export-fcp", Action::ExportFinalCut),
    ("export-resolve", Action::ExportResolve),
    ("export-video-hd", Action::ExportVideo(VideoSize::Hd)),
    ("export-video-preview", Action::ExportVideo(VideoSize::Preview)),
];

fn action(id: &str) -> Option<Action> {
    if id == "export-video-4k" {
        return Some(Action::ExportVideo(VideoSize::Uhd));
    }
    if let Some(n) = id.strip_prefix("recent:") {
        return n.parse().ok().map(Action::OpenRecent);
    }
    ITEMS.iter().find(|(i, _)| *i == id).map(|(_, a)| *a)
}

pub struct MacMenu {
    _menu: Menu,
    recent: Submenu,
    /// The files the recent menu lists.
    listed: Vec<PathBuf>,
    rx: Receiver<Action>,
}

fn item(id: &str, text: &str, key: Option<(Modifiers, Code)>) -> MenuItem {
    MenuItem::with_id(id, text, true, key.map(|(m, c)| Accelerator::new(m, c)))
}

impl MacMenu {
    /// Put the menu bar up in place of the window system's own; `ctx` wakes the window
    /// when an item is chosen.
    pub fn install(ctx: &egui::Context) -> Option<MacMenu> {
        let cmd = Modifiers::META;
        let app = Submenu::with_items(
            APP_NAME,
            true,
            &[
                &item("about", &format!("About {APP_NAME}"), None),
                &PredefinedMenuItem::separator(),
                &item("preferences", "Preferences…", Some((cmd, Code::Comma))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::services(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::hide(Some(&format!("Hide {APP_NAME}"))),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::quit(Some(&format!("Quit {APP_NAME}"))),
            ],
        )
        .ok()?;
        let recent = Submenu::new("Open Recent", false);
        let export = Submenu::with_items(
            "Export",
            true,
            &[
                &item("export-midi", "MIDI File…", None),
                &item("export-cues", "Cue List (CSV)…", None),
                &item("export-wav", "Soundtrack (WAV)…", None),
                &item("export-stems", "Stems (WAV per Track)…", None),
                &PredefinedMenuItem::separator(),
                &item("export-fcp", "Gallery for Final Cut Pro…", None),
                &item("export-resolve", "Gallery for DaVinci Resolve…", None),
                &item("export-video-hd", &format!("Gallery as {} Video…", VideoSize::Hd.label()), None),
                &item("export-video-4k", &format!("Gallery as {} Video…", VideoSize::Uhd.label()), None),
                &item("export-video-preview", "Gallery as a Quick Preview Video (480p)…", None),
            ],
        )
        .ok()?;
        let file = Submenu::with_items(
            "File",
            true,
            &[
                &item("new-piece", "New Composed Piece", None),
                &item("new-notes", "New Notes, Same Sections", None),
                &item("new-empty", "New, Empty", None),
                &PredefinedMenuItem::separator(),
                &item("open", "Open…", Some((cmd, Code::KeyO))),
                &recent,
                &PredefinedMenuItem::separator(),
                &item("add-midi", "Add Tracks from a MIDI File…", None),
                &item("photos", "Choose the Gallery's Photos…", None),
                &PredefinedMenuItem::separator(),
                &item("save", "Save", Some((cmd, Code::KeyS))),
                &item("save-as", "Save As…", Some((cmd | Modifiers::SHIFT, Code::KeyS))),
                &PredefinedMenuItem::separator(),
                &export,
            ],
        )
        .ok()?;
        let window = Submenu::with_items(
            "Window",
            true,
            &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::maximize(None), &PredefinedMenuItem::fullscreen(None)],
        )
        .ok()?;
        let help =
            Submenu::with_items("Help", true, &[&item("guide", &format!("{APP_NAME} Guide"), Some((cmd | Modifiers::SHIFT, Code::Slash)))])
                .ok()?;
        let menu = Menu::with_items(&[&app, &file, &window, &help]).ok()?;
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if let Some(a) = action(e.id().as_ref()) {
                let _ = tx.send(a);
                ctx.request_repaint();
            }
        })));
        Some(MacMenu { _menu: menu, recent, listed: Vec::new(), rx })
    }

    /// List these files under File › Open Recent (cheap when they haven't changed).
    pub fn set_recent(&mut self, files: &[PathBuf]) {
        if self.listed == files {
            return;
        }
        for i in self.recent.items() {
            if let Some(i) = i.as_menuitem() {
                let _ = self.recent.remove(i);
            }
        }
        for (n, p) in files.iter().enumerate() {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let _ = self.recent.append(&item(&format!("recent:{n}"), &name, None));
        }
        self.recent.set_enabled(!files.is_empty());
        self.listed = files.to_vec();
    }

    /// What was chosen since the last frame.
    pub fn take(&self) -> Vec<Action> {
        self.rx.try_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_id_finds_its_action() {
        for (id, a) in ITEMS {
            assert_eq!(action(id), Some(a));
        }
        assert_eq!(action("export-video-4k"), Some(Action::ExportVideo(VideoSize::Uhd)));
        assert_eq!(action("recent:3"), Some(Action::OpenRecent(3)));
        assert_eq!(action("nothing"), None);
    }
}
