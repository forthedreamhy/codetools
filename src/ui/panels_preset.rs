use crate::core::preset::KeyPreset;
use crate::ui::app::{CodeToolsApp, ToolTab};
use crate::ui::theme::{
    Palette, card_frame, danger_btn, ghost_btn, input_box_frame, mini_btn, mono_multiline, pill,
    primary_btn,
};
use egui::{Color32, ComboBox, Context, RichText, TextEdit, TextStyle, Ui, Window};

#[derive(Default)]
pub struct PresetUiState {
    pub edit_modal_open: bool,
    pub edit_modal_title: String,
    pub draft: KeyPreset,

    pub import_modal_open: bool,
    pub import_json_text: String,
}

impl CodeToolsApp {
    pub fn open_new_preset_modal(&mut self) {
        self.preset_ui.edit_modal_title = "新增本地密钥预设".to_string();
        self.preset_ui.draft = KeyPreset {
            algo: "SM4".to_string(),
            mode: "CBC".to_string(),
            padding: "ZeroPadding".to_string(),
            cipher_mode: "C1C3C2".to_string(),
            output_type: "hex".to_string(),
            ..Default::default()
        };
        self.preset_ui.edit_modal_open = true;
    }

    pub fn open_save_preset_modal_from_algo(&mut self, algo: &str) {
        self.preset_ui.edit_modal_title = format!("将当前 {algo} 配置存为预设");
        let mut draft = KeyPreset {
            algo: algo.to_string(),
            ..Default::default()
        };
        match algo {
            "SM2" => {
                draft.public_key = self.crypto.sm2_pub.clone();
                draft.private_key = self.crypto.sm2_priv.clone();
                draft.cipher_mode = self.crypto.sm2_cipher_mode.clone();
                draft.output_type = self.crypto.sm2_out_mode.clone();
            }
            "SM4" => {
                draft.key = self.crypto.sm4_key.clone();
                draft.iv = self.crypto.sm4_iv.clone();
                draft.mode = self.crypto.sm4_mode.clone();
                draft.padding = self.crypto.sm4_padding.clone();
                draft.output_type = self.crypto.sm4_out_fmt.clone();
            }
            "AES" => {
                draft.key = self.crypto.aes_key.clone();
                draft.iv = self.crypto.aes_iv.clone();
                draft.mode = self.crypto.aes_mode.clone();
                draft.padding = self.crypto.aes_padding.clone();
                draft.output_type = self.crypto.aes_out_fmt.clone();
            }
            "RSA" => {
                draft.public_key = self.crypto.rsa_pub.clone();
                draft.private_key = self.crypto.rsa_priv.clone();
                draft.output_type = self.crypto.rsa_out_mode.clone();
            }
            _ => {}
        }
        self.preset_ui.draft = draft;
        self.preset_ui.edit_modal_open = true;
    }

    pub fn apply_preset_to_panel(&mut self, preset: &KeyPreset) {
        match preset.algo.as_str() {
            "SM2" => {
                self.crypto.sm2_pub = preset.public_key.clone();
                self.crypto.sm2_priv = preset.private_key.clone();
                if !preset.cipher_mode.is_empty() {
                    self.crypto.sm2_cipher_mode = preset.cipher_mode.clone();
                }
                if !preset.output_type.is_empty() {
                    self.crypto.sm2_out_mode = preset.output_type.clone();
                }
                self.crypto.sm2_preset_id = preset.id.clone();
            }
            "SM4" => {
                self.crypto.sm4_key = preset.key.clone();
                self.crypto.sm4_iv = preset.iv.clone();
                if !preset.mode.is_empty() {
                    self.crypto.sm4_mode = preset.mode.clone();
                }
                if !preset.padding.is_empty() {
                    self.crypto.sm4_padding = preset.padding.clone();
                }
                if !preset.output_type.is_empty() {
                    self.crypto.sm4_out_fmt = preset.output_type.clone();
                }
                self.crypto.sm4_preset_id = preset.id.clone();
            }
            "AES" => {
                self.crypto.aes_key = preset.key.clone();
                self.crypto.aes_iv = preset.iv.clone();
                if !preset.mode.is_empty() {
                    self.crypto.aes_mode = preset.mode.clone();
                }
                if !preset.padding.is_empty() {
                    self.crypto.aes_padding = preset.padding.clone();
                }
                if !preset.output_type.is_empty() {
                    self.crypto.aes_out_fmt = preset.output_type.clone();
                }
                self.crypto.aes_preset_id = preset.id.clone();
            }
            "RSA" => {
                self.crypto.rsa_pub = preset.public_key.clone();
                self.crypto.rsa_priv = preset.private_key.clone();
                if !preset.output_type.is_empty() {
                    self.crypto.rsa_out_mode = preset.output_type.clone();
                }
                self.crypto.rsa_preset_id = preset.id.clone();
            }
            _ => {}
        }
        self.toast_ok(format!("已填入预设「{}」", preset.name));
    }

