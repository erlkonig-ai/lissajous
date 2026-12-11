//! 3-way headless PNG button comparison for Compass goal `37776fcf` (keeping the
//! refined `erlkonig.ai` text boxes across all three cards):
//! Card 0 = Refined text boxes + Original Lissajous keycaps (`ral(9003)` Signal White)
//! Card 1 = Refined text boxes + Polarity keycaps (dark/light ink pole — zero extra colors)
//! Card 2 = Refined text boxes + Floating paper buttons (page surface lifted by crisp 3px shadow)

use std::path::PathBuf;
use std::time::Duration;

use egui::{vec2, Align, FontFamily, FontId, Layout, RichText, Stroke, TextStyle, Ui};
use lissajous::themes::{
    blend, ral, GorbieButtonStyle, GorbieNumberFieldStyle, GorbieTextFieldStyle, Styled,
};
use lissajous::widgets::{Button, NumberField, TextField};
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

#[derive(Clone, Copy)]
enum ButtonVariant {
    OriginalKeycap,
    PolarityKeycap,
    FloatingPaper,
}

fn button_style_for(ui: &Ui, variant: ButtonVariant) -> Option<GorbieButtonStyle> {
    let dark = ui.visuals().dark_mode;
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    let accent = if dark { ral(2005) } else { ral(2009) };
    match variant {
        ButtonVariant::OriginalKeycap => None,
        ButtonVariant::PolarityKeycap => Some(GorbieButtonStyle {
            // Opposite light/dark pole: reduces color count to page + ink + accent.
            fill: ink,
            outline: if dark { ral(9010) } else { ral(9011) },
            accent,
            shadow: blend(page, ink, if dark { 0.28 } else { 0.34 }),
            shadow_offset: vec2(2.0, 2.0),
            rounding: 2.0,
        }),
        ButtonVariant::FloatingPaper => Some(GorbieButtonStyle {
            // Floating paper card lifted above the recessed input wells.
            fill: if dark { blend(page, ink, 0.08) } else { page },
            outline: blend(page, ink, if dark { 0.45 } else { 0.65 }),
            accent,
            shadow: if dark {
                egui::Color32::from_rgb(8, 8, 10)
            } else {
                blend(page, ink, 0.42)
            },
            shadow_offset: vec2(3.0, 3.0),
            rounding: 2.0,
        }),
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
    variant: ButtonVariant,
) {
    let page = ui.visuals().panel_fill;
    let ink = ui.visuals().text_color();
    let muted = blend(ink, page, 0.45);
    let hairline = ui.visuals().widgets.noninteractive.bg_stroke.color;
    let dark = ui.visuals().dark_mode;

    {
        let style = ui.style_mut();
        style.text_styles.insert(
            TextStyle::Name("LCD".into()),
            FontId::new(19.0, FontFamily::Name("IosevkaGorbie".into())),
        );
    }

    let tf_style = Some(refined_text_style(ui));
    let nf_style = Some(refined_number_style(ui));
    let btn_style = button_style_for(ui, variant);
    let led_color = if dark { ral(2005) } else { ral(2009) };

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
                ui.label(RichText::new(label).monospace().color(ink));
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
            nb.state("original_keycaps", DemoState::default, move |ctx, state| {
                ctx.with_padding(pad, |ui| {
                    render_secret_card(
                        ui,
                        state,
                        "Save login",
                        "A · OLD KEYCAPS",
                        ButtonVariant::OriginalKeycap,
                    );
                });
            });
            nb.state("polarity_keycaps", DemoState::default, move |ctx, state| {
                ctx.with_padding(pad, |ui| {
                    render_secret_card(
                        ui,
                        state,
                        "Save login",
                        "B · DARK / LIGHT POLE",
                        ButtonVariant::PolarityKeycap,
                    );
                });
            });
            nb.state("floating_paper", DemoState::default, move |ctx, state| {
                ctx.with_padding(pad, |ui| {
                    render_secret_card(
                        ui,
                        state,
                        "Save login",
                        "C · FLOATING PAPER",
                        ButtonVariant::FloatingPaper,
                    );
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
