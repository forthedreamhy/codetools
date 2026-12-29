use crate::core::crontool::{self, ParseResult as CronParseResult};
use crate::core::timetool::{
    self, CommonTimestampItem, TimeToTimestampResult, TimestampToTimeResult,
};
use crate::ui::app::CodeToolsApp;
use crate::ui::theme::{
    Palette, card_frame, ghost_btn, input_box_frame, mini_btn, pill, primary_btn, secondary_btn,
    tab_btn,
};
use chrono::{Local, Utc};
use egui::{Color32, ComboBox, DragValue, Grid, RichText, TextEdit, TextStyle, Ui};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CronGenMode {
    Every,
    Question,
    Last,
    Range,
    Step,
    Specific,
}

#[derive(Debug, Clone)]
pub struct CronFieldState {
    pub mode: CronGenMode,
    pub start: i32,
    pub end: i32,
    pub step_start: i32,
    pub step: i32,
    pub specific: BTreeSet<i32>,
}

impl CronFieldState {
    fn new(mode: CronGenMode, start: i32, end: i32, step_start: i32, step: i32, init_spec: i32) -> Self {
        let mut specific = BTreeSet::new();
        specific.insert(init_spec);
        Self {
            mode,
            start,
            end,
            step_start,
            step,
            specific,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CronFieldTab {
    Sec,
    Min,
    Hour,
    Dom,
    Month,
    Dow,
}

pub struct TimePanelsState {
    // Timestamp
    pub ts_in: String,
    pub ts_unit: String,
    pub ts_to_time_tz: String,
    pub ts_live_paused: bool,
    pub ts_live_cached: i64,
    pub ts_to_time_res: Option<TimestampToTimeResult>,

    pub time_in: String,
    pub time_unit: String,
    pub time_to_ts_tz: String,
    pub time_to_ts_res: Option<TimeToTimestampResult>,

    pub common_ts: Vec<CommonTimestampItem>,

    // Cron
    pub cron_expr: String,
    pub cron_dow_mode: String,
    pub cron_count: usize,
    pub cron_result: Result<CronParseResult, String>,

    // Cron Visual Builder
    pub cron_gen_digits: usize, // 5 or 6
    pub cron_active_tab: CronFieldTab,
    pub cg_sec: CronFieldState,
    pub cg_min: CronFieldState,
    pub cg_hour: CronFieldState,
    pub cg_dom: CronFieldState,
    pub cg_month: CronFieldState,
    pub cg_dow: CronFieldState,
}

impl Default for TimePanelsState {
    fn default() -> Self {
        let now_s = Utc::now().timestamp();
        let now_local = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let common_ts = timetool::get_common_timestamps("Local").unwrap_or_default();
        let cron_expr = "0 */5 * * * ?".to_string();
        let cron_result = crontool::parse_and_preview(&cron_expr, "standard", 5);
        let ts_res = timetool::timestamp_to_time(&now_s.to_string(), "s", "Local").ok();
        let time_res = timetool::time_to_timestamp(&now_local, "s", "Local").ok();

        Self {
            ts_in: now_s.to_string(),
            ts_unit: "s".to_string(),
            ts_to_time_tz: "Local".to_string(),
            ts_live_paused: false,
            ts_live_cached: now_s,
            ts_to_time_res: ts_res,

            time_in: now_local,
            time_unit: "s".to_string(),
            time_to_ts_tz: "Local".to_string(),
            time_to_ts_res: time_res,

            common_ts,

            cron_expr,
            cron_dow_mode: "standard".to_string(),
            cron_count: 5,
            cron_result,

            cron_gen_digits: 6,
            cron_active_tab: CronFieldTab::Min,
            cg_sec: CronFieldState::new(CronGenMode::Specific, 0, 59, 0, 5, 0),
            cg_min: CronFieldState::new(CronGenMode::Step, 0, 59, 0, 5, 0),
            cg_hour: CronFieldState::new(CronGenMode::Every, 0, 23, 0, 1, 0),
            cg_dom: CronFieldState::new(CronGenMode::Every, 1, 31, 1, 1, 1),
            cg_month: CronFieldState::new(CronGenMode::Every, 1, 12, 1, 1, 1),
            cg_dow: CronFieldState::new(CronGenMode::Question, 1, 5, 1, 1, 1),
        }
    }
}

impl TimePanelsState {
    pub fn reset_cron_builder(&mut self) {
        self.cg_sec = CronFieldState::new(CronGenMode::Specific, 0, 59, 0, 5, 0);
        self.cg_min = CronFieldState::new(CronGenMode::Step, 0, 59, 0, 5, 0);
        self.cg_hour = CronFieldState::new(CronGenMode::Every, 0, 23, 0, 1, 0);
        self.cg_dom = CronFieldState::new(CronGenMode::Every, 1, 31, 1, 1, 1);
        self.cg_month = CronFieldState::new(CronGenMode::Every, 1, 12, 1, 1, 1);
        self.cg_dow = CronFieldState::new(
            if self.cron_gen_digits == 6 {
                CronGenMode::Question
            } else {
                CronGenMode::Every
            },
            1,
            5,
            1,
            1,
            1,
        );
    }

    pub fn field_expr(&self, tab: CronFieldTab) -> String {
        let (st, min_v, max_v, is_dow) = match tab {
            CronFieldTab::Sec => (&self.cg_sec, 0, 59, false),
            CronFieldTab::Min => (&self.cg_min, 0, 59, false),
            CronFieldTab::Hour => (&self.cg_hour, 0, 23, false),
            CronFieldTab::Dom => (&self.cg_dom, 1, 31, false),
            CronFieldTab::Month => (&self.cg_month, 1, 12, false),
            CronFieldTab::Dow => (&self.cg_dow, 1, 7, true),
        };
        let quartz = self.cron_dow_mode == "quartz";
        let map_dow = |v: i32| -> i32 {
            if !is_dow {
                return v;
            }
            if quartz {
                // UI: 1=周一..7=周日 -> Quartz: 1=周日, 2=周一..7=周六
                if v == 7 { 1 } else { v + 1 }
            } else {
                // Standard: 1=周一..6=周六, 0=周日
                if v == 7 { 0 } else { v }
            }
        };

        match st.mode {
            CronGenMode::Every => "*".to_string(),
            CronGenMode::Question => {
                if self.cron_gen_digits == 5 {
                    "*".to_string()
                } else {
                    "?".to_string()
                }
            }
            CronGenMode::Last => "L".to_string(),
            CronGenMode::Range => {
                let a = st.start.clamp(min_v, max_v);
                let b = st.end.clamp(min_v, max_v);
                let (lo, hi) = (a.min(b), a.max(b));
                if is_dow {
                    let ma = map_dow(lo);
                    let mb = map_dow(hi);
                    if ma <= mb {
                        format!("{ma}-{mb}")
                    } else {
                        (lo..=hi)
                            .map(|d| map_dow(d).to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    }
                } else {
                    format!("{lo}-{hi}")
                }
            }
            CronGenMode::Step => {
                let s = st.step_start.clamp(min_v, max_v);
                let step = st.step.max(1);
                if s == min_v && !is_dow {
                    format!("*/{step}")
                } else {
                    format!("{}/{step}", map_dow(s))
                }
            }
            CronGenMode::Specific => {
                if st.specific.is_empty() {
                    map_dow(min_v).to_string()
                } else {
                    st.specific
                        .iter()
                        .map(|&v| map_dow(v).to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                }
            }
        }
    }

    pub fn sync_cron_from_builder(&mut self) {
        let keys: &[CronFieldTab] = if self.cron_gen_digits == 6 {
            &[
                CronFieldTab::Sec,
                CronFieldTab::Min,
                CronFieldTab::Hour,
                CronFieldTab::Dom,
                CronFieldTab::Month,
                CronFieldTab::Dow,
            ]
        } else {
            &[
                CronFieldTab::Min,
                CronFieldTab::Hour,
                CronFieldTab::Dom,
                CronFieldTab::Month,
                CronFieldTab::Dow,
            ]
        };
        self.cron_expr = keys
            .iter()
            .map(|&k| self.field_expr(k))
            .collect::<Vec<_>>()
            .join(" ");
        self.cron_result =
            crontool::parse_and_preview(&self.cron_expr, &self.cron_dow_mode, self.cron_count);
    }
}

impl CodeToolsApp {
    // ==================== 时间戳 ====================

    pub fn run_timestamp_to_time(&mut self) {
        match timetool::timestamp_to_time(
            &self.time.ts_in,
            &self.time.ts_unit,
            &self.time.ts_to_time_tz,
        ) {
            Ok(res) => {
                self.time.ts_to_time_res = Some(res);
                self.toast_ok("时间戳转换成功");
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_time_to_timestamp(&mut self) {
        match timetool::time_to_timestamp(
            &self.time.time_in,
            &self.time.time_unit,
            &self.time.time_to_ts_tz,
        ) {
            Ok(res) => {
                self.time.time_to_ts_res = Some(res);
                self.toast_ok("时间转时间戳成功");
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn refresh_common_timestamps(&mut self) {
        if let Ok(list) = timetool::get_common_timestamps(&self.time.ts_to_time_tz) {
            self.time.common_ts = list;
        }
    }

    pub fn render_timestamp_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        if !self.time.ts_live_paused {
            self.time.ts_live_cached = Utc::now().timestamp();
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        let mut copy_req: Option<(String, &str)> = None;
        let mut run_ts2t = false;
        let mut run_t2ts = false;
        let mut refresh_common = false;

        ui.columns(2, |cols| {
            // 左卡片：Unix时间戳 → 时间
            card_frame(p).show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Unix时间戳 → 时间").strong().size(14.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let prev = self.time.ts_to_time_tz.clone();
                        tz_combo(ui, "ts_to_time_tz", &mut self.time.ts_to_time_tz);
                        if self.time.ts_to_time_tz != prev {
                            refresh_common = true;
                            run_ts2t = true;
                        }
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("时间戳").color(p.text_muted));
                    let resp = ui.add(
                        TextEdit::singleline(&mut self.time.ts_in)
                            .font(TextStyle::Monospace)
                            .desired_width(180.0)
                            .hint_text("输入时间戳"),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        run_ts2t = true;
                    }
                    unit_combo(ui, "ts_unit_combo", &mut self.time.ts_unit);
                });

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if secondary_btn(ui, p, "转换").clicked() {
                        run_ts2t = true;
                    }
                    let live_str = self.time.ts_live_cached.to_string();
                    if ghost_btn(ui, p, &format!("当前: {live_str}")).clicked() {
                        copy_req = Some((live_str.clone(), "已复制当前时间戳"));
                    }
                    if mini_btn(ui, p, "填入", false).clicked() {
                        self.time.ts_in = live_str;
                        self.time.ts_unit = "s".to_string();
                        run_ts2t = true;
                    }
                    let pause_lbl = if self.time.ts_live_paused { "继续" } else { "暂停" };
                    if mini_btn(ui, p, pause_lbl, false).clicked() {
                        self.time.ts_live_paused = !self.time.ts_live_paused;
                    }
                });

                ui.add_space(8.0);
                input_box_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(res) = &self.time.ts_to_time_res {
                        let main_val = if self.time.ts_unit == "s" {
                            res.formatted.clone()
                        } else {
                            res.formatted_ms.clone()
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&main_val)
                                    .monospace()
                                    .size(16.0)
                                    .strong()
                                    .color(p.primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if mini_btn(ui, p, "复制", true).clicked() {
                                        copy_req = Some((main_val.clone(), "已复制时间"));
                                    }
                                },
                            );
                        });
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · ISO: {}",
                                res.weekday, res.timezone, res.iso8601
                            ))
                            .monospace()
                            .size(12.0)
                            .color(p.text_muted),
                        );
                    } else {
                        ui.label(RichText::new("点击「转换」").color(p.text_dim));
                    }
                });
            });

            // 右卡片：时间 → Unix时间戳
            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("时间 → Unix时间戳").strong().size(14.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let prev = self.time.time_to_ts_tz.clone();
                        tz_combo(ui, "time_to_ts_tz", &mut self.time.time_to_ts_tz);
                        if self.time.time_to_ts_tz != prev {
                            run_t2ts = true;
                        }
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("时间").color(p.text_muted));
                    let resp = ui.add(
                        TextEdit::singleline(&mut self.time.time_in)
                            .font(TextStyle::Monospace)
                            .desired_width(185.0)
                            .hint_text("如 2026-12-16 09:25:51"),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        run_t2ts = true;
                    }
                    unit_combo(ui, "time_unit_combo", &mut self.time.time_unit);
                });

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if secondary_btn(ui, p, "转换").clicked() {
                        run_t2ts = true;
                    }
                    if ghost_btn(ui, p, "当前时间").clicked() {
                        self.time.time_in = if self.time.time_to_ts_tz == "UTC" {
                            Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
                        } else {
                            Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
                        };
                        run_t2ts = true;
                    }
                });

                ui.add_space(8.0);
                input_box_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(res) = &self.time.time_to_ts_res {
                        let val = res.value.clone();
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&val)
                                    .monospace()
                                    .size(16.0)
                                    .strong()
                                    .color(p.secondary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if mini_btn(ui, p, "复制", true).clicked() {
                                        copy_req = Some((val.clone(), "已复制时间戳"));
                                    }
                                },
                            );
                        });
                        ui.label(
                            RichText::new(format!(
                                "秒: {} · 毫秒: {} · {}",
                                res.seconds, res.millis, res.timezone
                            ))
                            .monospace()
                            .size(12.0)
                            .color(p.text_muted),
                        );
                    } else {
                        ui.label(RichText::new("点击「转换」").color(p.text_dim));
                    }
                });
            });
        });

        ui.add_space(10.0);

        // 下方：常用零点时间戳表
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("常用零点时间戳").strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "刷新", false).clicked() {
                        refresh_common = true;
                    }
                    ui.label(RichText::new("点击数值复制").size(12.0).color(p.text_dim));
                });
            });
            ui.add_space(6.0);

            Grid::new("common_ts_table")
                .num_columns(4)
                .striped(true)
                .spacing([24.0, 8.0])
                .min_col_width(140.0)
                .show(ui, |ui| {
                    ui.label(RichText::new("名称").color(p.text_muted).strong());
                    ui.label(RichText::new("格式化时间").color(p.text_muted).strong());
                    ui.label(RichText::new("时间戳 (s)").color(p.text_muted).strong());
                    ui.label(RichText::new("时间戳 (ms)").color(p.text_muted).strong());
                    ui.end_row();

                    for item in &self.time.common_ts {
                        ui.label(RichText::new(&item.name).strong());
                        if ui
                            .selectable_label(false, RichText::new(&item.formatted).monospace())
                            .clicked()
                        {
                            copy_req = Some((item.formatted.clone(), "已复制格式化时间"));
                        }
                        let s_str = item.seconds.to_string();
                        if ui
                            .selectable_label(
                                false,
                                RichText::new(&s_str).monospace().color(p.primary),
                            )
                            .clicked()
                        {
                            copy_req = Some((s_str, "已复制秒级时间戳"));
                        }
                        let ms_str = item.millis.to_string();
                        if ui
                            .selectable_label(
                                false,
                                RichText::new(&ms_str).monospace().color(p.secondary),
                            )
                            .clicked()
                        {
                            copy_req = Some((ms_str, "已复制毫秒级时间戳"));
                        }
                        ui.end_row();
                    }
                });
        });

        if refresh_common {
            self.refresh_common_timestamps();
        }
        if run_ts2t {
            self.run_timestamp_to_time();
        }
        if run_t2ts {
            self.run_time_to_timestamp();
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    // ==================== CRON ====================

    pub fn run_cron_parse(&mut self, silent: bool) {
        let res = crontool::parse_and_preview(
            &self.time.cron_expr,
            &self.time.cron_dow_mode,
            self.time.cron_count,
        );
        match &res {
            Ok(_) => {
                if !silent {
                    self.toast_ok("Cron 解析成功");
                }
            }
            Err(e) => {
                if !silent {
                    self.toast_err(e.clone());
                }
            }
        }
        self.time.cron_result = res;
    }

    pub fn render_cron_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut run_parse: Option<bool> = None; // Some(silent)

        // 顶部输入 + 快捷示例
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut self.time.cron_expr)
                        .font(TextStyle::Monospace)
                        .desired_width(280.0)
                        .hint_text("输入 5 / 6 / 7 位 Cron 表达式"),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    run_parse = Some(false);
                }

                let prev_mode = self.time.cron_dow_mode.clone();
                ComboBox::from_id_salt("cron_dow_mode")
                    .selected_text(if self.time.cron_dow_mode == "quartz" {
                        "Quartz 周 (1=周日)"
                    } else {
                        "标准周 (1=周一)"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.time.cron_dow_mode,
                            "standard".into(),
                            "标准周 (1=周一)",
                        );
                        ui.selectable_value(
                            &mut self.time.cron_dow_mode,
                            "quartz".into(),
                            "Quartz 周 (1=周日)",
                        );
                    });
                if self.time.cron_dow_mode != prev_mode {
                    run_parse = Some(true);
                }

                let prev_cnt = self.time.cron_count;
                ComboBox::from_id_salt("cron_count_combo")
                    .width(90.0)
                    .selected_text(format!("下 {} 次", self.time.cron_count))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.time.cron_count, 5, "下 5 次");
                        ui.selectable_value(&mut self.time.cron_count, 10, "下 10 次");
                    });
                if self.time.cron_count != prev_cnt {
                    run_parse = Some(true);
                }

                if primary_btn(ui, p, "解析").clicked() {
                    run_parse = Some(false);
                }
                if ghost_btn(ui, p, "复制").clicked() {
                    copy_req = Some((self.time.cron_expr.clone(), "已复制 Cron 表达式"));
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("常用示例：").size(12.0).color(p.text_muted));
                let examples = [
                    ("每分钟", "0 * * * * ?"),
                    ("每 5 分钟", "0 */5 * * * ?"),
                    ("每 30 分钟", "0 0/30 * * * ?"),
                    ("每小时整点", "0 0 * * * ?"),
                    ("每天 0 点", "0 0 0 * * ?"),
                    ("每天 9:30", "0 30 9 * * ?"),
                    ("工作日 9 点", "0 0 9 ? * MON-FRI"),
                    ("每周一 0 点", "0 0 0 ? * MON"),
                    ("每月 1 号 0 点", "0 0 0 1 * ?"),
                    ("月末 0 点", "0 0 0 L * ?"),
                ];
                for (lbl, expr) in examples {
                    if mini_btn(ui, p, lbl, false).clicked() {
                        self.time.cron_expr = expr.to_string();
                        run_parse = Some(false);
                    }
                }
            });
        });

        ui.add_space(8.0);

        // 中部：中文解析 + 未来执行时间
        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                let badge = match &self.time.cron_result {
                    Ok(r) => r.format.clone(),
                    Err(_) => "解析失败".to_string(),
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new("中文解析").strong().size(14.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let bg = if self.time.cron_result.is_ok() {
                            Color32::from_rgba_unmultiplied(59, 130, 246, 36)
                        } else {
                            p.error_bg
                        };
                        let fg = if self.time.cron_result.is_ok() {
                            p.primary
                        } else {
                            p.danger
                        };
                        pill(ui, &badge, bg, fg);
                    });
                });
                ui.add_space(6.0);

                match &self.time.cron_result {
                    Ok(res) => {
                        input_box_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&res.summary).strong().color(p.secondary));
                        });
                        ui.add_space(6.0);
                        Grid::new("cron_breakdown_grid")
                            .num_columns(3)
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                for f in &res.fields {
                                    ui.label(RichText::new(&f.label).strong().color(p.text_muted));
                                    ui.label(RichText::new(&f.raw).monospace().color(p.primary));
                                    ui.label(&f.meaning);
                                    ui.end_row();
                                }
                            });
                    }
                    Err(e) => {
                        input_box_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(e).color(p.danger));
                        });
                    }
                }
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("接下来 {} 次执行时间", self.time.cron_count))
                            .strong()
                            .size(14.5),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("点击复制").size(12.0).color(p.text_dim));
                    });
                });
                ui.add_space(6.0);

                match &self.time.cron_result {
                    Ok(res) if !res.next_runs.is_empty() => {
                        Grid::new("cron_runs_grid")
                            .num_columns(3)
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                for r in &res.next_runs {
                                    ui.label(
                                        RichText::new(format!("#{}", r.index))
                                            .size(12.0)
                                            .color(p.text_dim),
                                    );
                                    if ui
                                        .selectable_label(false, RichText::new(&r.time).monospace())
                                        .clicked()
                                    {
                                        copy_req = Some((r.time.clone(), "已复制执行时间"));
                                    }
                                    ui.label(
                                        RichText::new(format!("{} · {}", r.weekday, r.relative))
                                            .size(12.0)
                                            .color(p.text_muted),
                                    );
                                    ui.end_row();
                                }
                            });
                    }
                    Ok(_) => {
                        ui.label(RichText::new("未来 100 年内无匹配执行时间").color(p.text_dim));
                    }
                    Err(_) => {
                        ui.label(RichText::new("请检查 Cron 语法是否正确").color(p.text_dim));
                    }
                }
            });
        });

        ui.add_space(8.0);

        // 下部：可视化生成器
        let mut builder_changed = false;
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("可视化生成器").strong().size(14.5));
                let prev_digits = self.time.cron_gen_digits;
                ComboBox::from_id_salt("cron_gen_digits")
                    .selected_text(if self.time.cron_gen_digits == 6 {
                        "6 位 (Spring / Quartz)"
                    } else {
                        "5 位 (Linux)"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.time.cron_gen_digits,
                            6,
                            "6 位 (Spring / Quartz)",
                        );
                        ui.selectable_value(&mut self.time.cron_gen_digits, 5, "5 位 (Linux)");
                    });
                if self.time.cron_gen_digits != prev_digits {
                    if self.time.cron_gen_digits == 5
                        && self.time.cron_active_tab == CronFieldTab::Sec
                    {
                        self.time.cron_active_tab = CronFieldTab::Min;
                    }
                    builder_changed = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "重置默认", false).clicked() {
                        self.time.reset_cron_builder();
                        builder_changed = true;
                    }
                });
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let tabs: &[(CronFieldTab, &str)] = if self.time.cron_gen_digits == 6 {
                    &[
                        (CronFieldTab::Sec, "秒"),
                        (CronFieldTab::Min, "分"),
                        (CronFieldTab::Hour, "时"),
                        (CronFieldTab::Dom, "日"),
                        (CronFieldTab::Month, "月"),
                        (CronFieldTab::Dow, "周"),
                    ]
                } else {
                    &[
                        (CronFieldTab::Min, "分"),
                        (CronFieldTab::Hour, "时"),
                        (CronFieldTab::Dom, "日"),
                        (CronFieldTab::Month, "月"),
                        (CronFieldTab::Dow, "周"),
                    ]
                };

                for &(tab, lbl) in tabs {
                    let expr_preview = self.time.field_expr(tab);
                    let active = self.time.cron_active_tab == tab;
                    if tab_btn(ui, p, &format!("{lbl}  {expr_preview}"), active).clicked() {
                        self.time.cron_active_tab = tab;
                    }
                }
            });

            ui.add_space(8.0);
            if render_cron_field_editor(ui, p, &mut self.time) {
                builder_changed = true;
            }
        });

        if builder_changed {
            self.time.sync_cron_from_builder();
        }
        if let Some(silent) = run_parse {
            self.run_cron_parse(silent);
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }
}

