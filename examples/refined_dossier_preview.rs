//! Side-by-side headless PNG comparison for Compass goal `37776fcf`:
//! Card 0 = current Lissajous (teal LCD wells + Jersey15 pixel font + 2px shadow keycaps)
//! Card 1 = refined `erlkonig.ai` dossier look (IosevkaGorbie everywhere, recessed paper/instrument
//! wells, hairline borders, 1px stealth buttons, Traffic Orange focus/LED accents).

use std::path::PathBuf;
use std::time::Duration;

use egui::{vec2, Align, FontFamily, FontId, Layout, RichText, Stroke, TextStyle, Ui};
use lissajous::themes::{
    blend, button_light_on, ral, GorbieButtonStyle, GorbieNumberFieldStyle, GorbieTextFieldStyle,
    Styled,
};
use lissajous::widgets::{row_label, Button, NumberField, TextField};
use lissajous::{HeadlessTheme, NotebookConfig, NotebookCtx};

struct DemoState {
    user: String,
    pass: String,
    pass_shown: bool,
    extra_name: String,
    extra_val: String,
    extra_shown: bool,
    port: u16,
    focused_once: bool,
}

impl Default for DemoState {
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

fn paint_divider(ui: &mut Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, color),
    );
}

fn refined_text_style(ui: &Ui) -> GorbieTextFieldStyle {
    let dark = ui.visuals().dark_mode;
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    GorbieTextFieldStyle {
        fill: if dark {
            ral(9004)
        } else {
            blend(page, ink, 0.045)
        },
        outline: blend(page, ink, if dark { 0.30 } else { 0.34 }),
        accent: if dark { ral(2005) } else { ral(2009) },
        rounding: 0.0,
        scanline_height: 2.0,
    }
}

fn refined_number_style(ui: &Ui) -> GorbieNumberFieldStyle {
    let t = refined_text_style(ui);
    GorbieNumberFieldStyle {
        fill: t.fill,
        outline: t.outline,
        accent: t.accent,
        rounding: t.rounding,
        scanline_height: t.scanline_height,
    }
}

fn refined_button_style(ui: &Ui) -> GorbieButtonStyle {
    let dark = ui.visuals().dark_mode;
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    GorbieButtonStyle {
        fill: if dark {
            ral(9004)
        } else {
            blend(page, ink, 0.025)
        },
        outline: blend(page, ink, if dark { 0.34 } else { 0.42 }),
        accent: if dark { ral(2005) } else { ral(2009) },
        shadow: blend(page, ink, if dark { 0.18 } else { 0.16 }),
        shadow_offset: vec2(1.0, 1.0),
        rounding: 0.0,
    }
}

fn apply_tf<'a>(w: TextField<'a>, style: Option<&GorbieTextFieldStyle>) -> TextField<'a> {
    if let Some(s) = style {
        w.styled(s.clone())
    } else {
        w
    }
}

fn apply_btn<'a>(w: Button<'a>, style: Option<&GorbieButtonStyle>) -> Button<'a> {
    if let Some(s) = style {
        w.styled(s.clone())
    } else {
        w
    }
}

fn render_secret_card(
    ui: &mut Ui,
    state: &mut DemoState,
    heading: &str,
    badge: &str,
    refined: bool,
) {
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    let muted = blend(ink, page, 0.45);
    let hairline = ui.visuals().widgets.noninteractive.bg_stroke.color;
    let dark = ui.visuals().dark_mode;

    if refined {
        let style = ui.style_mut();
        style.text_styles.insert(
            TextStyle::Name("LCD".into()),
            FontId::new(19.0, FontFamily::Name("IosevkaGorbie".into())),
        );
    }

    let tf_style = refined.then(|| refined_text_style(ui));
    let nf_style = refined.then(|| refined_number_style(ui));
    let btn_style = refined.then(|| refined_button_style(ui));
    let led_color = if refined {
        if dark {
            ral(2005)
        } else {
            ral(2009)
        }
    } else {
        button_light_on()
    };

    ui.horizontal(|ui| {
        ui.label(RichText::new(heading).heading().strong().color(ink));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(badge).small().color(muted));
        });
    });
    ui.label(RichText::new("mail · Alice – Mail-Login").color(muted));
    paint_divider(ui, hairline);

    let label_w = 236.0;
    let paint_label = |ui: &mut Ui, label: &str| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 36.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_size(vec2(label_w, 36.0));
                if refined {
                    ui.label(RichText::new(label).monospace().color(ink));
                } else {
                    row_label(ui, label);
                }
            },
        );
    };

    ui.horizontal(|ui| {
        paint_label(ui, "Username *");
        let resp = ui.add(apply_tf(
            TextField::singleline(&mut state.user).hint("Username or email"),
            tf_style.as_ref(),
        ));
        if !state.focused_once {
            resp.request_focus();
            state.focused_once = true;
        }
    });

    ui.horizontal(|ui| {
        paint_label(ui, "Password *");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let toggle = if state.pass_shown { "Hide" } else { "Show" };
            ui.add(apply_btn(
                Button::new(toggle).on(&mut state.pass_shown).modules(6),
                btn_style.as_ref(),
            ));
            let masked = !state.pass_shown;
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(apply_tf(
                    TextField::singleline(&mut state.pass)
                        .password(masked)
                        .hint("Password"),
                    tf_style.as_ref(),
                ));
            });
        });
    });

    paint_divider(ui, hairline);

    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 36.0),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.set_min_size(vec2(label_w, 36.0));
                ui.add(apply_btn(
                    Button::new("Secret").modules(8),
                    btn_style.as_ref(),
                ));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(apply_tf(
                        TextField::singleline(&mut state.extra_name).hint("Field name"),
                        tf_style.as_ref(),
                    ));
                });
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(apply_btn(Button::new("×").modules(3), btn_style.as_ref()));
            let toggle = if state.extra_shown { "Hide" } else { "Show" };
            ui.add(apply_btn(
                Button::new(toggle).on(&mut state.extra_shown).modules(6),
                btn_style.as_ref(),
            ));
            let masked = !state.extra_shown;
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(apply_tf(
                    TextField::singleline(&mut state.extra_val)
                        .password(masked)
                        .hint("Secret value"),
                    tf_style.as_ref(),
                ));
            });
        });
    });

    ui.horizontal(|ui| {
        paint_label(ui, "IMAP port");
        let nf = NumberField::new(&mut state.port).suffix(" TLS");
        if let Some(s) = nf_style {
            ui.add(nf.styled(s));
        } else {
            ui.add(nf);
        }
    });

    paint_divider(ui, hairline);

    ui.horizontal(|ui| {
        ui.add(apply_btn(Button::new("+ Add field"), btn_style.as_ref()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(apply_btn(
                Button::new("Save")
                    .selected(true)
                    .light(led_color)
                    .modules(8),
                btn_style.as_ref(),
            ));
            ui.add(apply_btn(
                Button::new("Cancel").modules(8),
                btn_style.as_ref(),
            ));
        });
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
            nb.state("current", DemoState::default, move |ctx, state| {
                ctx.with_padding(pad, |ui| {
                    render_secret_card(ui, state, "Save login", "CURRENT · LCD", false);
                });
            });
            nb.state("refined", DemoState::default, move |ctx, state| {
                ctx.with_padding(pad, |ui| {
                    render_secret_card(ui, state, "Save login", "REFINED · DOSSIER", true);
                });
            });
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
