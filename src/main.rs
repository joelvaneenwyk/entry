//! Make sure to run this example from the repo directory and not the example
//! directory. To see all the features in full effect, run this example with
//! `cargo r --features better_syntax_highlighting,svg,fetch`
//! Add `light` or `dark` to the end of the command to specify theme. Default
//! is system theme. `cargo r --features better_syntax_highlighting,svg,fetch -- dark`
//!
//! An easy way to visualize rendered markdown interactively

use eframe::egui;
use egui_commonmark::*;
use std::path::PathBuf;
use std::fs;

fn get_scratchpad_path() -> PathBuf {
    let home = std::env::var("HOME").or(std::env::var("USERPROFILE")).unwrap_or_default();
    PathBuf::from(home).join("scratchpad.md")
}

fn load_markdown() -> String {
    let path = get_scratchpad_path();
    fs::read_to_string(&path).unwrap_or_else(|_| {
        r#"# Heading

text with a \
break

text with a large

separator

```python
if __name__ == "__main__":
    pass
```"#
        .to_owned()
    })
}

fn save_markdown(content: &str) {
    let path = get_scratchpad_path();
    fs::write(&path, content).expect("Unable to write file");
}

struct App {
    cache: CommonMarkCache,
    markdown: String,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::SidePanel::left("left_panel")
                .show_inside(ui, |ui| ui.text_edit_multiline(&mut self.markdown));
            egui::CentralPanel::default().show_inside(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    CommonMarkViewer::new().show(ui, &mut self.cache, &self.markdown);
                });
            });
        });

        save_markdown(&self.markdown);
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args();
    args.next();

    eframe::run_native(
        "Interactive markdown viewer",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            if let Some(theme) = args.next() {
                if theme == "light" {
                    cc.egui_ctx.set_theme(egui::Theme::Light);
                } else if theme == "dark" {
                    cc.egui_ctx.set_theme(egui::Theme::Dark);
                }
            }

            cc.egui_ctx.style_mut(|style| {
                // Show the url of a hyperlink on hover
                style.url_in_tooltip = true;
            });

            Ok(Box::new(App {
                markdown: load_markdown(),
                cache: CommonMarkCache::default(),
            }))
        }),
    )
}