fn render_cron_field_editor(ui: &mut Ui, p: &Palette, state: &mut TimePanelsState) -> bool {
    let tab = state.cron_active_tab;
    let digits = state.cron_gen_digits;
    let (label, unit, min_v, max_v, allow_q, allow_l, is_dow) = match tab {
        CronFieldTab::Sec => ("秒", "秒", 0, 59, false, false, false),
        CronFieldTab::Min => ("分钟", "分钟", 0, 59, false, false, false),
        CronFieldTab::Hour => ("小时", "小时", 0, 23, false, false, false),
        CronFieldTab::Dom => ("日", "天", 1, 31, true, true, false),
        CronFieldTab::Month => ("月", "个月", 1, 12, false, false, false),
        CronFieldTab::Dow => ("周", "天", 1, 7, true, false, true),
    };

    let st = match tab {
        CronFieldTab::Sec => &mut state.cg_sec,
        CronFieldTab::Min => &mut state.cg_min,
        CronFieldTab::Hour => &mut state.cg_hour,
        CronFieldTab::Dom => &mut state.cg_dom,
        CronFieldTab::Month => &mut state.cg_month,
        CronFieldTab::Dow => &mut state.cg_dow,
    };

    let mut changed = false;

    if ui
        .radio_value(&mut st.mode, CronGenMode::Every, format!("每{label} (*)"))
        .changed()
    {
        changed = true;
    }

    if allow_q
        && digits == 6
        && ui
            .radio_value(&mut st.mode, CronGenMode::Question, "不指定 (?)")
            .changed()
    {
        changed = true;
    }

    if allow_l
        && ui
            .radio_value(&mut st.mode, CronGenMode::Last, "月末 (L)")
            .changed()
    {
        changed = true;
    }

    ui.horizontal(|ui| {
        if ui
            .radio_value(&mut st.mode, CronGenMode::Range, "周期：从")
            .changed()
        {
            changed = true;
        }
        if ui
            .add(DragValue::new(&mut st.start).range(min_v..=max_v))
            .changed()
        {
            st.mode = CronGenMode::Range;
            changed = true;
        }
        ui.label("到");
        if ui
            .add(DragValue::new(&mut st.end).range(min_v..=max_v))
            .changed()
        {
            st.mode = CronGenMode::Range;
            changed = true;
        }
        ui.label(if is_dow {
            "（1=周一 … 7=周日）"
        } else {
            label
        });
    });

    ui.horizontal(|ui| {
        if ui
            .radio_value(&mut st.mode, CronGenMode::Step, "间隔：从")
            .changed()
        {
            changed = true;
        }
        if ui
            .add(DragValue::new(&mut st.step_start).range(min_v..=max_v))
            .changed()
        {
            st.mode = CronGenMode::Step;
            changed = true;
        }
        ui.label("开始，每隔");
        if ui
            .add(DragValue::new(&mut st.step).range(1..=max_v.max(1)))
            .changed()
        {
            st.mode = CronGenMode::Step;
            changed = true;
        }
        ui.label(format!("{unit}执行一次"));
    });

    if ui
        .radio_value(&mut st.mode, CronGenMode::Specific, format!("指定{label}："))
        .changed()
    {
        changed = true;
    }

    let dow_names = ["", "周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    ui.horizontal_wrapped(|ui| {
        for v in min_v..=max_v {
            let txt = if is_dow {
                dow_names[v as usize].to_string()
            } else if max_v >= 10 && min_v == 0 {
                format!("{v:02}")
            } else {
                v.to_string()
            };
            let selected = st.mode == CronGenMode::Specific && st.specific.contains(&v);
            if tab_btn(ui, p, &txt, selected).clicked() {
                if st.mode != CronGenMode::Specific {
                    st.mode = CronGenMode::Specific;
                    st.specific.clear();
                    st.specific.insert(v);
                } else if st.specific.contains(&v) {
                    if st.specific.len() > 1 {
                        st.specific.remove(&v);
                    }
                } else {
                    st.specific.insert(v);
                }
                changed = true;
            }
        }
    });

    // 6 位模式下自动平衡 日 / 周 的 '?' 互斥
    if changed && digits == 6 {
        match tab {
            CronFieldTab::Dom
                if !matches!(state.cg_dom.mode, CronGenMode::Question | CronGenMode::Every) =>
            {
                state.cg_dow.mode = CronGenMode::Question;
            }
            CronFieldTab::Dow
                if !matches!(state.cg_dow.mode, CronGenMode::Question | CronGenMode::Every) =>
            {
                state.cg_dom.mode = CronGenMode::Question;
            }
            _ => {}
        }
    }

    changed
}

