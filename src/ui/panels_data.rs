use crate::core::{configconv, jsontool};
use crate::ui::app::CodeToolsApp;
use crate::ui::highlight::{highlight_json_line, highlight_json_text};
use crate::ui::theme::{
    Palette, card_frame, counter_text, error_banner, ghost_btn, input_box_frame, mini_btn,
    mono_multiline_fill, pill, primary_btn, secondary_btn, tab_btn,
};
use egui::{CollapsingHeader, Color32, ComboBox, Frame, Grid, Margin, RichText, ScrollArea, Ui};
use serde_json::Value;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonViewMode {
    Highlight,
    Tree,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffViewMode {
    SideBySide,
    Changes,
}

pub struct DataPanelsState {
    // JSON Formatter
    pub json_in: String,
    pub json_out: String,
    pub json_out_lines: usize,
    pub json_out_bytes: usize,
    pub json_indent: String,
    pub json_view: JsonViewMode,
    pub json_error: String,
    pub json_parsed: Option<Value>,
    pub json_tree_open_override: Option<bool>,
    pub json_tree_gen: u64,

    // JSON Diff
    pub diff_left: String,
    pub diff_right: String,
    pub diff_sort_keys: bool,
    pub diff_ignore_arr: bool,
    pub diff_only_diff: bool,
    pub diff_indent: String,
    pub diff_view: DiffViewMode,
    pub diff_error: String,
    pub diff_result: Option<jsontool::DiffResult>,

    // Config Converter
    pub conv_in: String,
    pub conv_out: String,
    pub conv_out_lines: usize,
    pub conv_out_bytes: usize,
    pub conv_from: String,
    pub conv_to: String,
    pub conv_indent: usize,
    pub conv_infer_types: bool,
    pub conv_detected: String,
    pub conv_error: String,
}

impl Default for DataPanelsState {
    fn default() -> Self {
        Self {
            json_in: String::new(),
            json_out: String::new(),
            json_out_lines: 0,
            json_out_bytes: 0,
            json_indent: "2".to_string(),
            json_view: JsonViewMode::Highlight,
            json_error: String::new(),
            json_parsed: None,
            json_tree_open_override: None,
            json_tree_gen: 0,

            diff_left: String::new(),
            diff_right: String::new(),
            diff_sort_keys: true,
            diff_ignore_arr: false,
            diff_only_diff: false,
            diff_indent: "2".to_string(),
            diff_view: DiffViewMode::SideBySide,
            diff_error: String::new(),
            diff_result: None,

            conv_in: String::new(),
            conv_out: String::new(),
            conv_out_lines: 0,
            conv_out_bytes: 0,
            conv_from: "auto".to_string(),
            conv_to: "yaml".to_string(),
            conv_indent: 2,
            conv_infer_types: true,
            conv_detected: String::new(),
            conv_error: String::new(),
        }
    }
}

impl CodeToolsApp {
    // ==================== JSON 美化 ====================

    fn apply_json_res(&mut self, res: Result<jsontool::FormatResult, String>, ms: f64, label: &str) {
        match res {
            Ok(r) => {
                self.data.json_error.clear();
                self.data.json_parsed = jsontool::parse_lossless(&r.output).ok();
                self.data.json_out = r.output;
                self.data.json_out_lines = r.lines;
                self.data.json_out_bytes = r.bytes;
                self.toast_ok(format!("{label}完成 ({ms:.1} ms)"));
            }
            Err(e) => {
                self.data.json_error = e.clone();
                self.toast_err(e);
            }
        }
    }

    pub fn run_json_format(&mut self) {
        let t0 = Instant::now();
        let res = jsontool::format(&self.data.json_in, &self.data.json_indent);
        self.apply_json_res(res, t0.elapsed().as_secs_f64() * 1000.0, "JSON 美化");
    }

    pub fn run_json_compress(&mut self) {
        let t0 = Instant::now();
        let res = jsontool::compress(&self.data.json_in);
        self.apply_json_res(res, t0.elapsed().as_secs_f64() * 1000.0, "JSON 压缩");
    }

    pub fn run_json_sort_keys(&mut self) {
        let t0 = Instant::now();
        let res = jsontool::sort_keys(&self.data.json_in, &self.data.json_indent);
        self.apply_json_res(res, t0.elapsed().as_secs_f64() * 1000.0, "Key 排序");
    }

    pub fn run_json_escape(&mut self) {
        let t0 = Instant::now();
        let res = jsontool::escape(&self.data.json_in);
        self.apply_json_res(res, t0.elapsed().as_secs_f64() * 1000.0, "JSON 转义");
    }

    pub fn run_json_unescape(&mut self) {
        let t0 = Instant::now();
        let res = jsontool::unescape(&self.data.json_in, &self.data.json_indent);
        self.apply_json_res(res, t0.elapsed().as_secs_f64() * 1000.0, "JSON 去转义");
    }

    pub fn render_json_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut action: Option<&str> = None;

        // 工具栏
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, p, "美化").clicked() {
                    action = Some("format");
                }
                if secondary_btn(ui, p, "压缩").clicked() {
                    action = Some("compress");
                }
                if ghost_btn(ui, p, "Key 排序").clicked() {
                    action = Some("sort");
                }
                if ghost_btn(ui, p, "去转义").clicked() {
                    action = Some("unescape");
                }
                if ghost_btn(ui, p, "转义").clicked() {
                    action = Some("escape");
                }
                ComboBox::from_id_salt("json_indent_combo")
                    .width(96.0)
                    .selected_text(match self.data.json_indent.as_str() {
                        "4" => "4 空格",
                        "tab" => "Tab 缩进",
                        _ => "2 空格",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.data.json_indent, "2".into(), "2 空格");
                        ui.selectable_value(&mut self.data.json_indent, "4".into(), "4 空格");
                        ui.selectable_value(&mut self.data.json_indent, "tab".into(), "Tab 缩进");
                    });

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

        if !self.data.json_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.data.json_error);
        }

        ui.add_space(8.0);
        let pane_h = (ui.available_height() - 48.0).max(360.0);

        ui.columns(2, |cols| {
            // 左：输入
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("输入 JSON").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.data.json_in.clone(), "已复制输入 JSON"));
                        }
                        ui.label(
                            RichText::new(counter_text(&self.data.json_in, false))
                                .size(12.0)
                                .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                mono_multiline_fill(
                    ui,
                    "json_in_editor",
                    &mut self.data.json_in,
                    pane_h,
                    "粘贴 JSON 或转义字符串",
                );
            });

            // 右：输出（高亮 / 树形 / 纯文本）
            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal_wrapped(|ui| {
                    if tab_btn(
                        ui,
                        p,
                        "高亮视图",
                        self.data.json_view == JsonViewMode::Highlight,
                    )
                    .clicked()
                    {
                        self.data.json_view = JsonViewMode::Highlight;
                    }
                    if tab_btn(
                        ui,
                        p,
                        "树形折叠",
                        self.data.json_view == JsonViewMode::Tree,
                    )
                    .clicked()
                    {
                        self.data.json_view = JsonViewMode::Tree;
                    }
                    if tab_btn(ui, p, "纯文本", self.data.json_view == JsonViewMode::Raw).clicked() {
                        self.data.json_view = JsonViewMode::Raw;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", true).clicked() {
                            copy_req = Some((self.data.json_out.clone(), "已复制 JSON 结果"));
                        }
                        if self.data.json_view == JsonViewMode::Tree {
                            if mini_btn(ui, p, "折叠", false).clicked() {
                                self.data.json_tree_open_override = Some(false);
                                self.data.json_tree_gen += 1;
                            }
                            if mini_btn(ui, p, "展开", false).clicked() {
                                self.data.json_tree_open_override = Some(true);
                                self.data.json_tree_gen += 1;
                            }
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} 行 / {} 字节",
                                self.data.json_out_lines, self.data.json_out_bytes
                            ))
                            .size(12.0)
                            .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);

                match self.data.json_view {
                    JsonViewMode::Highlight => {
                        input_box_frame(p).show(ui, |ui| {
                            ScrollArea::both()
                                .id_salt("json_hl_scroll")
                                .min_scrolled_height(pane_h - 16.0)
                                .max_height(pane_h - 16.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    if self.data.json_out.is_empty() {
                                        ui.label(
                                            RichText::new("点击「美化」或按 Ctrl + Enter")
                                                .color(p.text_dim),
                                        );
                                    } else {
                                        let job = highlight_json_text(&self.data.json_out, p, true);
                                        ui.label(job);
                                    }
                                });
                        });
                    }
                    JsonViewMode::Tree => {
                        input_box_frame(p).show(ui, |ui| {
                            ScrollArea::both()
                                .id_salt("json_tree_scroll")
                                .min_scrolled_height(pane_h - 16.0)
                                .max_height(pane_h - 16.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    if let Some(val) = &self.data.json_parsed {
                                        render_json_tree_node(
                                            ui,
                                            p,
                                            "root",
                                            None,
                                            val,
                                            self.data.json_tree_open_override,
                                            self.data.json_tree_gen,
                                            0,
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("仅合法 JSON 支持树形折叠视图")
                                                .color(p.text_dim),
                                        );
                                    }
                                });
                        });
                    }
                    JsonViewMode::Raw => {
                        mono_multiline_fill(
                            ui,
                            "json_raw_out",
                            &mut self.data.json_out,
                            pane_h,
                            "处理结果",
                        );
                    }
                }
            });
        });

        match action {
            Some("format") => self.run_json_format(),
            Some("compress") => self.run_json_compress(),
            Some("sort") => self.run_json_sort_keys(),
            Some("escape") => self.run_json_escape(),
            Some("unescape") => self.run_json_unescape(),
            Some("sample") => {
                self.data.json_in = r#"{"service":"CodeTools","orderId":1868482910384729184,"success":true,"timestamp":1797384352,"meta":{"author":"Huay","tags":["SM2","SM4","CRON","JSON"],"extra":null}}"#.to_string();
                self.run_json_format();
            }
            Some("backfill") => {
                if self.data.json_out.is_empty() {
                    self.toast_info("暂无可回填的结果");
                } else {
                    self.data.json_in = self.data.json_out.clone();
                    self.toast_info("已回填到输入框");
                }
            }
            Some("clear") => {
                self.data.json_in.clear();
                self.data.json_out.clear();
                self.data.json_out_lines = 0;
                self.data.json_out_bytes = 0;
                self.data.json_error.clear();
                self.data.json_parsed = None;
            }
            _ => {}
        }

        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== JSON 对比 ====================

    pub fn run_json_diff(&mut self) {
        let t0 = Instant::now();
        let d = &self.data;
        match jsontool::diff(
            &d.diff_left,
            &d.diff_right,
            d.diff_sort_keys,
            d.diff_ignore_arr,
            &d.diff_indent,
        ) {
            Ok(res) => {
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                let toast = if res.equal {
                    format!("对比完成：完全一致 ({ms:.1} ms)")
                } else if res.order_only_diff {
                    format!("语义一致，仅键序不同 ({ms:.1} ms)")
                } else {
                    format!("发现 {} 处语义差异 ({ms:.1} ms)", res.changes.len())
                };
                self.data.diff_error.clear();
                self.data.diff_result = Some(res);
                self.toast_ok(toast);
            }
            Err(e) => {
                self.data.diff_error = e.clone();
                self.toast_err(e);
            }
        }
    }

    pub fn render_jsondiff_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut do_diff = false;
        let mut do_swap = false;
        let mut do_sample = false;
        let mut do_clear = false;
        let mut fmt_left = false;
        let mut fmt_right = false;

        // 工具栏
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, p, "开始对比").clicked() {
                    do_diff = true;
                }
                if ui
                    .checkbox(&mut self.data.diff_sort_keys, "忽略 Key 顺序")
                    .changed()
                    && !self.data.diff_left.trim().is_empty()
                    && !self.data.diff_right.trim().is_empty()
                {
                    do_diff = true;
                }
                if ui
                    .checkbox(&mut self.data.diff_ignore_arr, "忽略数组顺序")
                    .changed()
                    && !self.data.diff_left.trim().is_empty()
                    && !self.data.diff_right.trim().is_empty()
                {
                    do_diff = true;
                }
                ui.checkbox(&mut self.data.diff_only_diff, "仅看差异行");

                let prev_ind = self.data.diff_indent.clone();
                ComboBox::from_id_salt("jdiff_indent_combo")
                    .width(86.0)
                    .selected_text(if self.data.diff_indent == "4" {
                        "4 空格"
                    } else {
                        "2 空格"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.data.diff_indent, "2".into(), "2 空格");
                        ui.selectable_value(&mut self.data.diff_indent, "4".into(), "4 空格");
                    });
                if self.data.diff_indent != prev_ind
                    && !self.data.diff_left.trim().is_empty()
                    && !self.data.diff_right.trim().is_empty()
                {
                    do_diff = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        do_clear = true;
                    }
                    if ghost_btn(ui, p, "示例").clicked() {
                        do_sample = true;
                    }
                    if ghost_btn(ui, p, "⇄ 互换").clicked() {
                        do_swap = true;
                    }
                });
            });
        });

        if !self.data.diff_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.data.diff_error);
        }

        ui.add_space(8.0);

        // 上半：双输入框
        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("原始 JSON").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.data.diff_left.clone(), "已复制原始 JSON"));
                        }
                        if mini_btn(ui, p, "美化", false).clicked() {
                            fmt_left = true;
                        }
                        ui.label(
                            RichText::new(counter_text(&self.data.diff_left, false))
                                .size(11.5)
                                .color(p.text_dim),
                        );
                    });
                });
                mono_multiline_fill(
                    ui,
                    "jdiff_left_in",
                    &mut self.data.diff_left,
                    155.0,
                    "输入原始 JSON",
                );
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("目标 JSON").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.data.diff_right.clone(), "已复制目标 JSON"));
                        }
                        if mini_btn(ui, p, "美化", false).clicked() {
                            fmt_right = true;
                        }
                        ui.label(
                            RichText::new(counter_text(&self.data.diff_right, false))
                                .size(11.5)
                                .color(p.text_dim),
                        );
                    });
                });
                mono_multiline_fill(
                    ui,
                    "jdiff_right_in",
                    &mut self.data.diff_right,
                    155.0,
                    "输入目标 JSON",
                );
            });
        });

        ui.add_space(8.0);

        // 下半：结果区
        let res_h = (ui.available_height() - 48.0).max(220.0);
        card_frame(p).show(ui, |ui| {
            let change_cnt = self
                .data
                .diff_result
                .as_ref()
                .map(|r| r.changes.len())
                .unwrap_or(0);

            ui.horizontal_wrapped(|ui| {
                if tab_btn(
                    ui,
                    p,
                    "并排对比",
                    self.data.diff_view == DiffViewMode::SideBySide,
                )
                .clicked()
                {
                    self.data.diff_view = DiffViewMode::SideBySide;
                }
                if tab_btn(
                    ui,
                    p,
                    &format!("差异路径 ({change_cnt})"),
                    self.data.diff_view == DiffViewMode::Changes,
                )
                .clicked()
                {
                    self.data.diff_view = DiffViewMode::Changes;
                }

                ui.add_space(8.0);
                if let Some(res) = &self.data.diff_result {
                    if res.equal {
                        pill(
                            ui,
                            "完全一致",
                            p.diff_add_bg,
                            p.secondary,
                        );
                        pill(
                            ui,
                            &format!("{} 行相同", res.stats.unchanged),
                            p.bg_input,
                            p.text_muted,
                        );
                    } else if res.order_only_diff {
                        pill(ui, "语义一致（仅键序不同）", p.diff_add_bg, p.secondary);
                    } else {
                        pill(
                            ui,
                            &format!("+ 新增 {}", res.stats.added),
                            p.diff_add_bg,
                            p.secondary,
                        );
                        pill(
                            ui,
                            &format!("- 删除 {}", res.stats.removed),
                            p.diff_rem_bg,
                            p.danger,
                        );
                        pill(
                            ui,
                            &format!("~ 修改 {}", res.stats.modified),
                            p.diff_mod_bg,
                            p.warning,
                        );
                        pill(
                            ui,
                            &format!("相同行 {}", res.stats.unchanged),
                            p.bg_input,
                            p.text_muted,
                        );
                    }
                } else {
                    pill(ui, "等待对比", p.bg_input, p.text_dim);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "复制摘要", true).clicked()
                        && let Some(res) = &self.data.diff_result
                    {
                        let summary = if res.equal {
                            "两段 JSON 完全一致（无差异）".to_string()
                        } else {
                            res.changes
                                .iter()
                                .map(|c| match c.kind.as_str() {
                                    "added" => format!("[新增] {}: {}", c.path, c.new_value),
                                    "removed" => format!("[删除] {}: {}", c.path, c.old_value),
                                    _ => {
                                        format!("[修改] {}: {} -> {}", c.path, c.old_value, c.new_value)
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        };
                        copy_req = Some((summary, "已复制差异摘要"));
                    }
                });
            });

            ui.add_space(6.0);
            input_box_frame(p).show(ui, |ui| {
                ScrollArea::both()
                    .id_salt("jdiff_result_scroll")
                    .min_scrolled_height(res_h)
                    .max_height(res_h)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let Some(res) = &self.data.diff_result else {
                            ui.label(
                                RichText::new("输入两段 JSON 后点击「开始对比」").color(p.text_dim),
                            );
                            return;
                        };

                        match self.data.diff_view {
                            DiffViewMode::SideBySide => {
                                let lines: Vec<&jsontool::DiffLine> = res
                                    .lines
                                    .iter()
                                    .filter(|l| !self.data.diff_only_diff || l.kind != "equal")
                                    .collect();
                                if lines.is_empty() {
                                    ui.label(
                                        RichText::new("两段 JSON 内容完全一致，无差异行")
                                            .color(p.text_muted),
                                    );
                                    return;
                                }
                                let col_w = ((ui.available_width() - 90.0) / 2.0).max(200.0);
                                Grid::new("jdiff_side_grid")
                                    .num_columns(4)
                                    .spacing([6.0, 2.0])
                                    .show(ui, |ui| {
                                        for l in lines {
                                            let row_bg = match l.kind.as_str() {
                                                "added" => p.diff_add_bg,
                                                "removed" => p.diff_rem_bg,
                                                "modified" => p.diff_mod_bg,
                                                _ => Color32::TRANSPARENT,
                                            };
                                            let ln_l = if l.left_line_no > 0 {
                                                format!("{:>3}", l.left_line_no)
                                            } else {
                                                "   ".to_string()
                                            };
                                            let ln_r = if l.right_line_no > 0 {
                                                format!("{:>3}", l.right_line_no)
                                            } else {
                                                "   ".to_string()
                                            };
                                            ui.label(
                                                RichText::new(ln_l).monospace().size(12.0).color(p.text_dim),
                                            );
                                            Frame::new()
                                                .fill(if l.kind == "added" {
                                                    Color32::TRANSPARENT
                                                } else {
                                                    row_bg
                                                })
                                                .inner_margin(Margin::symmetric(4, 1))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(col_w);
                                                    ui.label(highlight_json_line(&l.left_text, p));
                                                });
                                            ui.label(
                                                RichText::new(ln_r).monospace().size(12.0).color(p.text_dim),
                                            );
                                            Frame::new()
                                                .fill(if l.kind == "removed" {
                                                    Color32::TRANSPARENT
                                                } else {
                                                    row_bg
                                                })
                                                .inner_margin(Margin::symmetric(4, 1))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(col_w);
                                                    ui.label(highlight_json_line(&l.right_text, p));
                                                });
                                            ui.end_row();
                                        }
                                    });
                            }
                            DiffViewMode::Changes => {
                                if res.changes.is_empty() {
                                    ui.label(RichText::new("两段 JSON 语义一致").color(p.text_muted));
                                    return;
                                }
                                for c in &res.changes {
                                    card_frame(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            match c.kind.as_str() {
                                                "added" => pill(ui, "新增", p.diff_add_bg, p.secondary),
                                                "removed" => pill(ui, "删除", p.diff_rem_bg, p.danger),
                                                _ => pill(ui, "修改", p.diff_mod_bg, p.warning),
                                            }
                                            ui.label(
                                                RichText::new(&c.path)
                                                    .monospace()
                                                    .strong()
                                                    .color(p.primary),
                                            );
                                        });
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| match c.kind.as_str() {
                                            "added" => {
                                                ui.label(
                                                    RichText::new(format!("+ {}", c.new_value))
                                                        .monospace()
                                                        .color(p.secondary),
                                                );
                                            }
                                            "removed" => {
                                                ui.label(
                                                    RichText::new(format!("- {}", c.old_value))
                                                        .monospace()
                                                        .color(p.danger),
                                                );
                                            }
                                            _ => {
                                                ui.label(
                                                    RichText::new(&c.old_value)
                                                        .monospace()
                                                        .color(p.danger),
                                                );
                                                ui.label(RichText::new("→").color(p.text_dim));
                                                ui.label(
                                                    RichText::new(&c.new_value)
                                                        .monospace()
                                                        .color(p.secondary),
                                                );
                                            }
                                        });
                                    });
                                    ui.add_space(4.0);
                                }
                            }
                        }
                    });
            });
        });

        if fmt_left {
            match jsontool::format(&self.data.diff_left, &self.data.diff_indent) {
                Ok(r) => {
                    self.data.diff_left = r.output;
                    self.toast_ok("原始 JSON 已美化");
                }
                Err(e) => self.toast_err(e),
            }
        }
        if fmt_right {
            match jsontool::format(&self.data.diff_right, &self.data.diff_indent) {
                Ok(r) => {
                    self.data.diff_right = r.output;
                    self.toast_ok("目标 JSON 已美化");
                }
                Err(e) => self.toast_err(e),
            }
        }
        if do_swap {
            std::mem::swap(&mut self.data.diff_left, &mut self.data.diff_right);
            self.toast_info("已互换左右 JSON");
            if !self.data.diff_left.trim().is_empty() && !self.data.diff_right.trim().is_empty() {
                do_diff = true;
            }
        }
        if do_sample {
            self.data.diff_left = "{\n  \"orderId\": 1868482910384729184,\n  \"app\": \"CodeTools\",\n  \"version\": \"1.0.0\",\n  \"timeout\": 30,\n  \"deprecated\": true,\n  \"tags\": [\"dev\", \"local\"]\n}".to_string();
            self.data.diff_right = "{\n  \"app\": \"CodeTools\",\n  \"orderId\": 1868482910384729185,\n  \"version\": \"1.1.0\",\n  \"timeout\": 30,\n  \"tags\": [\"dev\", \"prod\"],\n  \"features\": { \"jsonDiff\": true }\n}".to_string();
            do_diff = true;
        }
        if do_clear {
            self.data.diff_left.clear();
            self.data.diff_right.clear();
            self.data.diff_error.clear();
            self.data.diff_result = None;
        }
        if do_diff {
            self.run_json_diff();
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== 配置转换 ====================

    pub fn run_config_convert(&mut self) {
        let t0 = Instant::now();
        let d = &self.data;
        match configconv::convert(
            &d.conv_in,
            &d.conv_from,
            &d.conv_to,
            d.conv_indent,
            d.conv_infer_types,
        ) {
            Ok(res) => {
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                self.data.conv_error.clear();
                self.data.conv_out = res.output;
                self.data.conv_out_lines = res.lines;
                self.data.conv_out_bytes = res.bytes;
                self.data.conv_detected = res.detected_format;
                self.toast_ok(format!(
                    "已转换为 {} ({ms:.1} ms)",
                    fmt_label(&self.data.conv_to)
                ));
            }
            Err(e) => {
                self.data.conv_error = e.clone();
                self.toast_err(e);
            }
        }
    }

    pub fn render_configconv_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut do_convert = false;
        let mut do_swap = false;
        let mut do_clear = false;
        let mut sample_kind: Option<&str> = None;

        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("源").color(p.text_muted));
                ComboBox::from_id_salt("conv_from_combo")
                    .width(96.0)
                    .selected_text(match self.data.conv_from.as_str() {
                        "json" => "JSON",
                        "yaml" => "YAML",
                        "properties" => "Properties",
                        _ => "自动识别",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.data.conv_from, "auto".into(), "自动识别");
                        ui.selectable_value(&mut self.data.conv_from, "json".into(), "JSON");
                        ui.selectable_value(&mut self.data.conv_from, "yaml".into(), "YAML");
                        ui.selectable_value(
                            &mut self.data.conv_from,
                            "properties".into(),
                            "Properties",
                        );
                    });

                if ghost_btn(ui, p, "⇄ 互换").clicked() {
                    do_swap = true;
                }

                ui.label(RichText::new("目标").color(p.text_muted));
                for (key, lbl) in [("json", "JSON"), ("yaml", "YAML"), ("properties", "Properties")] {
                    if tab_btn(ui, p, lbl, self.data.conv_to == key).clicked() {
                        self.data.conv_to = key.to_string();
                        if !self.data.conv_in.trim().is_empty() {
                            do_convert = true;
                        }
                    }
                }

                if primary_btn(ui, p, "转换").clicked() {
                    do_convert = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "清空").clicked() {
                        do_clear = true;
                    }
                    if ui
                        .checkbox(&mut self.data.conv_infer_types, "推断类型")
                        .changed()
                        && !self.data.conv_in.trim().is_empty()
                    {
                        do_convert = true;
                    }
                    let prev_ind = self.data.conv_indent;
                    ComboBox::from_id_salt("conv_indent_combo")
                        .width(82.0)
                        .selected_text(format!("{} 空格", self.data.conv_indent))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.data.conv_indent, 2, "2 空格");
                            ui.selectable_value(&mut self.data.conv_indent, 4, "4 空格");
                        });
                    if self.data.conv_indent != prev_ind && !self.data.conv_in.trim().is_empty() {
                        do_convert = true;
                    }
                });
            });
        });

        if !self.data.conv_error.is_empty() {
            ui.add_space(6.0);
            error_banner(ui, p, &self.data.conv_error);
        }

        ui.add_space(8.0);
        let pane_h = (ui.available_height() - 48.0).max(360.0);

        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("输入配置").strong());
                    if self.data.conv_from == "auto" && !self.data.conv_detected.is_empty() {
                        pill(
                            ui,
                            &format!("已识别: {}", fmt_label(&self.data.conv_detected)),
                            Color32::from_rgba_unmultiplied(59, 130, 246, 36),
                            p.primary,
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some((self.data.conv_in.clone(), "已复制输入配置"));
                        }
                        if mini_btn(ui, p, "JSON", false).clicked() {
                            sample_kind = Some("json");
                        }
                        if mini_btn(ui, p, "YML", false).clicked() {
                            sample_kind = Some("yaml");
                        }
                        if mini_btn(ui, p, "Prop", false).clicked() {
                            sample_kind = Some("properties");
                        }
                    });
                });
                ui.add_space(4.0);
                mono_multiline_fill(
                    ui,
                    "conv_in_editor",
                    &mut self.data.conv_in,
                    pane_h,
                    "输入 JSON / YAML / Properties",
                );
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("输出 ({})", fmt_label(&self.data.conv_to))).strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "复制", true).clicked() {
                            copy_req = Some((self.data.conv_out.clone(), "已复制转换结果"));
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} 行 / {} 字节",
                                self.data.conv_out_lines, self.data.conv_out_bytes
                            ))
                            .size(12.0)
                            .color(p.text_dim),
                        );
                    });
                });
                ui.add_space(4.0);
                mono_multiline_fill(
                    ui,
                    "conv_out_editor",
                    &mut self.data.conv_out,
                    pane_h,
                    "转换结果",
                );
            });
        });

        if let Some(kind) = sample_kind {
            match kind {
                "properties" => {
                    self.data.conv_in = "# Spring Boot application.properties\nserver.port=18081\nspring.application.name=CodeTools\nspring.datasource.url=jdbc:mysql://127.0.0.1:3306/demo?useSSL=false&serverTimezone=UTC\napp.enabled=true\napp.servers[0].host=10.0.0.1\napp.servers[0].port=8080\napp.servers[1].host=10.0.0.2\napp.servers[1].port=8081".to_string();
                    self.data.conv_from = "properties".to_string();
                    self.data.conv_to = "yaml".to_string();
                }
                "yaml" => {
                    self.data.conv_in = "server:\n  port: 18081\nspring:\n  application:\n    name: CodeTools\n  redis:\n    host: 127.0.0.1\n    port: 6379\n    database: 0\napp:\n  enabled: true\n  tags:\n    - dev\n    - prod".to_string();
                    self.data.conv_from = "yaml".to_string();
                    self.data.conv_to = "properties".to_string();
                }
                _ => {
                    self.data.conv_in = "{\n  \"server\": { \"port\": 18081 },\n  \"spring\": { \"application\": { \"name\": \"CodeTools\" } },\n  \"app\": { \"enabled\": true, \"orderId\": 1868482910384729184, \"tags\": [\"dev\", \"prod\"] }\n}".to_string();
                    self.data.conv_from = "json".to_string();
                    self.data.conv_to = "yaml".to_string();
                }
            }
            do_convert = true;
        }
        if do_swap {
            if self.data.conv_out.trim().is_empty() {
                self.toast_info("暂无可互换的输出内容");
            } else {
                let mut next_target = if self.data.conv_from != "auto" {
                    self.data.conv_from.clone()
                } else if !self.data.conv_detected.is_empty() {
                    self.data.conv_detected.clone()
                } else {
                    "json".to_string()
                };
                if next_target == self.data.conv_to {
                    next_target = if self.data.conv_to == "yaml" {
                        "json".to_string()
                    } else {
                        "yaml".to_string()
                    };
                }
                self.data.conv_from = self.data.conv_to.clone();
                self.data.conv_to = next_target;
                self.data.conv_in = self.data.conv_out.clone();
                self.data.conv_detected.clear();
                do_convert = true;
            }
        }
        if do_clear {
            self.data.conv_in.clear();
            self.data.conv_out.clear();
            self.data.conv_out_lines = 0;
            self.data.conv_out_bytes = 0;
            self.data.conv_detected.clear();
            self.data.conv_error.clear();
        }
        if do_convert {
            self.run_config_convert();
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }
}

