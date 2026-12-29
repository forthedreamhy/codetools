use egui::{
    Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Margin, Response, RichText, Stroke, TextEdit, TextStyle, Ui, Vec2, Visuals,
};
use std::path::Path;
use std::sync::Arc;

/// 深色 / 浅色主题调色板（对齐原 CodeTools 配色）。
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg_app: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub border: Color32,
    pub text_main: Color32,
    pub text_muted: Color32,
    pub text_dim: Color32,
    pub primary: Color32,
    pub secondary: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub error_bg: Color32,
    pub warn_bg: Color32,
    pub diff_add_bg: Color32,
    pub diff_rem_bg: Color32,
    pub diff_mod_bg: Color32,
    // Syntax colors
    pub syn_key: Color32,
    pub syn_str: Color32,
    pub syn_num: Color32,
    pub syn_bool: Color32,
    pub syn_null: Color32,
    pub syn_kw: Color32,
    pub syn_cmt: Color32,
    pub syn_ident: Color32,
    pub syn_ph: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            dark: true,
            bg_app: Color32::from_rgb(0x0f, 0x17, 0x2a),
            bg_sidebar: Color32::from_rgb(0x11, 0x1c, 0x33),
            bg_card: Color32::from_rgb(0x17, 0x23, 0x3d),
            bg_input: Color32::from_rgb(0x0c, 0x14, 0x26),
            bg_hover: Color32::from_rgba_unmultiplied(148, 163, 184, 32),
            border: Color32::from_rgb(0x26, 0x35, 0x52),
            text_main: Color32::from_rgb(0xf1, 0xf5, 0xf9),
            text_muted: Color32::from_rgb(0x94, 0xa3, 0xb8),
            text_dim: Color32::from_rgb(0x64, 0x74, 0x8b),
            primary: Color32::from_rgb(0x3b, 0x82, 0xf6),
            secondary: Color32::from_rgb(0x10, 0xb9, 0x81),
            danger: Color32::from_rgb(0xef, 0x44, 0x44),
            warning: Color32::from_rgb(0xf5, 0x9e, 0x0b),
            error_bg: Color32::from_rgba_unmultiplied(239, 68, 68, 36),
            warn_bg: Color32::from_rgba_unmultiplied(245, 158, 11, 36),
            diff_add_bg: Color32::from_rgba_unmultiplied(16, 185, 129, 36),
            diff_rem_bg: Color32::from_rgba_unmultiplied(239, 68, 68, 36),
            diff_mod_bg: Color32::from_rgba_unmultiplied(245, 158, 11, 32),
            syn_key: Color32::from_rgb(0x93, 0xc5, 0xfd),
            syn_str: Color32::from_rgb(0x86, 0xef, 0xac),
            syn_num: Color32::from_rgb(0xfd, 0xba, 0x74),
            syn_bool: Color32::from_rgb(0xc4, 0xb5, 0xfd),
            syn_null: Color32::from_rgb(0x94, 0xa3, 0xb8),
            syn_kw: Color32::from_rgb(0x60, 0xa5, 0xfa),
            syn_cmt: Color32::from_rgb(0x64, 0x74, 0x8b),
            syn_ident: Color32::from_rgb(0x67, 0xe8, 0xf9),
            syn_ph: Color32::from_rgb(0xf4, 0x72, 0xb6),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            bg_app: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            bg_sidebar: Color32::from_rgb(0xff, 0xff, 0xff),
            bg_card: Color32::from_rgb(0xff, 0xff, 0xff),
            bg_input: Color32::from_rgb(0xf1, 0xf5, 0xf9),
            bg_hover: Color32::from_rgba_unmultiplied(15, 23, 42, 16),
            border: Color32::from_rgb(0xe2, 0xe8, 0xf0),
            text_main: Color32::from_rgb(0x0f, 0x17, 0x2a),
            text_muted: Color32::from_rgb(0x47, 0x55, 0x69),
            text_dim: Color32::from_rgb(0x94, 0xa3, 0xb8),
            primary: Color32::from_rgb(0x25, 0x63, 0xeb),
            secondary: Color32::from_rgb(0x05, 0x96, 0x69),
            danger: Color32::from_rgb(0xdc, 0x26, 0x26),
            warning: Color32::from_rgb(0xd9, 0x77, 0x06),
            error_bg: Color32::from_rgba_unmultiplied(220, 38, 38, 24),
            warn_bg: Color32::from_rgba_unmultiplied(217, 119, 6, 24),
            diff_add_bg: Color32::from_rgba_unmultiplied(5, 150, 105, 28),
            diff_rem_bg: Color32::from_rgba_unmultiplied(220, 38, 38, 24),
            diff_mod_bg: Color32::from_rgba_unmultiplied(217, 119, 6, 24),
            syn_key: Color32::from_rgb(0x1d, 0x4e, 0xd8),
            syn_str: Color32::from_rgb(0x04, 0x78, 0x57),
            syn_num: Color32::from_rgb(0xc2, 0x41, 0x0c),
            syn_bool: Color32::from_rgb(0x6d, 0x28, 0xd9),
            syn_null: Color32::from_rgb(0x64, 0x74, 0x8b),
            syn_kw: Color32::from_rgb(0x1d, 0x4e, 0xd8),
            syn_cmt: Color32::from_rgb(0x64, 0x74, 0x8b),
            syn_ident: Color32::from_rgb(0x0e, 0x74, 0x90),
            syn_ph: Color32::from_rgb(0xbe, 0x18, 0x5d),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

