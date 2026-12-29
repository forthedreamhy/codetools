use crate::core::{
    casetool,
    regextool::{self, RegexEngine},
    sqltool, unitconv,
};
use crate::ui::app::{CodeToolsApp, ToolTab};
use crate::ui::highlight::{highlight_regex_matches, highlight_sql_text};
use crate::ui::theme::{
    Palette, card_frame, counter_text, error_banner, ghost_btn, input_box_frame, mini_btn,
    mono_multiline_fill, pill, primary_btn, secondary_btn, tab_btn, warn_banner,
};
use egui::{Color32, ComboBox, RichText, ScrollArea, TextEdit, TextStyle, Ui};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexRightTab {
    Matches,
    Replace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlViewMode {
    Highlight,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitMode {
    Radix,
    Bytes,
}

pub struct DevPanelsState {
    // Regex
    pub regex_pattern: String,
    pub regex_flag_g: bool,
    pub regex_flag_i: bool,
    pub regex_flag_m: bool,
    pub regex_flag_s: bool,
    pub regex_engine: RegexEngine,
    pub regex_text: String,
    pub regex_replace_tpl: String,
    pub regex_right_tab: RegexRightTab,
    pub regex_error: String,
    pub regex_result: Option<regextool::TestResult>,

    // Case Converter
    pub case_in: String,
    pub case_error: String,
    pub case_result: Option<casetool::ConvertResult>,

    // MyBatis SQL
    pub mb_in: String,
    pub mb_out: String,
    pub mb_out_lines: usize,
    pub mb_out_bytes: usize,
    pub mb_count: usize,
    pub mb_format: bool,
    pub mb_kw_case: String,
    pub mb_indent: String,
    pub mb_view: SqlViewMode,
    pub mb_error: String,
    pub mb_warning: String,

    // SQL Formatter
    pub sql_in: String,
    pub sql_out: String,
    pub sql_out_lines: usize,
    pub sql_out_bytes: usize,
    pub sql_kw_case: String,
    pub sql_indent: String,
    pub sql_remove_comments: bool,
    pub sql_view: SqlViewMode,
    pub sql_error: String,

    // Unit Converter
    pub unit_mode: UnitMode,
    pub unit_error: String,
    pub radix_in: String,
    pub radix_base: u32,
    pub radix_result: Option<unitconv::RadixResult>,
    pub byte_in: String,
    pub byte_unit: String,
    pub byte_result: Option<unitconv::ByteUnitResult>,
}

impl Default for DevPanelsState {
    fn default() -> Self {
        Self {
            regex_pattern: String::new(),
            regex_flag_g: true,
            regex_flag_i: false,
            regex_flag_m: true,
            regex_flag_s: false,
            regex_engine: RegexEngine::Fancy,
            regex_text: String::new(),
            regex_replace_tpl: String::new(),
            regex_right_tab: RegexRightTab::Matches,
            regex_error: String::new(),
            regex_result: None,

            case_in: String::new(),
            case_error: String::new(),
            case_result: None,

            mb_in: String::new(),
            mb_out: String::new(),
            mb_out_lines: 0,
            mb_out_bytes: 0,
            mb_count: 0,
            mb_format: true,
            mb_kw_case: "upper".to_string(),
            mb_indent: "2".to_string(),
            mb_view: SqlViewMode::Highlight,
            mb_error: String::new(),
            mb_warning: String::new(),

            sql_in: String::new(),
            sql_out: String::new(),
            sql_out_lines: 0,
            sql_out_bytes: 0,
            sql_kw_case: "upper".to_string(),
            sql_indent: "2".to_string(),
            sql_remove_comments: true,
            sql_view: SqlViewMode::Highlight,
            sql_error: String::new(),

            unit_mode: UnitMode::Radix,
            unit_error: String::new(),
            radix_in: String::new(),
            radix_base: 10,
            radix_result: None,
            byte_in: String::new(),
            byte_unit: "MiB".to_string(),
            byte_result: None,
        }
    }
}

struct RegexPresetDef {
    key: &'static str,
    label: &'static str,
    pattern: &'static str,
    flags: &'static str,
    text: &'static str,
    replace: &'static str,
}

const REGEX_PRESETS: &[RegexPresetDef] = &[
    RegexPresetDef {
        key: "email",
        label: "邮箱",
        pattern: r"(?<user>[\w.+-]+)@(?<domain>[\w-]+(?:\.[\w-]+)+)",
        flags: "g",
        text: "联系邮箱：admin@example.com，技术支持 dev.ops+01@sub.company.cn，非法：test@invalid",
        replace: "$<user> [at] $<domain>",
    },
    RegexPresetDef {
        key: "phone",
        label: "手机号",
        pattern: r"(?<!\d)(1[3-9]\d)(\d{4})(\d{4})(?!\d)",
        flags: "g",
        text: "测试手机号：13812345678、19987654321，订单号 138123456789012 不应匹配",
        replace: "$1****$3",
    },
    RegexPresetDef {
        key: "ipv4",
        label: "IPv4",
        pattern: r"\b(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\b",
        flags: "g",
        text: "节点列表：10.0.0.1、192.168.1.254、27.196.51.69，非法 999.1.2.3",
        replace: "[IP:$&]",
    },
    RegexPresetDef {
        key: "url",
        label: "URL",
        pattern: r"https?://[\w.-]+(?::\d+)?(?:/[\w./?%&=#-]*)?",
        flags: "gi",
        text: "访问 https://api.example.com:8443/v1/users?active=true 或 http://127.0.0.1:8080/health",
        replace: "<$&>",
    },
    RegexPresetDef {
        key: "date",
        label: "日期时间",
        pattern: r"(?<year>\d{4})-(?<month>0[1-9]|1[0-2])-(?<day>0[1-9]|[12]\d|3[01])(?:\s+(?<time>\d{2}:\d{2}:\d{2}))?",
        flags: "g",
        text: "创建时间 2026-12-16 12:30:00，截止日期 2026-12-31，非法 2026-13-40",
        replace: "$<year>/$<month>/$<day>",
    },
    RegexPresetDef {
        key: "chinese",
        label: "中文字符",
        pattern: r"[\u4e00-\u9fa5]+",
        flags: "g",
        text: "CodeTools 是一款纯 Rust + egui 开发者桌面工具箱 v1.0",
        replace: "【$&】",
    },
    RegexPresetDef {
        key: "idcard",
        label: "身份证号",
        pattern: r"\b[1-9]\d{5}(?:19|20)\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\d|3[01])\d{3}[\dXx]\b",
        flags: "g",
        text: "样例证件：11010519900101123X，测试 430102200012310025",
        replace: "******",
    },
    RegexPresetDef {
        key: "uuid",
        label: "UUID",
        pattern: r"\b[0-9a-f]{8}-[0-9a-f]{4}-[1-7][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\b",
        flags: "gi",
        text: "traceId=0fe5f319-c522-4451-adea-1ddfe2981634, span=a7519fcb-dab7-4a0b-92a3-92d6a4db71e7",
        replace: "<UUID>",
    },
    RegexPresetDef {
        key: "kv",
        label: "Key=Value 提取",
        pattern: r"([a-zA-Z_][\w.-]*)\s*=\s*([^\s,;]+)",
        flags: "g",
        text: "host=127.0.0.1, port=3306; env=prod, app.name=CodeTools",
        replace: "\"$1\": \"$2\"",
    },
];

impl CodeToolsApp {
    // ==================== 正则测试 ====================

    fn current_regex_flags(&self) -> String {
        let mut f = String::new();
        if self.dev.regex_flag_g {
            f.push('g');
        }
        if self.dev.regex_flag_i {
            f.push('i');
        }
        if self.dev.regex_flag_m {
            f.push('m');
        }
        if self.dev.regex_flag_s {
            f.push('s');
        }
        f
    }

    pub fn run_regex_test(&mut self, silent: bool) {
        if self.dev.regex_pattern.is_empty() {
            self.dev.regex_error.clear();
            self.dev.regex_result = None;
            if !silent {
                self.toast_info("请输入正则表达式");
            }
            return;
        }
        let t0 = Instant::now();
        let flags = self.current_regex_flags();
        match regextool::test_regex(
            &self.dev.regex_pattern,
            &flags,
            &self.dev.regex_text,
            &self.dev.regex_replace_tpl,
            self.dev.regex_engine,
        ) {
            Ok(res) => {
                let cnt = res.match_count;
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                self.dev.regex_error.clear();
                self.dev.regex_result = Some(res);
                if !silent {
                    let eng = match self.dev.regex_engine {
                        RegexEngine::Fancy => "Fancy",
                        RegexEngine::Rust => "Rust RE2",
                    };
                    self.toast_ok(format!("{eng} 匹配完成：共 {cnt} 处 ({ms:.1} ms)"));
                }
            }
            Err(e) => {
                self.dev.regex_error = e.clone();
                self.dev.regex_result = None;
                if !silent {
                    self.toast_err(e);
                }
            }
        }
    }

    pub fn render_regex_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut trigger_run: Option<bool> = None; // Some(silent)
        let mut preset_key: Option<&str> = None;
        let mut do_clear = false;

        // 顶部正则栏 + 模板
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("/").monospace().size(16.0).color(p.text_dim));
                if ui
                    .add(
                        TextEdit::singleline(&mut self.dev.regex_pattern)
                            .font(TextStyle::Monospace)
                            .desired_width(290.0)
                            .hint_text("输入正则表达式"),
                    )
                    .changed()
                {
                    trigger_run = Some(true);
                }
                ui.label(RichText::new("/").monospace().size(16.0).color(p.text_dim));

                if ui.checkbox(&mut self.dev.regex_flag_g, "g").changed()
                    || ui.checkbox(&mut self.dev.regex_flag_i, "i").changed()
                    || ui.checkbox(&mut self.dev.regex_flag_m, "m").changed()
                    || ui.checkbox(&mut self.dev.regex_flag_s, "s").changed()
                {
                    trigger_run = Some(true);
                }

                let prev_eng = self.dev.regex_engine;
                ComboBox::from_id_salt("regex_engine_combo")
                    .width(155.0)
                    .selected_text(match self.dev.regex_engine {
                        RegexEngine::Fancy => "Fancy (支持前后瞻)",
                        RegexEngine::Rust => "Rust (RE2 线性时间)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.dev.regex_engine,
                            RegexEngine::Fancy,
                            "Fancy (支持前后瞻)",
                        );
                        ui.selectable_value(
                            &mut self.dev.regex_engine,
                            RegexEngine::Rust,
                            "Rust (RE2 线性时间)",
                        );
                    });
                if self.dev.regex_engine != prev_eng {
                    trigger_run = Some(true);
                }

                if primary_btn(ui, p, "测试").clicked() {
                    trigger_run = Some(false);
                }
                if ghost_btn(ui, p, "示例").clicked() {
                    preset_key = Some("email");
                }
                if ghost_btn(ui, p, "清空").clicked() {
                    do_clear = true;
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("常用模板：").size(12.0).color(p.text_muted));
                for pr in REGEX_PRESETS {
                    if mini_btn(ui, p, pr.label, false).clicked() {
                        preset_key = Some(pr.key);
                    }
                }
            });
        });

        if !self.dev.regex_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.dev.regex_error);
        }

        ui.add_space(8.0);
        let avail_h = (ui.available_height() - 48.0).max(340.0);

        ui.columns(2, |cols| {
            // 左：测试文本 + 高亮预览
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("测试文本").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.dev.regex_text.clone(), "已复制测试文本"));
                        }
                        ui.label(
                            RichText::new(counter_text(&self.dev.regex_text, false))
                                .size(12.0)
                                .color(p.text_dim),
                        );
                    });
                });
                let half_h = (avail_h - 46.0) * 0.48;
                if mono_multiline_fill(
                    ui,
                    "regex_text_in",
                    &mut self.dev.regex_text,
                    half_h,
                    "输入测试文本",
                )
                .changed()
                {
                    trigger_run = Some(true);
                }

                ui.add_space(8.0);
                let cnt = self
                    .dev
                    .regex_result
                    .as_ref()
                    .map(|r| r.match_count)
                    .unwrap_or(0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("高亮预览").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        pill(
                            ui,
                            &format!("{cnt} 处匹配"),
                            Color32::from_rgba_unmultiplied(59, 130, 246, 36),
                            p.primary,
                        );
                    });
                });
                input_box_frame(p).show(ui, |ui| {
                    ScrollArea::both()
                        .id_salt("regex_hl_scroll")
                        .min_scrolled_height(half_h - 14.0)
                        .max_height(half_h - 14.0)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            if let Some(res) = &self.dev.regex_result {
                                let job = highlight_regex_matches(&self.dev.regex_text, &res.matches, p);
                                ui.label(job);
                            } else {
                                ui.label(RichText::new("暂无高亮结果").color(p.text_dim));
                            }
                        });
                });
            });

            // 右：匹配与捕获组 / 替换测试
            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    if tab_btn(
                        ui,
                        p,
                        "匹配与捕获组",
                        self.dev.regex_right_tab == RegexRightTab::Matches,
                    )
                    .clicked()
                    {
                        self.dev.regex_right_tab = RegexRightTab::Matches;
                    }
                    if tab_btn(
                        ui,
                        p,
                        "替换测试",
                        self.dev.regex_right_tab == RegexRightTab::Replace,
                    )
                    .clicked()
                    {
                        self.dev.regex_right_tab = RegexRightTab::Replace;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", true).clicked()
                            && let Some(res) = &self.dev.regex_result
                        {
                            let txt = match self.dev.regex_right_tab {
                                RegexRightTab::Matches => res
                                    .matches
                                    .iter()
                                    .map(|m| m.value.as_str())
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                                RegexRightTab::Replace => res.replaced.clone(),
                            };
                            copy_req = Some((txt, "已复制正则结果"));
                        }
                    });
                });
                ui.add_space(6.0);

                match self.dev.regex_right_tab {
                    RegexRightTab::Matches => {
                        input_box_frame(p).show(ui, |ui| {
                            ScrollArea::vertical()
                                .id_salt("regex_matches_scroll")
                                .min_scrolled_height(avail_h - 32.0)
                                .max_height(avail_h - 32.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    if let Some(res) = &self.dev.regex_result {
                                        if res.matches.is_empty() {
                                            ui.label(RichText::new("未找到匹配项").color(p.text_dim));
                                        } else {
                                            if res.truncated {
                                                warn_banner(ui, p, "匹配数量超过 2000，仅展示前 2000 条");
                                                ui.add_space(4.0);
                                            }
                                            for m in &res.matches {
                                                card_frame(p).show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal_wrapped(|ui| {
                                                        pill(
                                                            ui,
                                                            &format!("#{}", m.index),
                                                            Color32::from_rgba_unmultiplied(59, 130, 246, 36),
                                                            p.primary,
                                                        );
                                                        ui.label(
                                                            RichText::new(&m.value)
                                                                .monospace()
                                                                .strong()
                                                                .color(p.secondary),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!("[{}, {})", m.start, m.end))
                                                                .monospace()
                                                                .size(11.5)
                                                                .color(p.text_dim),
                                                        );
                                                    });
                                                    for g in &m.groups {
                                                        let name_part = if g.name.is_empty() {
                                                            format!("组 ${}", g.index)
                                                        } else {
                                                            format!("组 ${} ({})", g.index, g.name)
                                                        };
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                RichText::new(name_part)
                                                                    .size(12.0)
                                                                    .color(p.text_muted),
                                                            );
                                                            if g.matched {
                                                                ui.label(
                                                                    RichText::new(&g.value)
                                                                        .monospace()
                                                                        .color(p.text_main),
                                                                );
                                                            } else {
                                                                ui.label(
                                                                    RichText::new("(未参与匹配)")
                                                                        .size(12.0)
                                                                        .color(p.text_dim),
                                                                );
                                                            }
                                                        });
                                                    }
                                                });
                                                ui.add_space(4.0);
                                            }
                                        }
                                    } else {
                                        ui.label(RichText::new("暂无匹配结果").color(p.text_dim));
                                    }
                                });
                        });
                    }
                    RegexRightTab::Replace => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("替换为").color(p.text_muted));
                            if ui
                                .add(
                                    TextEdit::singleline(&mut self.dev.regex_replace_tpl)
                                        .font(TextStyle::Monospace)
                                        .desired_width(f32::INFINITY)
                                        .hint_text("替换模板，如 $1、$&、$<name>"),
                                )
                                .changed()
                            {
                                trigger_run = Some(true);
                            }
                        });
                        ui.add_space(6.0);
                        let mut replaced = self
                            .dev
                            .regex_result
                            .as_ref()
                            .map(|r| r.replaced.clone())
                            .unwrap_or_default();
                        mono_multiline_fill(
                            ui,
                            "regex_replace_out",
                            &mut replaced,
                            avail_h - 62.0,
                            "替换结果",
                        );
                    }
                }
            });
        });

        if let Some(key) = preset_key
            && let Some(pr) = REGEX_PRESETS.iter().find(|x| x.key == key)
        {
            self.dev.regex_pattern = pr.pattern.to_string();
            self.dev.regex_text = pr.text.to_string();
            self.dev.regex_replace_tpl = pr.replace.to_string();
            self.dev.regex_flag_g = pr.flags.contains('g');
            self.dev.regex_flag_i = pr.flags.contains('i');
            self.dev.regex_flag_m = pr.flags.contains('m');
            self.dev.regex_flag_s = pr.flags.contains('s');
            if key == "phone" && self.dev.regex_engine == RegexEngine::Rust {
                self.dev.regex_engine = RegexEngine::Fancy;
            }
            trigger_run = Some(false);
        }
        if do_clear {
            self.dev.regex_pattern.clear();
            self.dev.regex_text.clear();
            self.dev.regex_replace_tpl.clear();
            self.dev.regex_error.clear();
            self.dev.regex_result = None;
        }
        if let Some(silent) = trigger_run {
            self.run_regex_test(silent);
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== 命名转换 ====================

    pub fn run_case_convert(&mut self, silent: bool) {
        if self.dev.case_in.trim().is_empty() {
            self.dev.case_error.clear();
            self.dev.case_result = None;
            if !silent {
                self.toast_info("请输入需要转换的变量名");
            }
            return;
        }
        let t0 = Instant::now();
        match casetool::convert(&self.dev.case_in) {
            Ok(res) => {
                let lc = res.line_count;
                self.dev.case_error.clear();
                self.dev.case_result = Some(res);
                if !silent {
                    self.toast_ok(format!(
                        "已转换 {lc} 行 ({:.1} ms)",
                        t0.elapsed().as_secs_f64() * 1000.0
                    ));
                }
            }
            Err(e) => {
                self.dev.case_error = e.clone();
                self.dev.case_result = None;
                if !silent {
                    self.toast_err(e);
                }
            }
        }
    }

    pub fn render_caseconv_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, String)> = None;
        let mut run_flag: Option<bool> = None;

        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                if primary_btn(ui, p, "转换").clicked() {
                    run_flag = Some(false);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        self.dev.case_in.clear();
                        self.dev.case_error.clear();
                        self.dev.case_result = None;
                    }
                    if ghost_btn(ui, p, "示例").clicked() {
                        self.dev.case_in = "user_order_id\nXMLHttpRequest\nspring.datasource.max-pool-size\nGetHTTP2ResponseBody".to_string();
                        run_flag = Some(false);
                    }
                });
            });
        });

        if !self.dev.case_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.dev.case_error);
        }

        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("输入文本（支持多行批量）").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "复制", false).clicked() {
                        copy_req = Some((self.dev.case_in.clone(), "已复制输入文本".to_string()));
                    }
                    ui.label(
                        RichText::new(counter_text(&self.dev.case_in, false))
                            .size(12.0)
                            .color(p.text_dim),
                    );
                });
            });
            if mono_multiline_fill(
                ui,
                "case_in_editor",
                &mut self.dev.case_in,
                96.0,
                "每行输入一个变量名，如 user_order_id",
            )
            .changed()
            {
                run_flag = Some(true);
            }
        });

        ui.add_space(8.0);
        if let Some(res) = &self.dev.case_result {
            let items = &res.items;
            for chunk in items.chunks(2) {
                ui.columns(2, |cols| {
                    for (ci, item) in chunk.iter().enumerate() {
                        card_frame(p).show(&mut cols[ci], |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&item.label).strong().size(13.0));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if mini_btn(ui, p, "复制", true).clicked() {
                                            copy_req = Some((
                                                item.value.clone(),
                                                format!("已复制 {}", item.label),
                                            ));
                                        }
                                    },
                                );
                            });
                            ui.add_space(4.0);
                            input_box_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(&item.value)
                                        .monospace()
                                        .color(p.primary),
                                );
                            });
                        });
                    }
                });
                ui.add_space(6.0);
            }
        } else {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("输入内容后实时转换为 11 种命名风格").color(p.text_dim));
            });
        }

        if let Some(silent) = run_flag {
            self.run_case_convert(silent);
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, &msg);
        }
    }

    // ==================== MyBatis 日志 SQL 还原 ====================

    pub fn run_mybatis_restore(&mut self) {
        let t0 = Instant::now();
        let d = &self.dev;
        match sqltool::restore_mybatis(&d.mb_in, d.mb_format, &d.mb_kw_case, &d.mb_indent) {
            Ok(res) => {
                let cnt = res.count;
                self.dev.mb_error.clear();
                self.dev.mb_warning = res.warning;
                self.dev.mb_out = res.output;
                self.dev.mb_out_lines = res.lines;
                self.dev.mb_out_bytes = res.bytes;
                self.dev.mb_count = cnt;
                self.toast_ok(format!(
                    "已还原 {cnt} 条 SQL ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => {
                self.dev.mb_error = e.clone();
                self.dev.mb_warning.clear();
                self.toast_err(e);
            }
        }
    }

    pub fn render_mybatis_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut do_restore = false;
        let mut do_send_sqlfmt = false;
        let mut do_sample = false;
        let mut do_clear = false;

        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, p, "还原 SQL").clicked() {
                    do_restore = true;
                }
                if ui.checkbox(&mut self.dev.mb_format, "自动美化").changed()
                    && !self.dev.mb_in.trim().is_empty()
                {
                    do_restore = true;
                }
                let prev_kw = self.dev.mb_kw_case.clone();
                kw_case_combo(ui, "mb_kw_combo", &mut self.dev.mb_kw_case);
                if self.dev.mb_kw_case != prev_kw && !self.dev.mb_in.trim().is_empty() {
                    do_restore = true;
                }
                let prev_ind = self.dev.mb_indent.clone();
                ComboBox::from_id_salt("mb_indent_combo")
                    .width(84.0)
                    .selected_text(if self.dev.mb_indent == "4" {
                        "4 空格"
                    } else {
                        "2 空格"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.dev.mb_indent, "2".into(), "2 空格");
                        ui.selectable_value(&mut self.dev.mb_indent, "4".into(), "4 空格");
                    });
                if self.dev.mb_indent != prev_ind && !self.dev.mb_in.trim().is_empty() {
                    do_restore = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        do_clear = true;
                    }
                    if ghost_btn(ui, p, "示例").clicked() {
                        do_sample = true;
                    }
                    if ghost_btn(ui, p, "去 SQL 格式化").clicked() {
                        do_send_sqlfmt = true;
                    }
                });
            });
        });

        if !self.dev.mb_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.dev.mb_error);
        }
        if !self.dev.mb_warning.is_empty() {
            ui.add_space(6.0);
            warn_banner(ui, p, &self.dev.mb_warning);
        }

        ui.add_space(8.0);
        let pane_h = (ui.available_height() - 48.0).max(360.0);

        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("MyBatis 日志").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.dev.mb_in.clone(), "已复制日志内容"));
                        }
                        ui.label(
                            RichText::new(counter_text(&self.dev.mb_in, false))
                                .size(12.0)
                                .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                mono_multiline_fill(
                    ui,
                    "mb_in_editor",
                    &mut self.dev.mb_in,
                    pane_h,
                    "粘贴含 Preparing / Parameters 的日志",
                );
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal_wrapped(|ui| {
                    if tab_btn(ui, p, "高亮 SQL", self.dev.mb_view == SqlViewMode::Highlight)
                        .clicked()
                    {
                        self.dev.mb_view = SqlViewMode::Highlight;
                    }
                    if tab_btn(ui, p, "纯文本", self.dev.mb_view == SqlViewMode::Raw).clicked() {
                        self.dev.mb_view = SqlViewMode::Raw;
                    }
                    if self.dev.mb_count > 0 {
                        pill(
                            ui,
                            &format!("共 {} 条 SQL", self.dev.mb_count),
                            Color32::from_rgba_unmultiplied(16, 185, 129, 36),
                            p.secondary,
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", true).clicked() {
                            copy_req = Some((self.dev.mb_out.clone(), "已复制还原后的 SQL"));
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} 行 / {} 字节",
                                self.dev.mb_out_lines, self.dev.mb_out_bytes
                            ))
                            .size(12.0)
                            .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                render_sql_output_body(
                    ui,
                    p,
                    "mb_out",
                    &mut self.dev.mb_out,
                    self.dev.mb_view,
                    pane_h,
                    "点击「还原 SQL」或按 Ctrl + Enter",
                );
            });
        });

        if do_sample {
            self.dev.mb_in = "2026-12-16 10:20:30.123 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - ==>  Preparing: SELECT u.id, u.user_name, u.status, u.ext_json FROM sys_user u WHERE u.tenant_id = ? AND u.user_name LIKE ? AND u.create_time >= ? AND u.deleted_by IS ? AND u.ext_json = ? ORDER BY u.id DESC LIMIT ?\n2026-12-16 10:20:30.124 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - ==> Parameters: 1001(Long), %O'Brien%(String), 2026-12-01 00:00:00(Timestamp), null, {\"role\": \"admin\", \"tags\": [\"a,b\", \"c(1)\"]}(String), 20(Integer)\n2026-12-16 10:20:30.130 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - <==      Total: 3".to_string();
            do_restore = true;
        }
        if do_clear {
            self.dev.mb_in.clear();
            self.dev.mb_out.clear();
            self.dev.mb_out_lines = 0;
            self.dev.mb_out_bytes = 0;
            self.dev.mb_count = 0;
            self.dev.mb_error.clear();
            self.dev.mb_warning.clear();
        }
        if do_send_sqlfmt {
            if self.dev.mb_out.is_empty() {
                self.toast_info("请先还原 SQL");
            } else {
                self.dev.sql_in = self.dev.mb_out.clone();
                self.current_tab = ToolTab::SqlFmt;
                self.run_sql_format();
            }
        }
        if do_restore {
            self.run_mybatis_restore();
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== SQL 格式化与压缩 ====================

    pub fn run_sql_format(&mut self) {
        let t0 = Instant::now();
        match sqltool::format(&self.dev.sql_in, &self.dev.sql_indent, &self.dev.sql_kw_case) {
            Ok(res) => {
                self.dev.sql_error.clear();
                self.dev.sql_out = res.output;
                self.dev.sql_out_lines = res.lines;
                self.dev.sql_out_bytes = res.bytes;
                self.toast_ok(format!(
                    "SQL 美化完成 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => {
                self.dev.sql_error = e.clone();
                self.toast_err(e);
            }
        }
    }

    pub fn run_sql_compress(&mut self) {
        let t0 = Instant::now();
        match sqltool::compress(&self.dev.sql_in, self.dev.sql_remove_comments) {
            Ok(res) => {
                self.dev.sql_error.clear();
                self.dev.sql_out = res.output;
                self.dev.sql_out_lines = res.lines;
                self.dev.sql_out_bytes = res.bytes;
                self.toast_ok(format!(
                    "SQL 压缩完成 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => {
                self.dev.sql_error = e.clone();
                self.toast_err(e);
            }
        }
    }

    pub fn render_sqlfmt_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut action: Option<&str> = None;

        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, p, "美化").clicked() {
                    action = Some("format");
                }
                if secondary_btn(ui, p, "压缩").clicked() {
                    action = Some("compress");
                }
                let prev_kw = self.dev.sql_kw_case.clone();
                kw_case_combo(ui, "sql_kw_combo", &mut self.dev.sql_kw_case);
                if self.dev.sql_kw_case != prev_kw && !self.dev.sql_in.trim().is_empty() {
                    action = Some("format");
                }
                let prev_ind = self.dev.sql_indent.clone();
                ComboBox::from_id_salt("sql_indent_combo")
                    .width(92.0)
                    .selected_text(match self.dev.sql_indent.as_str() {
                        "4" => "4 空格",
                        "tab" => "Tab 缩进",
                        _ => "2 空格",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.dev.sql_indent, "2".into(), "2 空格");
                        ui.selectable_value(&mut self.dev.sql_indent, "4".into(), "4 空格");
                        ui.selectable_value(&mut self.dev.sql_indent, "tab".into(), "Tab 缩进");
                    });
                if self.dev.sql_indent != prev_ind && !self.dev.sql_in.trim().is_empty() {
                    action = Some("format");
                }
                ui.checkbox(&mut self.dev.sql_remove_comments, "去注释");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        action = Some("clear");
                    }
                    if ghost_btn(ui, p, "结果回填").clicked() {
                        action = Some("backfill");
                    }
                    if ghost_btn(ui, p, "示例").clicked() {
                        action = Some("sample");
                    }
                });
            });
        });

        if !self.dev.sql_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.dev.sql_error);
        }

        ui.add_space(8.0);
        let pane_h = (ui.available_height() - 48.0).max(360.0);

        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("输入 SQL").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.dev.sql_in.clone(), "已复制输入 SQL"));
                        }
                        ui.label(
                            RichText::new(counter_text(&self.dev.sql_in, false))
                                .size(12.0)
                                .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                mono_multiline_fill(
                    ui,
                    "sql_in_editor",
                    &mut self.dev.sql_in,
                    pane_h,
                    "输入 SQL 语句",
                );
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    if tab_btn(
                        ui,
                        p,
                        "高亮视图",
                        self.dev.sql_view == SqlViewMode::Highlight,
                    )
                    .clicked()
                    {
                        self.dev.sql_view = SqlViewMode::Highlight;
                    }
                    if tab_btn(ui, p, "纯文本", self.dev.sql_view == SqlViewMode::Raw).clicked() {
                        self.dev.sql_view = SqlViewMode::Raw;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", true).clicked() {
                            copy_req = Some((self.dev.sql_out.clone(), "已复制 SQL"));
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} 行 / {} 字节",
                                self.dev.sql_out_lines, self.dev.sql_out_bytes
                            ))
                            .size(12.0)
                            .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                render_sql_output_body(
                    ui,
                    p,
                    "sql_out",
                    &mut self.dev.sql_out,
                    self.dev.sql_view,
                    pane_h,
                    "点击「美化」或「压缩」查看结果",
                );
            });
        });

        match action {
            Some("format") => self.run_sql_format(),
            Some("compress") => self.run_sql_compress(),
            Some("sample") => {
                self.dev.sql_in = "select o.id, o.order_no, u.user_name, sum(i.amount) as total_amount from t_order o left join sys_user u on o.user_id = u.id inner join t_order_item i on i.order_id = o.id where o.status in (1, 2, 3) and o.create_time between '2026-11-01 00:00:00' and '2026-12-16 23:59:59' and o.user_id in (select id from sys_user where del_flag = 0) -- 仅有效订单\ngroup by o.id, o.order_no, u.user_name having sum(i.amount) > 100 order by total_amount desc limit 50;".to_string();
                self.run_sql_format();
            }
            Some("backfill") => {
                if self.dev.sql_out.is_empty() {
                    self.toast_info("暂无可回填的结果");
                } else {
                    self.dev.sql_in = self.dev.sql_out.clone();
                    self.toast_info("已回填到输入框");
                }
            }
            Some("clear") => {
                self.dev.sql_in.clear();
                self.dev.sql_out.clear();
                self.dev.sql_out_lines = 0;
                self.dev.sql_out_bytes = 0;
                self.dev.sql_error.clear();
            }
            _ => {}
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== 进制与字节单位换算 ====================

    pub fn run_unitconv_primary(&mut self, silent: bool) {
        match self.dev.unit_mode {
            UnitMode::Radix => self.run_radix_convert(silent),
            UnitMode::Bytes => self.run_byte_convert(silent),
        }
    }

    fn run_radix_convert(&mut self, silent: bool) {
        if self.dev.radix_in.trim().is_empty() {
            self.dev.unit_error.clear();
            self.dev.radix_result = None;
            if !silent {
                self.toast_info("请输入待换算的数值");
            }
            return;
        }
        match unitconv::convert_radix(&self.dev.radix_in, self.dev.radix_base) {
            Ok(res) => {
                self.dev.unit_error.clear();
                self.dev.radix_result = Some(res);
                if !silent {
                    self.toast_ok("进制换算完成");
                }
            }
            Err(e) => {
                self.dev.unit_error = e.clone();
                self.dev.radix_result = None;
                if !silent {
                    self.toast_err(e);
                }
            }
        }
    }

    fn run_byte_convert(&mut self, silent: bool) {
        if self.dev.byte_in.trim().is_empty() {
            self.dev.unit_error.clear();
            self.dev.byte_result = None;
            if !silent {
                self.toast_info("请输入待换算的数值");
            }
            return;
        }
        match unitconv::convert_bytes(&self.dev.byte_in, &self.dev.byte_unit) {
            Ok(res) => {
                self.dev.unit_error.clear();
                self.dev.byte_result = Some(res);
                if !silent {
                    self.toast_ok("字节单位换算完成");
                }
            }
            Err(e) => {
                self.dev.unit_error = e.clone();
                self.dev.byte_result = None;
                if !silent {
                    self.toast_err(e);
                }
            }
        }
    }

    pub fn render_unitconv_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, String)> = None;
        let mut run_flag: Option<bool> = None;

        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if tab_btn(ui, p, "进制换算", self.dev.unit_mode == UnitMode::Radix).clicked() {
                    self.dev.unit_mode = UnitMode::Radix;
                    self.dev.unit_error.clear();
                }
                if tab_btn(ui, p, "字节换算", self.dev.unit_mode == UnitMode::Bytes).clicked() {
                    self.dev.unit_mode = UnitMode::Bytes;
                    self.dev.unit_error.clear();
                }
                if primary_btn(ui, p, "换算").clicked() {
                    run_flag = Some(false);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        self.dev.unit_error.clear();
                        match self.dev.unit_mode {
                            UnitMode::Radix => {
                                self.dev.radix_in.clear();
                                self.dev.radix_result = None;
                            }
                            UnitMode::Bytes => {
                                self.dev.byte_in.clear();
                                self.dev.byte_result = None;
                            }
                        }
                    }
                    if ghost_btn(ui, p, "示例").clicked() {
                        match self.dev.unit_mode {
                            UnitMode::Radix => {
                                self.dev.radix_base = 10;
                                self.dev.radix_in = "1868482910384729184".to_string();
                            }
                            UnitMode::Bytes => {
                                self.dev.byte_unit = "B".to_string();
                                self.dev.byte_in = "51539607552".to_string();
                            }
                        }
                        run_flag = Some(false);
                    }
                });
            });
        });

        if !self.dev.unit_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.dev.unit_error);
        }

        ui.add_space(8.0);
        match self.dev.unit_mode {
            UnitMode::Radix => {
                card_frame(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("输入数值").color(p.text_muted).strong());
                        if ui
                            .add(
                                TextEdit::singleline(&mut self.dev.radix_in)
                                    .font(TextStyle::Monospace)
                                    .desired_width(360.0)
                                    .hint_text("如 1868482910384729184 或 0xFF00AA"),
                            )
                            .changed()
                        {
                            run_flag = Some(true);
                        }
                        ui.label(RichText::new("输入进制").color(p.text_muted));
                        let prev = self.dev.radix_base;
                        ComboBox::from_id_salt("radix_base_combo")
                            .width(135.0)
                            .selected_text(radix_label(self.dev.radix_base))
                            .show_ui(ui, |ui| {
                                for b in [10u32, 16, 2, 8, 32, 36, 62] {
                                    ui.selectable_value(&mut self.dev.radix_base, b, radix_label(b));
                                }
                            });
                        if self.dev.radix_base != prev {
                            run_flag = Some(true);
                        }
                    });

                    if let Some(res) = &self.dev.radix_result {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            pill(
                                ui,
                                &format!("{} bit", res.bit_length),
                                Color32::from_rgba_unmultiplied(59, 130, 246, 36),
                                p.primary,
                            );
                            pill(
                                ui,
                                &format!("{} Byte", res.byte_length),
                                Color32::from_rgba_unmultiplied(16, 185, 129, 36),
                                p.secondary,
                            );
                        });
                    }
                });

                ui.add_space(8.0);
                if let Some(res) = &self.dev.radix_result {
                    for it in &res.items {
                        card_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [170.0, 20.0],
                                    egui::Label::new(RichText::new(&it.label).color(p.text_muted).strong()),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&it.value)
                                            .monospace()
                                            .size(14.0)
                                            .color(p.text_main),
                                    );
                                    if let Some(g) = &it.grouped
                                        && g != &it.value
                                    {
                                        ui.label(
                                            RichText::new(format!("分组：{g}"))
                                                .monospace()
                                                .size(11.5)
                                                .color(p.text_dim),
                                        );
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if mini_btn(ui, p, "复制", true).clicked() {
                                            copy_req = Some((
                                                it.value.clone(),
                                                format!("已复制 {}", it.label),
                                            ));
                                        }
                                    },
                                );
                            });
                        });
                        ui.add_space(4.0);
                    }
                } else {
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("输入整数后实时换算全部进制").color(p.text_dim));
                    });
                }
            }
            UnitMode::Bytes => {
                card_frame(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("输入数值").color(p.text_muted).strong());
                        if ui
                            .add(
                                TextEdit::singleline(&mut self.dev.byte_in)
                                    .font(TextStyle::Monospace)
                                    .desired_width(260.0)
                                    .hint_text("如 1024 或 1.5"),
                            )
                            .changed()
                        {
                            run_flag = Some(true);
                        }
                        ui.label(RichText::new("输入单位").color(p.text_muted));
                        let prev = self.dev.byte_unit.clone();
                        ComboBox::from_id_salt("byte_unit_combo")
                            .width(120.0)
                            .selected_text(self.dev.byte_unit.as_str())
                            .show_ui(ui, |ui| {
                                for u in [
                                    "B", "KiB", "MiB", "GiB", "TiB", "PiB", "KB", "MB", "GB", "TB",
                                    "PB", "bit", "Kbit", "Mbit", "Gbit", "Tbit",
                                ] {
                                    ui.selectable_value(&mut self.dev.byte_unit, u.to_string(), u);
                                }
                            });
                        if self.dev.byte_unit != prev {
                            run_flag = Some(true);
                        }
                    });

                    if let Some(res) = &self.dev.byte_result {
                        ui.add_space(8.0);
                        ui.columns(3, |cols| {
                            input_box_frame(p).show(&mut cols[0], |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("IEC 二进制 (1024)").size(11.5).color(p.text_dim));
                                ui.label(
                                    RichText::new(&res.human_iec)
                                        .monospace()
                                        .strong()
                                        .size(15.0)
                                        .color(p.primary),
                                );
                            });
                            input_box_frame(p).show(&mut cols[1], |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("SI 十进制 (1000)").size(11.5).color(p.text_dim));
                                ui.label(
                                    RichText::new(&res.human_si)
                                        .monospace()
                                        .strong()
                                        .size(15.0)
                                        .color(p.secondary),
                                );
                            });
                            input_box_frame(p).show(&mut cols[2], |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("总字节数").size(11.5).color(p.text_dim));
                                ui.label(
                                    RichText::new(format!("{} B", res.total_bytes))
                                        .monospace()
                                        .strong()
                                        .size(15.0),
                                );
                            });
                        });
                    }
                });

                ui.add_space(8.0);
                if let Some(res) = &self.dev.byte_result {
                    let groups = [
                        ("iec", "IEC 二进制 (1024)"),
                        ("si", "SI 十进制 (1000)"),
                        ("bit", "比特 / 带宽 (bit)"),
                    ];
                    ui.columns(3, |cols| {
                        for (gi, (gkey, gtitle)) in groups.iter().enumerate() {
                            card_frame(p).show(&mut cols[gi], |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(*gtitle).strong().color(p.text_muted));
                                ui.separator();
                                for it in res.items.iter().filter(|x| x.group == *gkey) {
                                    let active = it.unit == res.input_unit;
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [42.0, 20.0],
                                            egui::Label::new(
                                                RichText::new(&it.unit)
                                                    .strong()
                                                    .color(if active { p.primary } else { p.text_muted }),
                                            ),
                                        );
                                        ui.label(
                                            RichText::new(&it.value)
                                                .monospace()
                                                .size(12.5)
                                                .color(if active { p.primary } else { p.text_main }),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if mini_btn(ui, p, "复制", active).clicked() {
                                                    copy_req = Some((
                                                        it.value.clone(),
                                                        format!("已复制 {} 数值", it.unit),
                                                    ));
                                                }
                                            },
                                        );
                                    });
                                }
                            });
                        }
                    });
                } else {
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("输入数值后实时换算 IEC / SI / 带宽单位").color(p.text_dim));
                    });
                }
            }
        }

        if let Some(silent) = run_flag {
            self.run_unitconv_primary(silent);
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, &msg);
        }
    }
}