fn fmt_label(f: &str) -> &str {
    match f {
        "json" => "JSON",
        "yaml" => "YAML",
        "properties" => "Properties",
        other => other,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_json_tree_node(
    ui: &mut Ui,
    p: &Palette,
    id_path: &str,
    key_label: Option<&str>,
    val: &Value,
    open_override: Option<bool>,
    tree_gen: u64,
    depth: usize,
) {
    let prefix = key_label
        .map(|k| format!("\"{k}\": "))
        .unwrap_or_default();

    match val {
        Value::Object(map) => {
            let header = RichText::new(format!("{prefix}{{ {} }}", map.len()))
                .monospace()
                .color(p.syn_key);
            let mut ch = CollapsingHeader::new(header)
                .id_salt((id_path, tree_gen))
                .default_open(depth < 2);
            if let Some(open) = open_override {
                ch = ch.open(Some(open));
            }
            ch.show(ui, |ui| {
                for (k, v) in map {
                    render_json_tree_node(
                        ui,
                        p,
                        &format!("{id_path}.{k}"),
                        Some(k),
                        v,
                        open_override,
                        tree_gen,
                        depth + 1,
                    );
                }
            });
        }
        Value::Array(arr) => {
            let header = RichText::new(format!("{prefix}[ {} ]", arr.len()))
                .monospace()
                .color(p.syn_key);
            let mut ch = CollapsingHeader::new(header)
                .id_salt((id_path, tree_gen))
                .default_open(depth < 2);
            if let Some(open) = open_override {
                ch = ch.open(Some(open));
            }
            ch.show(ui, |ui| {
                for (idx, v) in arr.iter().enumerate() {
                    let idx_lbl = format!("[{idx}]");
                    render_json_tree_node(
                        ui,
                        p,
                        &format!("{id_path}[{idx}]"),
                        Some(&idx_lbl),
                        v,
                        open_override,
                        tree_gen,
                        depth + 1,
                    );
                }
            });
        }
        _ => {
            ui.horizontal_wrapped(|ui| {
                if !prefix.is_empty() {
                    ui.label(RichText::new(&prefix).monospace().color(p.syn_key));
                }
                match val {
                    Value::String(s) => {
                        ui.label(
                            RichText::new(serde_json::to_string(s).unwrap())
                                .monospace()
                                .color(p.syn_str),
                        );
                    }
                    Value::Number(n) => {
                        ui.label(RichText::new(n.as_str()).monospace().color(p.syn_num));
                    }
                    Value::Bool(b) => {
                        ui.label(
                            RichText::new(if *b { "true" } else { "false" })
                                .monospace()
                                .color(p.syn_bool),
                        );
                    }
                    Value::Null => {
                        ui.label(RichText::new("null").monospace().color(p.syn_null));
                    }
                    _ => {}
                }
            });
        }
    }
}
