//! Preferences (Kibble-481 › Preferences…, ⌘,): settings for the app as a whole,
//! remembered between runs (D42).

use eframe::egui;

use crate::app::Settings;
use crate::theme::Tokens;

#[derive(Default)]
pub struct Prefs {
    pub open: bool,
}

impl Prefs {
    pub fn show(&mut self, ctx: &egui::Context, settings: &mut Settings) {
        if !self.open {
            return;
        }
        let mut open = self.open;
        egui::Window::new("Preferences")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let t = Tokens::get(ui.ctx());
                ui.set_width(460.0);
                ui.label(egui::RichText::new("Sound output").font(t.semibold(14.0)).color(t.text));
                ui.add_space(4.0);
                ui.checkbox(&mut settings.sleep_priority, "Sleep priority")
                    .on_hover_text("Let the computer sleep while Kibble-481 is open: the sound output pauses when it's not needed");
            });
        self.open = open;
    }
}