fn kw_case_combo(ui: &mut Ui, id: &str, val: &mut String) {
    ComboBox::from_id_salt(id)
        .width(105.0)
        .selected_text(match val.as_str() {
            "lower" => "关键字小写",
            "preserve" => "保持原样",
            _ => "关键字大写",
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(val, "upper".into(), "关键字大写");
            ui.selectable_value(val, "lower".into(), "关键字小写");
            ui.selectable_value(val, "preserve".into(), "保持原样");
        });
}

fn render_sql_output_body(
    ui: &mut Ui,
    p: &Palette,
    id: &str,
    out: &mut String,
    view: SqlViewMode,
    pane_h: f32,
    empty_hint: &str,
) {
    match view {
        SqlViewMode::Highlight => {
            input_box_frame(p).show(ui, |ui| {
                ScrollArea::both()
                    .id_salt(format!("{id}_hl"))
                    .min_scrolled_height(pane_h - 16.0)
                    .max_height(pane_h - 16.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if out.is_empty() {
                            ui.label(RichText::new(empty_hint).color(p.text_dim));
                        } else {
                            let job = highlight_sql_text(out, p);
                            ui.label(job);
                        }
                    });
            });
        }
        SqlViewMode::Raw => {
            mono_multiline_fill(ui, &format!("{id}_raw"), out, pane_h, "处理结果");
        }
    }
}

fn radix_label(base: u32) -> &'static str {
    match base {
        2 => "二进制 (2)",
        8 => "八进制 (8)",
        10 => "十进制 (10)",
        16 => "十六进制 (16)",
        32 => "32 进制",
        36 => "36 进制",
        62 => "62 进制",
        _ => "十进制 (10)",
    }
}
