use crate::core::preset::{self, KeyPreset};
use crate::ui::panels_crypto::CryptoPanelsState;
use crate::ui::panels_data::DataPanelsState;
use crate::ui::panels_dev::DevPanelsState;
use crate::ui::panels_preset::PresetUiState;
use crate::ui::panels_time::TimePanelsState;
use crate::ui::theme::{Palette, apply_theme, ghost_btn, pill, setup_fonts};
use egui::{
    Align2, Area, Button, CentralPanel, Color32, ColorImage, Context, CornerRadius, Frame, Image,
    Key, Margin, Order, Panel, RichText, ScrollArea, Stroke, TextEdit, TextureHandle,
    TextureOptions, Ui, Vec2,
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolTab {
    Sm2,
    Sm3,
    Sm4,
    Aes,
    Rsa,
    Base64,
    Md5,
    Sha,
    Hex,
    Timestamp,
    Cron,
    Json,
    JsonDiff,
    ConfigConv,
    Regex,
    CaseConv,
    MyBatis,
    SqlFmt,
    UnitConv,
    Presets,
}

struct TabMeta {
    tab: ToolTab,
    group: &'static str,
    nav_label: &'static str,
    badge: &'static str,
    badge_color: Color32,
    title: &'static str,
    desc: &'static str,
    keywords: &'static str,
}

const TAB_METAS: &[TabMeta] = &[
    TabMeta {
        tab: ToolTab::Sm2,
        group: "国密算法",
        nav_label: "SM2",
        badge: "GM",
        badge_color: Color32::from_rgb(0xef, 0x44, 0x44),
        title: "SM2 加解密",
        desc: "国密非对称公私钥加解密",
        keywords: "sm2 c1c3c2 c1c2c3 hex bcd base64 pem",
    },
    TabMeta {
        tab: ToolTab::Sm3,
        group: "国密算法",
        nav_label: "SM3",
        badge: "GM",
        badge_color: Color32::from_rgb(0xef, 0x44, 0x44),
        title: "SM3 摘要",
        desc: "国密 SM3 哈希摘要计算",
        keywords: "sm3 hash digest 256 hex",
    },
    TabMeta {
        tab: ToolTab::Sm4,
        group: "国密算法",
        nav_label: "SM4",
        badge: "GM",
        badge_color: Color32::from_rgb(0xef, 0x44, 0x44),
        title: "SM4 加解密",
        desc: "国密 SM4 对称加解密",
        keywords: "sm4 cbc ecb cfb ofb ctr padding",
    },
    TabMeta {
        tab: ToolTab::Aes,
        group: "国际算法",
        nav_label: "AES",
        badge: "SY",
        badge_color: Color32::from_rgb(0x3b, 0x82, 0xf6),
        title: "AES 加解密",
        desc: "AES 对称加解密",
        keywords: "aes aes-128 aes-192 aes-256 cbc ecb cfb ofb ctr",
    },
    TabMeta {
        tab: ToolTab::Rsa,
        group: "国际算法",
        nav_label: "RSA",
        badge: "AS",
        badge_color: Color32::from_rgb(0x8b, 0x5c, 0xf6),
        title: "RSA 加解密",
        desc: "RSA 非对称加解密（支持分段）",
        keywords: "rsa x509 pkcs8 pkcs1 base64 pem",
    },
    TabMeta {
        tab: ToolTab::Base64,
        group: "摘要与编码",
        nav_label: "Base64",
        badge: "64",
        badge_color: Color32::from_rgb(0x10, 0xb9, 0x81),
        title: "Base64 编解码",
        desc: "Base64 编码与解码",
        keywords: "base64 utf-8 encode decode",
    },
    TabMeta {
        tab: ToolTab::Md5,
        group: "摘要与编码",
        nav_label: "MD5",
        badge: "#",
        badge_color: Color32::from_rgb(0xf5, 0x9e, 0x0b),
        title: "MD5 摘要",
        desc: "计算文本 MD5 摘要",
        keywords: "md5 hash digest 32 hex",
    },
    TabMeta {
        tab: ToolTab::Sha,
        group: "摘要与编码",
        nav_label: "SHA",
        badge: "#",
        badge_color: Color32::from_rgb(0xf5, 0x9e, 0x0b),
        title: "SHA 摘要",
        desc: "计算 SHA 系列哈希摘要",
        keywords: "sha sha1 sha256 sha512 hash",
    },
    TabMeta {
        tab: ToolTab::Hex,
        group: "摘要与编码",
        nav_label: "Hex 编码",
        badge: "0x",
        badge_color: Color32::from_rgb(0x10, 0xb9, 0x81),
        title: "Hex 编解码",
        desc: "文本与 16 进制互转",
        keywords: "hex utf-8 utf-16 ascii iso-8859-1",
    },
    TabMeta {
        tab: ToolTab::Timestamp,
        group: "常用工具",
        nav_label: "时间戳",
        badge: "TS",
        badge_color: Color32::from_rgb(0x06, 0xb6, 0xd4),
        title: "时间戳转换",
        desc: "Unix 时间戳与日期时间互转",
        keywords: "timestamp unix ms us ns utc local",
    },
    TabMeta {
        tab: ToolTab::Cron,
        group: "常用工具",
        nav_label: "Cron 表达式",
        badge: "CR",
        badge_color: Color32::from_rgb(0xec, 0x48, 0x99),
        title: "Cron 表达式",
        desc: "Cron 表达式解析与可视化生成",
        keywords: "cron quartz spring linux schedule",
    },
    TabMeta {
        tab: ToolTab::Json,
        group: "常用工具",
        nav_label: "JSON 美化",
        badge: "{}",
        badge_color: Color32::from_rgb(0xf9, 0x73, 0x16),
        title: "JSON 格式化",
        desc: "JSON 格式化、压缩与树形查看",
        keywords: "json format compress sort escape unescape tree bigint",
    },
    TabMeta {
        tab: ToolTab::JsonDiff,
        group: "常用工具",
        nav_label: "JSON 对比",
        badge: "≠",
        badge_color: Color32::from_rgb(0xa8, 0x55, 0xf7),
        title: "JSON 对比",
        desc: "JSON 并排与语义路径对比",
        keywords: "json diff compare key array",
    },
    TabMeta {
        tab: ToolTab::ConfigConv,
        group: "常用工具",
        nav_label: "配置转换",
        badge: "⇄",
        badge_color: Color32::from_rgb(0x14, 0xb8, 0xa6),
        title: "配置转换",
        desc: "JSON / YAML / Properties 互转",
        keywords: "config yml yaml json properties spring boot",
    },
    TabMeta {
        tab: ToolTab::Regex,
        group: "开发处理",
        nav_label: "正则测试",
        badge: ".*",
        badge_color: Color32::from_rgb(0x63, 0x66, 0xf1),
        title: "正则测试",
        desc: "正则实时匹配、捕获组与替换（Fancy / Rust RE2）",
        keywords: "regexp regex fancy rust re2 replace",
    },
    TabMeta {
        tab: ToolTab::CaseConv,
        group: "开发处理",
        nav_label: "命名转换",
        badge: "Aa",
        badge_color: Color32::from_rgb(0x0e, 0xa5, 0xe9),
        title: "命名转换",
        desc: "多行批量转换 11 种编程命名风格",
        keywords: "case camel pascal snake kebab constant",
    },
    TabMeta {
        tab: ToolTab::MyBatis,
        group: "开发处理",
        nav_label: "MyBatis SQL",
        badge: "MB",
        badge_color: Color32::from_rgb(0xe1, 0x1d, 0x48),
        title: "MyBatis SQL 还原",
        desc: "MyBatis 参数日志还原为可执行 SQL",
        keywords: "mybatis preparing parameters sql log",
    },
    TabMeta {
        tab: ToolTab::SqlFmt,
        group: "开发处理",
        nav_label: "SQL 格式化",
        badge: "SQ",
        badge_color: Color32::from_rgb(0x02, 0x84, 0xc7),
        title: "SQL 格式化",
        desc: "SQL 美化、压缩与语法高亮",
        keywords: "sql format compress minify highlight",
    },
    TabMeta {
        tab: ToolTab::UnitConv,
        group: "开发处理",
        nav_label: "进制与字节",
        badge: "01",
        badge_color: Color32::from_rgb(0x22, 0xc5, 0x5e),
        title: "进制与字节换算",
        desc: "任意精度多进制与存储带宽单位换算",
        keywords: "binary octal decimal hex radix bit byte iec si kib mib gib",
    },
    TabMeta {
        tab: ToolTab::Presets,
        group: "工具管理",
        nav_label: "密钥预设",
        badge: "★",
        badge_color: Color32::from_rgb(0xea, 0xb3, 0x08),
        title: "密钥预设",
        desc: "本地密钥与算法参数预设管理",
        keywords: "preset sm2 sm4 aes rsa json",
    },
];

#[derive(Debug, Clone, Copy)]
enum ToastKind {
    Info,
    Success,
    Error,
}

struct Toast {
    msg: String,
    kind: ToastKind,
    created_at: Instant,
}

const GITHUB_REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");

pub(crate) fn app_version_label() -> String {
    let raw = option_env!("CODETOOLS_VERSION")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(env!("CARGO_PKG_VERSION"));
    if raw.starts_with('v') || raw.starts_with('V') {
        raw.to_string()
    } else {
        format!("v{raw}")
    }
}

pub struct CodeToolsApp {
    pub dark_mode: bool,
    pub current_tab: ToolTab,
    pub nav_search: String,
    brand_texture: Option<TextureHandle>,
    github_texture: Option<TextureHandle>,
    toasts: Vec<Toast>,

    pub preset_store: preset::Store,
    pub presets: Vec<KeyPreset>,
    pub preset_file_path: String,

    pub crypto: CryptoPanelsState,
    pub time: TimePanelsState,
    pub data: DataPanelsState,
    pub dev: DevPanelsState,
    pub preset_ui: PresetUiState,
}

impl CodeToolsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new_with_ctx(&cc.egui_ctx)
    }

    pub fn new_with_ctx(ctx: &Context) -> Self {
        setup_fonts(ctx);
        apply_theme(ctx, true);

        let brand_texture = load_brand_texture(ctx);
        let github_texture = load_github_texture(ctx);
        let preset_store = preset::Store::new();
        let preset_file_path = preset_store.file_path();
        let presets = preset_store.list().unwrap_or_default();

        Self {
            dark_mode: true,
            current_tab: ToolTab::Sm2,
            nav_search: String::new(),
            brand_texture,
            github_texture,
            toasts: Vec::new(),
            preset_store,
            presets,
            preset_file_path,
            crypto: CryptoPanelsState::default(),
            time: TimePanelsState::default(),
            data: DataPanelsState::default(),
            dev: DevPanelsState::default(),
            preset_ui: PresetUiState::default(),
        }
    }

    pub fn toast_ok(&mut self, msg: impl Into<String>) {
        self.push_toast(msg.into(), ToastKind::Success);
    }

    pub fn toast_err(&mut self, msg: impl Into<String>) {
        self.push_toast(msg.into(), ToastKind::Error);
    }

    pub fn toast_info(&mut self, msg: impl Into<String>) {
        self.push_toast(msg.into(), ToastKind::Info);
    }

    fn push_toast(&mut self, msg: String, kind: ToastKind) {
        self.toasts.push(Toast {
            msg,
            kind,
            created_at: Instant::now(),
        });
        if self.toasts.len() > 4 {
            let overflow = self.toasts.len() - 4;
            self.toasts.drain(0..overflow);
        }
    }

    pub fn copy_text(&mut self, ctx: &Context, text: &str, success_msg: &str) {
        if text.is_empty() {
            self.toast_info("没有可复制的内容");
            return;
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(text.to_string());
        }
        ctx.copy_text(text.to_string());
        self.toast_ok(success_msg);
    }

    fn trigger_primary_action(&mut self) {
        match self.current_tab {
            ToolTab::Sm2 => self.run_sm2_encrypt(),
            ToolTab::Sm3 => self.run_sm3(),
            ToolTab::Sm4 => self.run_sm4_encrypt(),
            ToolTab::Aes => self.run_aes_encrypt(),
            ToolTab::Rsa => self.run_rsa_encrypt(),
            ToolTab::Base64 => self.run_base64_encode(),
            ToolTab::Md5 => self.run_md5(),
            ToolTab::Sha => self.run_sha(),
            ToolTab::Hex => self.run_to_hex(),
            ToolTab::Timestamp => self.run_timestamp_to_time(),
            ToolTab::Cron => self.run_cron_parse(false),
            ToolTab::Json => self.run_json_format(),
            ToolTab::JsonDiff => self.run_json_diff(),
            ToolTab::ConfigConv => self.run_config_convert(),
            ToolTab::Regex => self.run_regex_test(false),
            ToolTab::CaseConv => self.run_case_convert(false),
            ToolTab::MyBatis => self.run_mybatis_restore(),
            ToolTab::SqlFmt => self.run_sql_format(),
            ToolTab::UnitConv => self.run_unitconv_primary(false),
            ToolTab::Presets => self.open_new_preset_modal(),
        }
    }

    fn render_sidebar(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        // 品牌头
        const BRAND_ICON_SIZE: f32 = 42.0;
        const GITHUB_BTN_SIZE: f32 = 34.0;
        const GITHUB_ICON_SIZE: f32 = 24.0;

        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), BRAND_ICON_SIZE),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if let Some(tex) = &self.brand_texture {
                    ui.add(
                        Image::new(tex)
                            .fit_to_exact_size(Vec2::splat(BRAND_ICON_SIZE))
                            .corner_radius(CornerRadius::same(10)),
                    );
                }

                let line_gap = 1.5;
                let title_h = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(15.5)));
                let ver_h = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(11.5)));
                let text_h = title_h + line_gap + ver_h;
                let top_pad = ((BRAND_ICON_SIZE - text_h) * 0.5).max(0.0);

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = line_gap;
                    if top_pad > 0.0 {
                        ui.add_space(top_pad);
                    }
                    ui.label(RichText::new("CodeTools").strong().size(15.5));
                    ui.label(
                        RichText::new(app_version_label())
                            .size(11.5)
                            .color(p.text_dim),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::splat(GITHUB_BTN_SIZE), egui::Sense::click());
                    let hovered = resp.hovered();
                    if hovered {
                        ui.painter().rect(
                            rect,
                            CornerRadius::same(8),
                            p.bg_input,
                            Stroke::new(1.0, p.border),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if let Some(tex) = &self.github_texture {
                        let icon_rect =
                            egui::Rect::from_center_size(rect.center(), Vec2::splat(GITHUB_ICON_SIZE));
                        let tint = if hovered { p.text_main } else { p.text_muted };
                        Image::new(tex).tint(tint).paint_at(ui, icon_rect);
                    }
                    let resp = resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(format!("打开 GitHub 项目页面\n{GITHUB_REPO_URL}"));
                    if resp.clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(GITHUB_REPO_URL));
                    }
                });
            },
        );

        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        // 搜索框
        ui.add(
            TextEdit::singleline(&mut self.nav_search)
                .desired_width(f32::INFINITY)
                .hint_text("搜索工具..."),
        );
        ui.add_space(6.0);

        let query = self.nav_search.trim().to_ascii_lowercase();
        let groups = [
            "国密算法",
            "国际算法",
            "摘要与编码",
            "常用工具",
            "开发处理",
            "工具管理",
        ];

        let footer_h = 44.0;
        let scroll_h = (ui.available_height() - footer_h).max(120.0);

        ScrollArea::vertical()
            .id_salt("sidebar_nav_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for grp in groups {
                    let matching: Vec<&TabMeta> = TAB_METAS
                        .iter()
                        .filter(|m| m.group == grp)
                        .filter(|m| {
                            if query.is_empty() {
                                return true;
                            }
                            m.nav_label.to_ascii_lowercase().contains(&query)
                                || m.title.to_ascii_lowercase().contains(&query)
                                || m.desc.to_ascii_lowercase().contains(&query)
                                || m.keywords.contains(&query)
                        })
                        .collect();

                    if matching.is_empty() {
                        continue;
                    }

                    ui.add_space(4.0);
                    ui.label(RichText::new(grp).size(11.0).color(p.text_dim).strong());
                    ui.add_space(2.0);

                    for m in matching {
                        let active = self.current_tab == m.tab;
                        let bg = if active {
                            Color32::from_rgba_unmultiplied(
                                p.primary.r(),
                                p.primary.g(),
                                p.primary.b(),
                                if p.dark { 48 } else { 26 },
                            )
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if active {
                            Stroke::new(1.0, p.primary)
                        } else {
                            Stroke::NONE
                        };
                        let badge_c = if m.tab == ToolTab::CaseConv {
                            Color32::from_rgb(0x0e, 0xa5, 0xe9)
                        } else {
                            m.badge_color
                        };

                        let resp = Frame::new()
                            .fill(bg)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    Frame::new()
                                        .fill(Color32::from_rgba_unmultiplied(
                                            badge_c.r(),
                                            badge_c.g(),
                                            badge_c.b(),
                                            38,
                                        ))
                                        .corner_radius(CornerRadius::same(4))
                                        .inner_margin(Margin::symmetric(4, 1))
                                        .show(ui, |ui| {
                                            ui.add_sized(
                                                [22.0, 16.0],
                                                egui::Label::new(
                                                    RichText::new(m.badge)
                                                        .monospace()
                                                        .size(10.5)
                                                        .strong()
                                                        .color(badge_c),
                                                ),
                                            );
                                        });
                                    let lbl = RichText::new(m.nav_label).size(13.0).color(
                                        if active { p.text_main } else { p.text_muted },
                                    );
                                    ui.label(if active { lbl.strong() } else { lbl });
                                });
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() {
                            self.current_tab = m.tab;
                            if m.tab == ToolTab::Timestamp {
                                self.refresh_common_timestamps();
                            } else if m.tab == ToolTab::Cron {
                                self.run_cron_parse(true);
                            }
                        }
                    }
                }
            });

        // 底部主题切换按钮
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            let lbl = if self.dark_mode {
                "☀ 浅色模式"
            } else {
                "☾ 深色模式"
            };
            if ui
                .add_sized(
                    [ui.available_width(), 30.0],
                    Button::new(RichText::new(lbl).color(p.text_main))
                        .fill(p.bg_input)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                self.dark_mode = !self.dark_mode;
                apply_theme(&ctx, self.dark_mode);
            }
            ui.separator();
        });
    }

    fn render_toasts(&mut self, ctx: &Context, p: &Palette) {
        let now = Instant::now();
        self.toasts
            .retain(|t| now.duration_since(t.created_at) < Duration::from_millis(2600));
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(120));

        Area::new(egui::Id::unique("toast_overlay"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -16.0))
            .order(Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    for t in &self.toasts {
                        let (accent, bg) = match t.kind {
                            ToastKind::Success => (p.secondary, p.bg_card),
                            ToastKind::Error => (p.danger, p.bg_card),
                            ToastKind::Info => (p.primary, p.bg_card),
                        };
                        Frame::new()
                            .fill(bg)
                            .stroke(Stroke::new(1.2, accent))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(14, 8))
                            .show(ui, |ui| {
                                ui.label(RichText::new(&t.msg).color(p.text_main).size(13.0));
                            });
                        ui.add_space(6.0);
                    }
                });
            });
    }

    pub fn render_root(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let p = Palette::from_dark(self.dark_mode);

        // 全局 Ctrl + Enter 快捷执行当前工具主操作
        let ctrl_enter = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Enter));
        if ctrl_enter && !self.preset_ui.edit_modal_open && !self.preset_ui.import_modal_open {
            self.trigger_primary_action();
        }

        // 左侧导航栏
        let sidebar_frame = Frame::new()
            .fill(p.bg_sidebar)
            .stroke(Stroke::new(1.0, p.border))
            .inner_margin(Margin::same(12));
        Panel::left("sidebar_panel")
            .resizable(false)
            .exact_size(226.0)
            .frame(sidebar_frame)
            .show(ui, |ui| {
                self.render_sidebar(ui, &p);
            });

        // 主工作区
        let workspace_frame = Frame::new().fill(p.bg_app).inner_margin(Margin::same(0));
        CentralPanel::default().frame(workspace_frame).show(ui, |ui| {
            // 顶部栏
            let meta = TAB_METAS
                .iter()
                .find(|m| m.tab == self.current_tab)
                .unwrap_or(&TAB_METAS[0]);

            let topbar_frame = Frame::new()
                .fill(p.bg_sidebar)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::symmetric(20, 12));
            Panel::top("topbar_panel")
                .resizable(false)
                .frame(topbar_frame)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(meta.title).strong().size(18.0));
                            ui.label(RichText::new(meta.desc).size(12.5).color(p.text_muted));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            pill(
                                ui,
                                "Ctrl + Enter 执行",
                                p.bg_input,
                                p.text_muted,
                            );
                            if self.current_tab != ToolTab::Presets
                                && ghost_btn(ui, &p, "密钥预设").clicked()
                            {
                                self.current_tab = ToolTab::Presets;
                            }
                        });
                    });
                });

            // 工具面板主体（滚动区）
            let content_frame = Frame::new()
                .fill(p.bg_app)
                .inner_margin(Margin::symmetric(18, 14));
            CentralPanel::default().frame(content_frame).show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt(("main_content_scroll", self.current_tab as u8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        match self.current_tab {
                            ToolTab::Sm2 => self.render_sm2_panel(ui, &p),
                            ToolTab::Sm3 => self.render_sm3_panel(ui, &p),
                            ToolTab::Sm4 => self.render_sm4_panel(ui, &p),
                            ToolTab::Aes => self.render_aes_panel(ui, &p),
                            ToolTab::Rsa => self.render_rsa_panel(ui, &p),
                            ToolTab::Base64 => self.render_base64_panel(ui, &p),
                            ToolTab::Md5 => self.render_md5_panel(ui, &p),
                            ToolTab::Sha => self.render_sha_panel(ui, &p),
                            ToolTab::Hex => self.render_hex_panel(ui, &p),
                            ToolTab::Timestamp => self.render_timestamp_panel(ui, &p),
                            ToolTab::Cron => self.render_cron_panel(ui, &p),
                            ToolTab::Json => self.render_json_panel(ui, &p),
                            ToolTab::JsonDiff => self.render_jsondiff_panel(ui, &p),
                            ToolTab::ConfigConv => self.render_configconv_panel(ui, &p),
                            ToolTab::Regex => self.render_regex_panel(ui, &p),
                            ToolTab::CaseConv => self.render_caseconv_panel(ui, &p),
                            ToolTab::MyBatis => self.render_mybatis_panel(ui, &p),
                            ToolTab::SqlFmt => self.render_sqlfmt_panel(ui, &p),
                            ToolTab::UnitConv => self.render_unitconv_panel(ui, &p),
                            ToolTab::Presets => self.render_presets_panel(ui, &p),
                        }
                    });
            });
        });

        // 预设弹窗 + Toast 通知
        self.render_preset_modals(&ctx, &p);
        self.render_toasts(&ctx, &p);
    }
}