    pub fn render_presets_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<(String, &str)> = None;
        let mut edit_target: Option<KeyPreset> = None;
        let mut delete_id: Option<String> = None;
        let mut use_target: Option<KeyPreset> = None;

        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("本地存储路径：").color(p.text_muted));
                ui.label(
                    RichText::new(&self.preset_file_path)
                        .monospace()
                        .size(12.0)
                        .color(p.text_main),
                );
                if mini_btn(ui, p, "复制路径", false).clicked() {
                    copy_req = Some((self.preset_file_path.clone(), "已复制预设文件路径"));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_btn(ui, p, "导出 JSON").clicked() {
                        match self.preset_store.export_json() {
                            Ok(raw) => {
                                copy_req = Some((raw, "已将全部预设 JSON 复制到剪贴板"));
                            }
                            Err(e) => self.toast_err(e),
                        }
                    }
                    if ghost_btn(ui, p, "导入 JSON").clicked() {
                        self.preset_ui.import_json_text.clear();
                        self.preset_ui.import_modal_open = true;
                    }
                    if primary_btn(ui, p, "+ 新增预设").clicked() {
                        self.open_new_preset_modal();
                    }
                });
            });
        });

        ui.add_space(10.0);

        if self.presets.is_empty() {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new("暂无本地密钥预设，点击右上角「+ 新增预设」或从算法页「存为预设」添加。")
                            .color(p.text_muted),
                    );
                    ui.add_space(24.0);
                });
            });
        } else {
            for item in &self.presets {
                card_frame(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        pill(
                            ui,
                            &item.algo,
                            Color32::from_rgba_unmultiplied(59, 130, 246, 40),
                            p.primary,
                        );
                        ui.label(RichText::new(&item.name).strong().size(14.5));
                        if !item.remark.is_empty() {
                            ui.label(RichText::new(&item.remark).color(p.text_muted).size(12.5));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if danger_btn(ui, p, "删除").clicked() {
                                delete_id = Some(item.id.clone());
                            }
                            if ghost_btn(ui, p, "编辑").clicked() {
                                edit_target = Some(item.clone());
                            }
                            if primary_btn(ui, p, "填入使用").clicked() {
                                use_target = Some(item.clone());
                            }
                        });
                    });

                    ui.add_space(6.0);
                    input_box_frame(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let is_sym = item.algo == "SM4" || item.algo == "AES";
                        if is_sym {
                            ui.label(
                                RichText::new(format!(
                                    "Key: {}   |   IV: {}   |   {} / {} / {}",
                                    preview_secret(&item.key),
                                    preview_secret(&item.iv),
                                    if item.mode.is_empty() { "CBC" } else { &item.mode },
                                    if item.padding.is_empty() {
                                        "ZeroPadding"
                                    } else {
                                        &item.padding
                                    },
                                    if item.output_type.is_empty() {
                                        "HEX"
                                    } else {
                                        &item.output_type
                                    }
                                    .to_uppercase()
                                ))
                                .monospace()
                                .size(12.0)
                                .color(p.text_muted),
                            );
                        } else {
                            let cm = if item.algo == "SM2" {
                                format!(
                                    "{} / ",
                                    if item.cipher_mode.is_empty() {
                                        "C1C3C2"
                                    } else {
                                        &item.cipher_mode
                                    }
                                )
                            } else {
                                String::new()
                            };
                            ui.label(
                                RichText::new(format!(
                                    "公钥: {}   |   私钥: {}   |   参数: {}{}",
                                    preview_secret(&item.public_key),
                                    preview_secret(&item.private_key),
                                    cm,
                                    if item.output_type.is_empty() {
                                        "HEX"
                                    } else {
                                        &item.output_type
                                    }
                                    .to_uppercase()
                                ))
                                .monospace()
                                .size(12.0)
                                .color(p.text_muted),
                            );
                        }
                        if !item.updated_at.is_empty() {
                            ui.label(
                                RichText::new(format!("更新于 {}", item.updated_at))
                                    .size(11.0)
                                    .color(p.text_dim),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
            }
        }

        if let Some(target) = edit_target {
            self.preset_ui.edit_modal_title = format!("编辑预设 · {}", target.name);
            self.preset_ui.draft = target;
            self.preset_ui.edit_modal_open = true;
        }
        if let Some(id) = delete_id {
            match self.preset_store.delete(&id) {
                Ok(list) => {
                    self.presets = list;
                    self.toast_ok("预设已删除");
                }
                Err(e) => self.toast_err(e),
            }
        }
        if let Some(target) = use_target {
            self.apply_preset_to_panel(&target);
            self.current_tab = match target.algo.as_str() {
                "SM2" => ToolTab::Sm2,
                "SM4" => ToolTab::Sm4,
                "AES" => ToolTab::Aes,
                "RSA" => ToolTab::Rsa,
                _ => self.current_tab,
            };
        }
        if let Some((txt, msg)) = copy_req {
            self.copy_text(&ctx, &txt, msg);
        }
    }

    /// 渲染新增/编辑预设弹窗 & 导入 JSON 弹窗。
    pub fn render_preset_modals(&mut self, ctx: &Context, p: &Palette) {
        if self.preset_ui.edit_modal_open {
            let mut open = true;
            let mut do_save = false;
            let mut do_close = false;
            let title = self.preset_ui.edit_modal_title.clone();

            Window::new(title)
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(540.0)
                .show(ctx, |ui| {
                    let d = &mut self.preset_ui.draft;
                    ui.columns(2, |cols| {
                        cols[0].label(RichText::new("预设名称 *").strong());
                        cols[0].add(
                            TextEdit::singleline(&mut d.name)
                                .desired_width(f32::INFINITY)
                                .hint_text("如：测试环境 SM4"),
                        );

                        cols[1].label(RichText::new("所属算法 *").strong());
                        ComboBox::from_id_salt("pm_algo_combo")
                            .width(180.0)
                            .selected_text(d.algo.as_str())
                            .show_ui(&mut cols[1], |ui| {
                                for a in ["SM2", "SM4", "AES", "RSA"] {
                                    ui.selectable_value(&mut d.algo, a.to_string(), a);
                                }
                            });
                    });

                    ui.add_space(8.0);
                    let is_sym = d.algo == "SM4" || d.algo == "AES";
                    if is_sym {
                        ui.columns(2, |cols| {
                            cols[0].label(RichText::new("密钥 Key").strong());
                            cols[0].add(
                                TextEdit::singleline(&mut d.key)
                                    .font(TextStyle::Monospace)
                                    .desired_width(f32::INFINITY),
                            );
                            cols[1].label(RichText::new("偏移量 IV").strong());
                            cols[1].add(
                                TextEdit::singleline(&mut d.iv)
                                    .font(TextStyle::Monospace)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label("模式");
                            if d.mode.is_empty() {
                                d.mode = "CBC".to_string();
                            }
                            ComboBox::from_id_salt("pm_mode_combo")
                                .width(85.0)
                                .selected_text(d.mode.as_str())
                                .show_ui(ui, |ui| {
                                    for m in ["CBC", "ECB", "CFB", "OFB", "CTR"] {
                                        ui.selectable_value(&mut d.mode, m.to_string(), m);
                                    }
                                });

                            ui.label("填充");
                            if d.padding.is_empty() {
                                d.padding = "ZeroPadding".to_string();
                            }
                            ComboBox::from_id_salt("pm_pad_combo")
                                .width(130.0)
                                .selected_text(d.padding.as_str())
                                .show_ui(ui, |ui| {
                                    for pad in [
                                        "ZeroPadding",
                                        "PKCS5Padding",
                                        "NoPadding",
                                        "ISO10126Padding",
                                    ] {
                                        ui.selectable_value(&mut d.padding, pad.to_string(), pad);
                                    }
                                });

                            ui.label("输出");
                            if d.output_type.is_empty() || d.output_type == "bcd" {
                                d.output_type = "hex".to_string();
                            }
                            ComboBox::from_id_salt("pm_out_sym_combo")
                                .width(85.0)
                                .selected_text(d.output_type.as_str())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut d.output_type, "hex".into(), "hex");
                                    ui.selectable_value(
                                        &mut d.output_type,
                                        "base64".into(),
                                        "base64",
                                    );
                                });
                        });
                    } else {
                        ui.label(RichText::new("公钥").strong());
                        mono_multiline(ui, "pm_pub", &mut d.public_key, 2, "公钥", false);
                        ui.add_space(4.0);
                        ui.label(RichText::new("私钥").strong());
                        mono_multiline(ui, "pm_priv", &mut d.private_key, 2, "私钥", false);
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if d.algo == "SM2" {
                                ui.label("SM2 标准");
                                if d.cipher_mode.is_empty() {
                                    d.cipher_mode = "C1C3C2".to_string();
                                }
                                ComboBox::from_id_salt("pm_sm2_cm")
                                    .width(100.0)
                                    .selected_text(d.cipher_mode.as_str())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut d.cipher_mode,
                                            "C1C3C2".into(),
                                            "C1C3C2",
                                        );
                                        ui.selectable_value(
                                            &mut d.cipher_mode,
                                            "C1C2C3".into(),
                                            "C1C2C3",
                                        );
                                    });
                            }
                            ui.label("输出格式");
                            if d.output_type.is_empty() {
                                d.output_type = "hex".to_string();
                            }
                            ComboBox::from_id_salt("pm_out_asym_combo")
                                .width(90.0)
                                .selected_text(d.output_type.as_str())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut d.output_type, "hex".into(), "hex");
                                    ui.selectable_value(&mut d.output_type, "bcd".into(), "bcd");
                                    ui.selectable_value(
                                        &mut d.output_type,
                                        "base64".into(),
                                        "base64",
                                    );
                                });
                        });
                    }

                    ui.add_space(6.0);
                    ui.label(RichText::new("备注").strong());
                    ui.add(
                        TextEdit::singleline(&mut d.remark)
                            .desired_width(f32::INFINITY)
                            .hint_text("可选"),
                    );

                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if primary_btn(ui, p, "保存到本地").clicked() {
                            do_save = true;
                        }
                        if ghost_btn(ui, p, "取消").clicked() {
                            do_close = true;
                        }
                    });
                });

            if !open || do_close {
                self.preset_ui.edit_modal_open = false;
            }
            if do_save {
                let mut item = self.preset_ui.draft.clone();
                if item.algo == "SM4" || item.algo == "AES" {
                    item.public_key.clear();
                    item.private_key.clear();
                    item.cipher_mode.clear();
                } else {
                    item.key.clear();
                    item.iv.clear();
                    item.mode.clear();
                    item.padding.clear();
                    if item.algo != "SM2" {
                        item.cipher_mode.clear();
                    }
                }
                match self.preset_store.save(item) {
                    Ok(list) => {
                        self.presets = list;
                        self.preset_ui.edit_modal_open = false;
                        self.toast_ok("预设已保存到本地");
                    }
                    Err(e) => self.toast_err(e),
                }
            }
        }

        if self.preset_ui.import_modal_open {
            let mut open = true;
            let mut do_import = false;
            let mut do_close = false;

            Window::new("导入本地密钥预设 JSON")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new("预设 JSON 数组（按 id 合并）").color(p.text_muted));
                    mono_multiline(
                        ui,
                        "import_preset_json_box",
                        &mut self.preset_ui.import_json_text,
                        9,
                        "[\n  {\n    \"name\": \"测试 SM4\",\n    \"algo\": \"SM4\",\n    \"key\": \"16字节密钥\",\n    \"iv\": \"16字节IV\",\n    \"mode\": \"CBC\",\n    \"padding\": \"ZeroPadding\",\n    \"outputType\": \"hex\"\n  }\n]",
                        false,
                    );
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if primary_btn(ui, p, "确认导入").clicked() {
                            do_import = true;
                        }
                        if ghost_btn(ui, p, "取消").clicked() {
                            do_close = true;
                        }
                    });
                });

            if !open || do_close {
                self.preset_ui.import_modal_open = false;
            }
            if do_import {
                match self
                    .preset_store
                    .import_json(&self.preset_ui.import_json_text)
                {
                    Ok(list) => {
                        let cnt = list.len();
                        self.presets = list;
                        self.preset_ui.import_modal_open = false;
                        self.toast_ok(format!("导入完成，当前共 {cnt} 条本地预设"));
                    }
                    Err(e) => self.toast_err(e),
                }
            }
        }
    }
}

fn preview_secret(s: &str) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= 20 {
        s.to_string()
    } else {
        let head: String = chars[..10].iter().collect();
        let tail: String = chars[chars.len() - 6..].iter().collect();
        format!("{head}…{tail}")
    }
}
