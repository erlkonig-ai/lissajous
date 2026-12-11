//! Headless PNG verification for Compass goal `37776fcf` using GORBIE's real
//! default Light & Dark themes (zero `.styled(...)` overrides):
//! - Card 0: Secrets dialog (`Save login`) with aligned `×` on the left of extra fields
//! - Card 1: Full GORBIE widget sheet (Button, Toggle, ChoiceToggle, RadioButton,
//!   Slider, NumberField, lcd_readout, ProgressBar, row_label)

use std::path::PathBuf;
use std::time::Duration;

use egui::{vec2, Align, Layout, RichText, Stroke, Ui};
use lissajous::themes::{blend, button_light_on};
use lissajous::widgets::{
    lcd_readout, row_label, Button, ChoiceToggle, NumberField, ProgressBar, RadioButton, Slider,
    TextField,
};
use lissajous::{HeadlessTheme, NotebookConfig, NotebookCtx};

struct SecretDemoState {
    user: String,
    pass: String,
    pass_shown: bool,
    extra_name: String,
    extra_val: String,
    extra_shown: bool,
    port: u16,
    focused_once: bool,
}

impl Default for SecretDemoState {
    fn default() -> Self {
        Self {
            user: "alice@example.test".to_owned(),
            pass: "correct-horse-battery".to_owned(),
            pass_shown: false,
            extra_name: "server".to_owned(),
            extra_val: "imap.example.test".to_owned(),
            extra_shown: true,
            port: 993,
            focused_once: false,
        }
    }
}

struct WidgetSheetState {
    toggled_on: bool,
    toggled_off: bool,
    choice: usize,
    radio: usize,
    slider: f32,
    number: f64,
}

impl Default for WidgetSheetState {
    fn default() -> Self {
        Self {
            toggled_on: true,
            toggled_off: false,
            choice: 1,
            radio: 0,
            slider: 0.65,
            number: 42.5,
        }
    }
}

fn paint_divider(ui: &mut Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, color),
    );
}

fn render_secret_card(ui: &mut Ui, state: &mut SecretDemoState) {
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    let muted = blend(ink, page, 0.45);
    let hairline = ui.visuals().widgets.noninteractive.bg_stroke.color;

    ui.horizontal(|ui| {
        ui.label(RichText::new("Save login").heading().strong().color(ink));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new("REAL GORBIE DEFAULTS").small().color(muted));
        });
    });
    ui.label(RichText::new("mail · Alice – Mail-Login").color(muted));
    paint_divider(ui, hairline);

    let label_w = 264.0;
    let paint_label = |ui: &mut Ui, label: &str| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 36.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_size(vec2(label_w, 36.0));
                row_label(ui, label);
            },
        );
    };

    ui.horizontal(|ui| {
        paint_label(ui, "Username *");
        let resp = ui.add(TextField::singleline(&mut state.user).hint("Username or email"));
        if !state.focused_once {
            resp.request_focus();
            state.focused_once = true;
        }
    });

    ui.horizontal(|ui| {
        paint_label(ui, "Password *");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let toggle = if state.pass_shown { "Hide" } else { "Show" };
            ui.add(Button::new(toggle).on(&mut state.pass_shown).modules(6));
            let masked = !state.pass_shown;
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    TextField::singleline(&mut state.pass)
                        .password(masked)
                        .hint("Password"),
                );
            });
        });
    });

    paint_divider(ui, hairline);

    // Extra field row: `×` sits on the far left so `Show`/`Hide` align on the right.
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 36.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_size(vec2(label_w, 36.0));
                ui.add(Button::new("×").modules(3));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Button::new("Secret").modules(7));
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(TextField::singleline(&mut state.extra_name).hint("Field name"));
                    });
                });
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let toggle = if state.extra_shown { "Hide" } else { "Show" };
            ui.add(Button::new(toggle).on(&mut state.extra_shown).modules(6));
            let masked = !state.extra_shown;
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    TextField::singleline(&mut state.extra_val)
                        .password(masked)
                        .hint("Secret value"),
                );
            });
        });
    });

    ui.horizontal(|ui| {
        paint_label(ui, "IMAP port");
        ui.add(NumberField::new(&mut state.port).suffix(" TLS"));
    });

    paint_divider(ui, hairline);

    ui.horizontal(|ui| {
        ui.add(Button::new("+ Add field"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                Button::new("Save")
                    .selected(true)
                    .light(button_light_on())
                    .modules(8),
            );
            ui.add(Button::new("Cancel").modules(8));
        });
    });
}

fn render_widget_sheet(ui: &mut Ui, state: &mut WidgetSheetState) {
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    let muted = blend(ink, page, 0.45);
    let hairline = ui.visuals().widgets.noninteractive.bg_stroke.color;

    ui.horizontal(|ui| {
        ui.label(RichText::new("Widget sheet").heading().strong().color(ink));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new("FLOATING PAPER · SHARP").small().color(muted));
        });
    });
    paint_divider(ui, hairline);

    ui.horizontal(|ui| {
        ui.add(Button::new("Action"));
        ui.add(Button::new("Active").on(&mut state.toggled_on));
        ui.add(Button::new("Standby").on(&mut state.toggled_off));
        ui.add(
            Button::new("Primary")
                .selected(true)
                .light(button_light_on()),
        );
        ui.add_enabled(false, Button::new("Disabled"));
    });

    ui.horizontal(|ui| {
        row_label(ui, "Mode");
        ui.add(
            ChoiceToggle::new(&mut state.choice)
                .choice(0, "Local")
                .choice(1, "Sync")
                .choice(2, "Audit"),
        );
    });

    ui.horizontal(|ui| {
        ui.add(RadioButton::new(&mut state.radio, 0, "Selected radio"));
        ui.add(RadioButton::new(&mut state.radio, 1, "Unselected radio"));
    });

    ui.horizontal(|ui| {
        row_label(ui, "Gain");
        ui.add(Slider::new(&mut state.slider, 0.0..=1.0).trailing_fill(true));
        lcd_readout(ui, "74.2 ms", None);
        lcd_readout(ui, "93.1 ms", Some(button_light_on()));
    });

    ui.horizontal(|ui| {
        row_label(ui, "Value");
        ui.add(NumberField::new(&mut state.number).suffix(" dB"));
        ui.add(ProgressBar::new(0.68).text("68%"));
    });
}

fn render_theme(theme: HeadlessTheme, out_dir: PathBuf) {
    let config = NotebookConfig::new("Refined Dossier Preview")
        .with_headless_theme(theme)
        .with_headless_settle_timeout(Duration::from_secs(2))
        .with_headless_capture(out_dir);
    config
        .run(move |nb: &mut NotebookCtx| {
            let pad = lissajous::cards::DEFAULT_CARD_PADDING;
            nb.state(
                "secret_dialog",
                SecretDemoState::default,
                move |ctx, state| {
                    ctx.with_padding(pad, |ui| {
                        render_secret_card(ui, state);
                    });
                },
            );
            nb.state(
                "widget_sheet",
                WidgetSheetState::default,
                move |ctx, state| {
                    ctx.with_padding(pad, |ui| {
                        render_widget_sheet(ui, state);
                    });
                },
            );
            nb.settled();
        })
        .expect("headless capture");
}

fn main() {
    let base = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/gorbie-refined-preview"));
    render_theme(HeadlessTheme::Light, base.join("light"));
    render_theme(HeadlessTheme::Dark, base.join("dark"));
    println!("WROTE_PREVIEWS {}", base.display());
}