impl eframe::App for CodeToolsApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.render_root(ui);
    }
}

fn load_png_texture(ctx: &Context, name: &str, png_bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(png_bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color_image, TextureOptions::LINEAR))
}

fn load_brand_texture(ctx: &Context) -> Option<TextureHandle> {
    load_png_texture(ctx, "brand_logo", include_bytes!("../../assets/appicon.png"))
}

fn load_github_texture(ctx: &Context) -> Option<TextureHandle> {
    load_png_texture(
        ctx,
        "github_mark",
        include_bytes!("../../assets/github-mark.png"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_headless_render_all_20_tabs_and_modals() {
        let ctx = Context::default();
        let mut app = CodeToolsApp::new_with_ctx(&ctx);
        assert_eq!(app_version_label(), format!("v{}", env!("CARGO_PKG_VERSION")));
        assert_eq!(GITHUB_REPO_URL, "https://github.com/forthedreamhy/codetools");
        assert!(app.brand_texture.is_some());
        assert!(app.github_texture.is_some());
        app.toast_ok("测试通知");

        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1160.0, 780.0),
            )),
            ..Default::default()
        };

        // 预填充各工具示例结果以覆盖高亮、树形、并排 Diff、正则匹配与换算表格等全部分支
        app.data.json_in = r#"{"id":1868482910384729184,"arr":[1,true,null,"ok"]}"#.to_string();
        app.run_json_format();
        app.data.diff_left = r#"{"a":1,"b":2}"#.to_string();
        app.data.diff_right = r#"{"a":1,"b":3,"c":4}"#.to_string();
        app.run_json_diff();
        app.data.conv_in = "server.port=8080\napp.name=CodeTools".to_string();
        app.run_config_convert();
        app.dev.regex_pattern = r"(?<k>\w+)=(?<v>\d+)".to_string();
        app.dev.regex_text = "a=1 b=2".to_string();
        app.dev.regex_replace_tpl = "$<k>:$<v>".to_string();
        app.run_regex_test(true);
        app.dev.case_in = "XMLHttpRequest\nuser_order_id".to_string();
        app.run_case_convert(true);
        app.dev.mb_in = "Preparing: SELECT * FROM t WHERE id = ?\nParameters: 1(Integer)".to_string();
        app.run_mybatis_restore();
        app.dev.sql_in = "select id, name from sys_user where status = 1".to_string();
        app.run_sql_format();
        app.dev.radix_in = "1868482910384729184".to_string();
        app.run_unitconv_primary(true);

        // 渲染全部 20 个工具页（含深浅主题切换）
        for (i, meta) in TAB_METAS.iter().enumerate() {
            app.current_tab = meta.tab;
            app.dark_mode = i % 2 == 0;
            apply_theme(&ctx, app.dark_mode);
            let mut out = ctx.run_ui(input.clone(), |ui| app.render_root(ui));
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty(), "empty shapes for tab {:?}", meta.tab);
        }

        // 额外覆盖树形 JSON、差异路径、正则替换与字节换算子视图
        app.current_tab = ToolTab::Json;
        app.data.json_view = crate::ui::panels_data::JsonViewMode::Tree;
        let mut out = ctx.run_ui(input.clone(), |ui| app.render_root(ui));
        out.textures_delta.clear();

        app.current_tab = ToolTab::JsonDiff;
        app.data.diff_view = crate::ui::panels_data::DiffViewMode::Changes;
        let mut out = ctx.run_ui(input.clone(), |ui| app.render_root(ui));
        out.textures_delta.clear();

        app.current_tab = ToolTab::Regex;
        app.dev.regex_right_tab = crate::ui::panels_dev::RegexRightTab::Replace;
        let mut out = ctx.run_ui(input.clone(), |ui| app.render_root(ui));
        out.textures_delta.clear();

        app.current_tab = ToolTab::UnitConv;
        app.dev.unit_mode = crate::ui::panels_dev::UnitMode::Bytes;
        app.dev.byte_in = "1024".to_string();
        app.run_unitconv_primary(true);
        let mut out = ctx.run_ui(input.clone(), |ui| app.render_root(ui));
        out.textures_delta.clear();

        // 渲染新增/编辑预设弹窗与导入弹窗
        app.open_new_preset_modal();
        app.preset_ui.import_modal_open = true;
        input.time = Some(1.0);
        let mut modal_out = ctx.run_ui(input, |ui| app.render_root(ui));
        modal_out.textures_delta.clear();
        assert!(!modal_out.shapes.is_empty());
    }

    fn find_texture_rect(
        shapes: &[egui::epaint::ClippedShape],
        target: egui::TextureId,
    ) -> Option<egui::Rect> {
        fn walk(shape: &egui::Shape, target: egui::TextureId) -> Option<egui::Rect> {
            match shape {
                egui::Shape::Rect(r) if r.fill_texture_id() == target => Some(r.rect),
                egui::Shape::Mesh(mesh) if mesh.texture_id == target => Some(mesh.calc_bounds()),
                egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, target)),
                _ => None,
            }
        }
        shapes.iter().find_map(|cs| walk(&cs.shape, target))
    }

    fn find_text_rect(
        shapes: &[egui::epaint::ClippedShape],
        target: &str,
    ) -> Option<egui::Rect> {
        fn walk(shape: &egui::Shape, target: &str) -> Option<egui::Rect> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == target => {
                    Some(t.galley.rect.translate(t.pos.to_vec2()))
                }
                egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, target)),
                _ => None,
            }
        }
        shapes.iter().find_map(|cs| walk(&cs.shape, target))
    }

    #[test]
    fn test_sidebar_github_button_layout_and_click() {
        let ctx = Context::default();
        let mut app = CodeToolsApp::new_with_ctx(&ctx);
        let brand_id = app.brand_texture.as_ref().unwrap().id();
        let gh_id = app.github_texture.as_ref().unwrap().id();

        let base_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1160.0, 780.0),
            )),
            ..Default::default()
        };

        // 首帧完成布局，第二帧校验稳定后的位置
        for _ in 0..2 {
            let mut out = ctx.run_ui(base_input.clone(), |ui| app.render_root(ui));
            out.textures_delta.clear();
        }
        let mut layout_out = ctx.run_ui(base_input.clone(), |ui| app.render_root(ui));
        layout_out.textures_delta.clear();

        let brand_rect = find_texture_rect(&layout_out.shapes, brand_id)
            .expect("brand logo mesh should be painted");
        let gh_rect = find_texture_rect(&layout_out.shapes, gh_id)
            .expect("github icon mesh should be painted");
        let title_rect = find_text_rect(&layout_out.shapes, "CodeTools")
            .expect("CodeTools title text should be painted");
        let ver_text = app_version_label();
        let ver_rect = find_text_rect(&layout_out.shapes, &ver_text)
            .expect("version text should be painted");

        assert!((brand_rect.height() - 42.0).abs() <= 0.5, "brand={brand_rect:?}");
        assert!((gh_rect.height() - 24.0).abs() <= 0.5, "gh={gh_rect:?}");

        // CodeTools 与版本号整体严格落在左侧品牌图标高度范围内
        assert!(
            title_rect.min.y >= brand_rect.min.y - 0.5 && ver_rect.max.y <= brand_rect.max.y + 0.5,
            "brand texts should stay within brand icon vertical bounds: brand={brand_rect:?}, title={title_rect:?}, ver={ver_rect:?}"
        );

        // GitHub 图标位于侧边栏品牌头右侧且与品牌图标垂直居中对齐
        assert!(
            gh_rect.min.x > brand_rect.max.x + 80.0 && gh_rect.max.x <= 220.0,
            "unexpected github icon x range: brand={brand_rect:?}, gh={gh_rect:?}"
        );
        assert!(
            (gh_rect.center().y - brand_rect.center().y).abs() <= 1.0,
            "github icon should align vertically with brand header: brand={brand_rect:?}, gh={gh_rect:?}"
        );

        // 模拟鼠标按下并抬起，验证触发打开 GitHub 仓库页面命令
        let center = gh_rect.center();
        let mut down_input = base_input.clone();
        down_input.events = vec![
            egui::Event::PointerMoved(center),
            egui::Event::PointerButton {
                pos: center,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        let mut down_out = ctx.run_ui(down_input, |ui| app.render_root(ui));
        down_out.textures_delta.clear();

        let mut up_input = base_input;
        up_input.events = vec![
            egui::Event::PointerMoved(center),
            egui::Event::PointerButton {
                pos: center,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        let mut up_out = ctx.run_ui(up_input, |ui| app.render_root(ui));
        up_out.textures_delta.clear();

        let opened = up_out.platform_output.commands.iter().any(|cmd| {
            matches!(
                cmd,
                egui::OutputCommand::OpenUrl(url) if url.url == GITHUB_REPO_URL
            )
        });
        assert!(
            opened,
            "clicking github icon should open {GITHUB_REPO_URL}, got commands: {:?}",
            up_out.platform_output.commands
        );
    }
}
