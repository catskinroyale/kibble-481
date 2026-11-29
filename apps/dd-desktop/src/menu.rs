//! The macOS menu bar (D42): Kibble-481 › About Kibble-481 and Preferences… (⌘,; macOS
//! shows it as Settings…), with
//! the usual Services, Hide and Quit. Elsewhere the File menu carries the two.

use std::sync::mpsc::{Receiver, channel};

use eframe::egui;
use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use crate::theme::APP_NAME;

/// What the menu asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    About,
    Preferences,
}

pub struct MacMenu {
    _menu: Menu,
    rx: Receiver<Action>,
}

impl MacMenu {
    /// Put the menu bar up in place of the window system's own; `ctx` wakes the window
    /// when an item is chosen.
    pub fn install(ctx: &egui::Context) -> Option<MacMenu> {
        let about = MenuItem::with_id("about", format!("About {APP_NAME}"), true, None);
        let prefs = MenuItem::with_id("preferences", "Preferences…", true, Some(Accelerator::new(Modifiers::META, Code::Comma)));
        let app = Submenu::with_items(
            APP_NAME,
            true,
            &[
                &about,
                &PredefinedMenuItem::separator(),
                &prefs,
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
        let window = Submenu::with_items(
            "Window",
            true,
            &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::maximize(None), &PredefinedMenuItem::fullscreen(None)],
        )
        .ok()?;
        let menu = Menu::with_items(&[&app, &window]).ok()?;
        menu.init_for_nsapp();
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            let action = match e.id().as_ref() {
                "about" => Action::About,
                "preferences" => Action::Preferences,
                _ => return,
            };
            let _ = tx.send(action);
            ctx.request_repaint();
        })));
        Some(MacMenu { _menu: menu, rx })
    }

    /// What was chosen since the last frame.
    pub fn take(&self) -> Vec<Action> {
        self.rx.try_iter().collect()
    }
}