/// 加载系统中文字体作为全局回退，确保 Windows / Linux / macOS 上中文均清晰渲染无方框。
pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let candidates: &[&str] = &[
        // Windows
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
        // Linux (Ubuntu / Debian / Arch / Fedora)
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        // macOS
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
    ];

    for path in candidates {
        if Path::new(path).exists()
            && let Ok(bytes) = std::fs::read(path)
        {
            let font_name = "cjk_system".to_string();
            fonts
                .font_data
                .insert(font_name.clone(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, font_name.clone());
            // 等宽字体优先保留拉丁等宽，中文自动回退到系统 CJK 字体
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push(font_name);
            break;
        }
    }

    ctx.set_fonts(fonts);
}

/// 将调色板应用到 `egui::Context`。
pub fn apply_theme(ctx: &Context, dark: bool) {
    let p = Palette::from_dark(dark);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.bg_app;
    visuals.window_fill = p.bg_card;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_card;
    visuals.override_text_color = Some(p.text_main);

    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_main);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = p.bg_input;
    visuals.widgets.inactive.weak_bg_fill = p.bg_card;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_main);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_main);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = p.primary;
    visuals.widgets.active.weak_bg_fill = p.primary;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(
        p.primary.r(),
        p.primary.g(),
        p.primary.b(),
        if dark { 90 } else { 55 },
    );
    visuals.selection.stroke = Stroke::new(1.0, p.primary);

    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size.y = 28.0;
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(18.0, FontFamily::Proportional),
        );
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
    });
}

pub fn card_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
}

pub fn input_box_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
}

pub fn primary_btn(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(p.primary)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(6)),
    )
}

pub fn secondary_btn(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(p.secondary)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(6)),
    )
}

pub fn danger_btn(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(p.danger)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(6)),
    )
}

pub fn ghost_btn(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(p.text_main))
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(6)),
    )
}

pub fn mini_btn(ui: &mut Ui, p: &Palette, text: &str, accent: bool) -> Response {
    let (bg, fg, stroke) = if accent {
        (
            Color32::from_rgba_unmultiplied(p.primary.r(), p.primary.g(), p.primary.b(), 36),
            p.primary,
            Stroke::new(1.0, p.primary),
        )
    } else {
        (p.bg_input, p.text_muted, Stroke::new(1.0, p.border))
    };
    ui.add(
        Button::new(RichText::new(text).size(12.0).color(fg))
            .fill(bg)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(0.0, 22.0)),
    )
}

pub fn tab_btn(ui: &mut Ui, p: &Palette, text: &str, active: bool) -> Response {
    let (bg, fg, stroke) = if active {
        (p.primary, Color32::WHITE, Stroke::NONE)
    } else {
        (p.bg_input, p.text_muted, Stroke::new(1.0, p.border))
    };
    ui.add(
        Button::new(RichText::new(text).size(12.5).color(fg))
            .fill(bg)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(0.0, 24.0)),
    )
}

pub fn pill(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(fg).strong());
        });
}

pub fn error_banner(ui: &mut Ui, p: &Palette, msg: &str) {
    if msg.is_empty() {
        return;
    }
    Frame::new()
        .fill(p.error_bg)
        .stroke(Stroke::new(1.0, p.danger))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(msg).color(p.danger));
        });
}

pub fn warn_banner(ui: &mut Ui, p: &Palette, msg: &str) {
    if msg.is_empty() {
        return;
    }
    Frame::new()
        .fill(p.warn_bg)
        .stroke(Stroke::new(1.0, p.warning))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("提示：{msg}")).color(p.warning));
        });
}

pub fn counter_text(s: &str, bytes_only: bool) -> String {
    let bytes = s.len();
    if bytes_only {
        format!("{bytes} 字节")
    } else {
        let chars = s.chars().count();
        format!("{chars} 字符 / {bytes} 字节")
    }
}

pub fn mono_multiline(
    ui: &mut Ui,
    id: &str,
    text: &mut String,
    rows: usize,
    placeholder: &str,
    read_only: bool,
) -> Response {
    let min_h = (rows as f32) * 19.0 + 10.0;
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(min_h.max(80.0))
        .show(ui, |ui| {
            let mut te = TextEdit::multiline(text)
                .font(TextStyle::Monospace)
                .desired_rows(rows)
                .desired_width(f32::INFINITY)
                .hint_text(placeholder);
            if read_only {
                te = te.interactive(true);
            }
            ui.add(te)
        })
        .inner
}

pub fn mono_multiline_fill(
    ui: &mut Ui,
    id: &str,
    text: &mut String,
    height: f32,
    placeholder: &str,
) -> Response {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .min_scrolled_height(height)
        .max_height(height)
        .show(ui, |ui| {
            let rows = ((height / 18.0) as usize).max(4);
            ui.add_sized(
                Vec2::new(ui.available_width(), height - 4.0),
                TextEdit::multiline(text)
                    .font(TextStyle::Monospace)
                    .desired_rows(rows)
                    .hint_text(placeholder),
            )
        })
        .inner
}