fn tz_combo(ui: &mut Ui, id: &str, tz: &mut String) {
    let label = match tz.as_str() {
        "Local" => "本地时区",
        "UTC" => "UTC",
        "Asia/Shanghai" => "Asia/Shanghai",
        "America/New_York" => "America/New_York",
        "Europe/London" => "Europe/London",
        "Asia/Tokyo" => "Asia/Tokyo",
        other => other,
    };
    ComboBox::from_id_salt(id)
        .width(135.0)
        .selected_text(label)
        .show_ui(ui, |ui| {
            ui.selectable_value(tz, "Local".into(), "本地时区");
            ui.selectable_value(tz, "UTC".into(), "UTC");
            ui.selectable_value(tz, "Asia/Shanghai".into(), "Asia/Shanghai");
            ui.selectable_value(tz, "Asia/Tokyo".into(), "Asia/Tokyo");
            ui.selectable_value(tz, "America/New_York".into(), "America/New_York");
            ui.selectable_value(tz, "Europe/London".into(), "Europe/London");
        });
}

fn unit_combo(ui: &mut Ui, id: &str, unit: &mut String) {
    ComboBox::from_id_salt(id)
        .width(96.0)
        .selected_text(match unit.as_str() {
            "ms" => "毫秒(ms)",
            "us" => "微秒(μs)",
            "ns" => "纳秒(ns)",
            _ => "秒(s)",
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(unit, "s".into(), "秒(s)");
            ui.selectable_value(unit, "ms".into(), "毫秒(ms)");
            ui.selectable_value(unit, "us".into(), "微秒(μs)");
            ui.selectable_value(unit, "ns".into(), "纳秒(ns)");
        });
}
