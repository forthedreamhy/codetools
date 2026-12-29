use crate::core::crypto;
use crate::core::preset::KeyPreset;
use crate::ui::app::CodeToolsApp;
use crate::ui::theme::{
    Palette, card_frame, counter_text, ghost_btn, mini_btn, mono_multiline, primary_btn,
    secondary_btn,
};
use egui::{ComboBox, RichText, TextEdit, TextStyle, Ui};
use std::time::Instant;

pub struct CryptoPanelsState {
    // SM2
    pub sm2_preset_id: String,
    pub sm2_pub: String,
    pub sm2_priv: String,
    pub sm2_out_mode: String,
    pub sm2_cipher_mode: String,
    pub sm2_charset: String,
    pub sm2_input: String,
    pub sm2_output: String,

    // SM3
    pub sm3_input: String,
    pub sm3_output: String,

    // SM4
    pub sm4_preset_id: String,
    pub sm4_key: String,
    pub sm4_iv: String,
    pub sm4_mode: String,
    pub sm4_padding: String,
    pub sm4_out_fmt: String,
    pub sm4_charset: String,
    pub sm4_input: String,
    pub sm4_output: String,

    // AES
    pub aes_preset_id: String,
    pub aes_key: String,
    pub aes_iv: String,
    pub aes_mode: String,
    pub aes_padding: String,
    pub aes_out_fmt: String,
    pub aes_charset: String,
    pub aes_input: String,
    pub aes_output: String,

    // RSA
    pub rsa_preset_id: String,
    pub rsa_bits: usize,
    pub rsa_pub: String,
    pub rsa_priv: String,
    pub rsa_out_mode: String,
    pub rsa_charset: String,
    pub rsa_input: String,
    pub rsa_output: String,

    // Base64
    pub b64_input: String,
    pub b64_output: String,

    // MD5
    pub md5_input: String,
    pub md5_output: String,

    // SHA
    pub sha_type: String,
    pub sha_input: String,
    pub sha_output: String,

    // Hex
    pub hex_charset: String,
    pub hex_input: String,
    pub hex_output: String,
}

impl Default for CryptoPanelsState {
    fn default() -> Self {
        Self {
            sm2_preset_id: String::new(),
            sm2_pub: String::new(),
            sm2_priv: String::new(),
            sm2_out_mode: "hex".to_string(),
            sm2_cipher_mode: "C1C3C2".to_string(),
            sm2_charset: "UTF-8".to_string(),
            sm2_input: String::new(),
            sm2_output: String::new(),

            sm3_input: String::new(),
            sm3_output: String::new(),

            sm4_preset_id: String::new(),
            sm4_key: String::new(),
            sm4_iv: String::new(),
            sm4_mode: "CBC".to_string(),
            sm4_padding: "ZeroPadding".to_string(),
            sm4_out_fmt: "hex".to_string(),
            sm4_charset: "UTF-8".to_string(),
            sm4_input: String::new(),
            sm4_output: String::new(),

            aes_preset_id: String::new(),
            aes_key: String::new(),
            aes_iv: String::new(),
            aes_mode: "CBC".to_string(),
            aes_padding: "ZeroPadding".to_string(),
            aes_out_fmt: "hex".to_string(),
            aes_charset: "UTF-8".to_string(),
            aes_input: String::new(),
            aes_output: String::new(),

            rsa_preset_id: String::new(),
            rsa_bits: 2048,
            rsa_pub: String::new(),
            rsa_priv: String::new(),
            rsa_out_mode: "hex".to_string(),
            rsa_charset: "UTF-8".to_string(),
            rsa_input: String::new(),
            rsa_output: String::new(),

            b64_input: String::new(),
            b64_output: String::new(),

            md5_input: String::new(),
            md5_output: String::new(),

            sha_type: "SHA256".to_string(),
            sha_input: String::new(),
            sha_output: String::new(),

            hex_charset: "UTF-8".to_string(),
            hex_input: String::new(),
            hex_output: String::new(),
        }
    }
}

fn preset_bar(
    ui: &mut Ui,
    p: &Palette,
    algo: &str,
    selected_id: &mut String,
    presets: &[KeyPreset],
    extra_right: impl FnOnce(&mut Ui),
) -> (Option<KeyPreset>, bool) {
    let mut to_apply = None;
    let mut save_clicked = false;
    let filtered: Vec<&KeyPreset> = presets.iter().filter(|it| it.algo == algo).collect();
    if !selected_id.is_empty() && !filtered.iter().any(|it| it.id == *selected_id) {
        selected_id.clear();
    }

    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("密钥预设").color(p.text_muted).strong());
            let selected_label = filtered
                .iter()
                .find(|it| it.id == *selected_id)
                .map(|it| it.name.clone())
                .unwrap_or_else(|| {
                    if filtered.is_empty() {
                        format!("暂无本地 {algo} 预设")
                    } else {
                        format!("-- 选择 {algo} 预设 ({}) --", filtered.len())
                    }
                });

            ComboBox::from_id_salt(format!("preset_picker_{algo}"))
                .width(220.0)
                .selected_text(selected_label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(selected_id, String::new(), "-- 不选择 --");
                    for item in &filtered {
                        ui.selectable_value(selected_id, item.id.clone(), &item.name);
                    }
                });

            if ghost_btn(ui, p, "填入").clicked()
                && let Some(found) = filtered.iter().find(|it| it.id == *selected_id)
            {
                to_apply = Some((*found).clone());
            }
            if ghost_btn(ui, p, "存为预设").clicked() {
                save_clicked = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), extra_right);
        });
    });

    (to_apply, save_clicked)
}

impl CodeToolsApp {
    // ==================== SM2 ====================

    pub fn run_sm2_encrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::sm2_encrypt(
            &c.sm2_pub,
            &c.sm2_input,
            &c.sm2_out_mode,
            &c.sm2_cipher_mode,
            &c.sm2_charset,
        ) {
            Ok(out) => {
                self.crypto.sm2_output = out;
                self.toast_ok(format!(
                    "SM2 加密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_sm2_decrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::sm2_decrypt(
            &c.sm2_priv,
            &c.sm2_input,
            &c.sm2_out_mode,
            &c.sm2_cipher_mode,
            &c.sm2_charset,
        ) {
            Ok(out) => {
                self.crypto.sm2_output = out;
                self.toast_ok(format!(
                    "SM2 解密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_sm2_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut gen_clicked = false;
        let presets_snapshot = self.presets.clone();
        let (apply_preset, save_clicked) = preset_bar(
            ui,
            p,
            "SM2",
            &mut self.crypto.sm2_preset_id,
            &presets_snapshot,
            |ui| {
                if ghost_btn(ui, p, "生成密钥对").clicked() {
                    gen_clicked = true;
                }
            },
        );
        if let Some(preset) = apply_preset {
            self.apply_preset_to_panel(&preset);
        }
        if save_clicked {
            self.open_save_preset_modal_from_algo("SM2");
        }
        if gen_clicked {
            let t0 = Instant::now();
            match crypto::generate_sm2_key_pair() {
                Ok(kp) => {
                    self.crypto.sm2_pub = kp.public_key;
                    self.crypto.sm2_priv = kp.private_key;
                    self.toast_ok(format!(
                        "已生成新 SM2 密钥对 ({:.1} ms)",
                        t0.elapsed().as_secs_f64() * 1000.0
                    ));
                }
                Err(e) => self.toast_err(e),
            }
        }

        ui.add_space(8.0);
        let mut copy_req: Option<String> = None;

        card_frame(p).show(ui, |ui| {
            ui.columns(2, |cols| {
                cols[0].horizontal(|ui| {
                    ui.label(RichText::new("公钥").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "清空", false).clicked() {
                            self.crypto.sm2_pub.clear();
                        }
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some(self.crypto.sm2_pub.clone());
                        }
                    });
                });
                cols[0].add(
                    TextEdit::singleline(&mut self.crypto.sm2_pub)
                        .font(TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .hint_text("Hex 或 PEM 公钥"),
                );

                cols[1].horizontal(|ui| {
                    ui.label(RichText::new("私钥").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "清空", false).clicked() {
                            self.crypto.sm2_priv.clear();
                        }
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some(self.crypto.sm2_priv.clone());
                        }
                    });
                });
                cols[1].add(
                    TextEdit::singleline(&mut self.crypto.sm2_priv)
                        .font(TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .hint_text("Hex 或 PEM 私钥"),
                );
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("编码模式").color(p.text_muted));
                ComboBox::from_id_salt("sm2_out_mode")
                    .selected_text(match self.crypto.sm2_out_mode.as_str() {
                        "bcd" => "BCD (大写)",
                        "base64" => "Base64",
                        _ => "Hex (小写)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.crypto.sm2_out_mode, "hex".into(), "Hex (小写)");
                        ui.selectable_value(&mut self.crypto.sm2_out_mode, "bcd".into(), "BCD (大写)");
                        ui.selectable_value(&mut self.crypto.sm2_out_mode, "base64".into(), "Base64");
                    });

                ui.add_space(12.0);
                ui.label(RichText::new("密文标准").color(p.text_muted));
                ComboBox::from_id_salt("sm2_cipher_mode")
                    .selected_text(match self.crypto.sm2_cipher_mode.as_str() {
                        "C1C2C3" => "C1C2C3 (旧版)",
                        _ => "C1C3C2 (标准)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.crypto.sm2_cipher_mode, "C1C3C2".into(), "C1C3C2 (标准)");
                        ui.selectable_value(&mut self.crypto.sm2_cipher_mode, "C1C2C3".into(), "C1C2C3 (旧版)");
                    });

                ui.add_space(12.0);
                ui.label(RichText::new("字符编码").color(p.text_muted));
                charset_combo(ui, "sm2_charset", &mut self.crypto.sm2_charset);
            });
        });

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "sm2",
            "输入明文或密文",
            "处理结果",
            "公钥加密",
            Some("私钥解密"),
            |app| app.run_sm2_encrypt(),
            Some(|app: &mut CodeToolsApp| app.run_sm2_decrypt()),
            |app| &mut app.crypto.sm2_input,
            |app| &mut app.crypto.sm2_output,
        );

        if let Some(txt) = copy_req {
            self.copy_text(&ctx, &txt, "已复制到剪贴板");
        }
    }

    // ==================== SM3 ====================

    pub fn run_sm3(&mut self) {
        let t0 = Instant::now();
        self.crypto.sm3_output = crypto::sm3_hash(&self.crypto.sm3_input);
        self.toast_ok(format!(
            "SM3 摘要计算完成 ({:.1} ms)",
            t0.elapsed().as_secs_f64() * 1000.0
        ));
    }

    pub fn render_sm3_panel(&mut self, ui: &mut Ui, p: &Palette) {
        self.render_crypto_io(
            ui,
            p,
            "sm3",
            "输入文本",
            "SM3 摘要结果（64 位小写 Hex）",
            "计算摘要",
            None,
            |app| app.run_sm3(),
            None,
            |app| &mut app.crypto.sm3_input,
            |app| &mut app.crypto.sm3_output,
        );
    }

    // ==================== SM4 ====================

    pub fn run_sm4_encrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::symmetric_encrypt(
            "SM4",
            &c.sm4_input,
            &c.sm4_key,
            &c.sm4_iv,
            &c.sm4_mode,
            &c.sm4_padding,
            &c.sm4_out_fmt,
            &c.sm4_charset,
        ) {
            Ok(out) => {
                self.crypto.sm4_output = out;
                self.toast_ok(format!(
                    "SM4 加密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_sm4_decrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::symmetric_decrypt(
            "SM4",
            &c.sm4_input,
            &c.sm4_key,
            &c.sm4_iv,
            &c.sm4_mode,
            &c.sm4_padding,
            &c.sm4_out_fmt,
            &c.sm4_charset,
        ) {
            Ok(out) => {
                self.crypto.sm4_output = out;
                self.toast_ok(format!(
                    "SM4 解密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_sm4_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let presets_snapshot = self.presets.clone();
        let (apply_preset, save_clicked) = preset_bar(
            ui,
            p,
            "SM4",
            &mut self.crypto.sm4_preset_id,
            &presets_snapshot,
            |_| {},
        );
        if let Some(preset) = apply_preset {
            self.apply_preset_to_panel(&preset);
        }
        if save_clicked {
            self.open_save_preset_modal_from_algo("SM4");
        }

        ui.add_space(8.0);
        render_sym_params(
            ui,
            p,
            "sm4",
            "16 字节密钥",
            &mut self.crypto.sm4_key,
            &mut self.crypto.sm4_iv,
            &mut self.crypto.sm4_mode,
            &mut self.crypto.sm4_padding,
            &mut self.crypto.sm4_out_fmt,
            &mut self.crypto.sm4_charset,
        );

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "sm4",
            "输入明文或密文",
            "处理结果",
            "加密",
            Some("解密"),
            |app| app.run_sm4_encrypt(),
            Some(|app: &mut CodeToolsApp| app.run_sm4_decrypt()),
            |app| &mut app.crypto.sm4_input,
            |app| &mut app.crypto.sm4_output,
        );
    }

    // ==================== AES ====================

    pub fn run_aes_encrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::symmetric_encrypt(
            "AES",
            &c.aes_input,
            &c.aes_key,
            &c.aes_iv,
            &c.aes_mode,
            &c.aes_padding,
            &c.aes_out_fmt,
            &c.aes_charset,
        ) {
            Ok(out) => {
                self.crypto.aes_output = out;
                self.toast_ok(format!(
                    "AES 加密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_aes_decrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::symmetric_decrypt(
            "AES",
            &c.aes_input,
            &c.aes_key,
            &c.aes_iv,
            &c.aes_mode,
            &c.aes_padding,
            &c.aes_out_fmt,
            &c.aes_charset,
        ) {
            Ok(out) => {
                self.crypto.aes_output = out;
                self.toast_ok(format!(
                    "AES 解密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_aes_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let presets_snapshot = self.presets.clone();
        let (apply_preset, save_clicked) = preset_bar(
            ui,
            p,
            "AES",
            &mut self.crypto.aes_preset_id,
            &presets_snapshot,
            |_| {},
        );
        if let Some(preset) = apply_preset {
            self.apply_preset_to_panel(&preset);
        }
        if save_clicked {
            self.open_save_preset_modal_from_algo("AES");
        }

        ui.add_space(8.0);
        render_sym_params(
            ui,
            p,
            "aes",
            "16 / 24 / 32 字节密钥",
            &mut self.crypto.aes_key,
            &mut self.crypto.aes_iv,
            &mut self.crypto.aes_mode,
            &mut self.crypto.aes_padding,
            &mut self.crypto.aes_out_fmt,
            &mut self.crypto.aes_charset,
        );

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "aes",
            "输入明文或密文",
            "处理结果",
            "加密",
            Some("解密"),
            |app| app.run_aes_encrypt(),
            Some(|app: &mut CodeToolsApp| app.run_aes_decrypt()),
            |app| &mut app.crypto.aes_input,
            |app| &mut app.crypto.aes_output,
        );
    }

    // ==================== RSA ====================

    pub fn run_rsa_encrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::rsa_encrypt(&c.rsa_pub, &c.rsa_input, &c.rsa_out_mode, &c.rsa_charset) {
            Ok(out) => {
                self.crypto.rsa_output = out;
                self.toast_ok(format!(
                    "RSA 加密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_rsa_decrypt(&mut self) {
        let t0 = Instant::now();
        let c = &self.crypto;
        match crypto::rsa_decrypt(&c.rsa_priv, &c.rsa_input, &c.rsa_out_mode, &c.rsa_charset) {
            Ok(out) => {
                self.crypto.rsa_output = out;
                self.toast_ok(format!(
                    "RSA 解密成功 ({:.1} ms)",
                    t0.elapsed().as_secs_f64() * 1000.0
                ));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_rsa_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let mut gen_clicked = false;
        let presets_snapshot = self.presets.clone();
        let mut bits = self.crypto.rsa_bits;
        let (apply_preset, save_clicked) = preset_bar(
            ui,
            p,
            "RSA",
            &mut self.crypto.rsa_preset_id,
            &presets_snapshot,
            |ui| {
                if ghost_btn(ui, p, "生成密钥对").clicked() {
                    gen_clicked = true;
                }
                ComboBox::from_id_salt("rsa_bits_combo")
                    .width(96.0)
                    .selected_text(format!("{bits} bit"))
                    .show_ui(ui, |ui| {
                        for b in [1024usize, 2048, 3072, 4096] {
                            ui.selectable_value(&mut bits, b, format!("{b} bit"));
                        }
                    });
            },
        );
        self.crypto.rsa_bits = bits;

        if let Some(preset) = apply_preset {
            self.apply_preset_to_panel(&preset);
        }
        if save_clicked {
            self.open_save_preset_modal_from_algo("RSA");
        }
        if gen_clicked {
            let t0 = Instant::now();
            match crypto::generate_rsa_key_pair(self.crypto.rsa_bits) {
                Ok(kp) => {
                    self.crypto.rsa_pub = kp.public_key;
                    self.crypto.rsa_priv = kp.private_key;
                    self.toast_ok(format!(
                        "已生成 {} 位 RSA 密钥对 ({:.1} ms)",
                        kp.bits,
                        t0.elapsed().as_secs_f64() * 1000.0
                    ));
                }
                Err(e) => self.toast_err(e),
            }
        }

        ui.add_space(8.0);
        let mut copy_req: Option<String> = None;

        card_frame(p).show(ui, |ui| {
            ui.columns(2, |cols| {
                cols[0].horizontal(|ui| {
                    ui.label(RichText::new("公钥").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "清空", false).clicked() {
                            self.crypto.rsa_pub.clear();
                        }
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some(self.crypto.rsa_pub.clone());
                        }
                    });
                });
                mono_multiline(
                    &mut cols[0],
                    "rsa_pub_box",
                    &mut self.crypto.rsa_pub,
                    3,
                    "Base64 或 PEM 公钥",
                    false,
                );

                cols[1].horizontal(|ui| {
                    ui.label(RichText::new("私钥").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_btn(ui, p, "清空", false).clicked() {
                            self.crypto.rsa_priv.clear();
                        }
                        if mini_btn(ui, p, "复制", false).clicked() {
                            copy_req = Some(self.crypto.rsa_priv.clone());
                        }
                    });
                });
                mono_multiline(
                    &mut cols[1],
                    "rsa_priv_box",
                    &mut self.crypto.rsa_priv,
                    3,
                    "Base64 或 PEM 私钥",
                    false,
                );
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("密文编码").color(p.text_muted));
                ComboBox::from_id_salt("rsa_out_mode")
                    .selected_text(match self.crypto.rsa_out_mode.as_str() {
                        "bcd" => "BCD (大写)",
                        "base64" => "Base64",
                        _ => "Hex (小写)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.crypto.rsa_out_mode, "hex".into(), "Hex (小写)");
                        ui.selectable_value(&mut self.crypto.rsa_out_mode, "bcd".into(), "BCD (大写)");
                        ui.selectable_value(&mut self.crypto.rsa_out_mode, "base64".into(), "Base64");
                    });

                ui.add_space(12.0);
                ui.label(RichText::new("字符编码").color(p.text_muted));
                charset_combo(ui, "rsa_charset", &mut self.crypto.rsa_charset);
            });
        });

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "rsa",
            "输入明文或密文（超长自动分段）",
            "处理结果",
            "公钥加密",
            Some("私钥解密"),
            |app| app.run_rsa_encrypt(),
            Some(|app: &mut CodeToolsApp| app.run_rsa_decrypt()),
            |app| &mut app.crypto.rsa_input,
            |app| &mut app.crypto.rsa_output,
        );

        if let Some(txt) = copy_req {
            self.copy_text(&ctx, &txt, "已复制到剪贴板");
        }
    }

    // ==================== Base64 ====================

    pub fn run_base64_encode(&mut self) {
        self.crypto.b64_output = crypto::base64_encode(&self.crypto.b64_input);
        self.toast_ok("Base64 编码完成");
    }

    pub fn run_base64_decode(&mut self) {
        match crypto::base64_decode(&self.crypto.b64_input) {
            Ok(out) => {
                self.crypto.b64_output = out;
                self.toast_ok("Base64 解码完成");
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_base64_panel(&mut self, ui: &mut Ui, p: &Palette) {
        self.render_crypto_io(
            ui,
            p,
            "b64",
            "输入待编解码内容",
            "处理结果",
            "编码",
            Some("解码"),
            |app| app.run_base64_encode(),
            Some(|app: &mut CodeToolsApp| app.run_base64_decode()),
            |app| &mut app.crypto.b64_input,
            |app| &mut app.crypto.b64_output,
        );
    }

    // ==================== MD5 ====================

    pub fn run_md5(&mut self) {
        self.crypto.md5_output = crypto::md5_hash(&self.crypto.md5_input);
        self.toast_ok("MD5 摘要计算完成");
    }

    pub fn render_md5_panel(&mut self, ui: &mut Ui, p: &Palette) {
        self.render_crypto_io(
            ui,
            p,
            "md5",
            "输入文本",
            "MD5 摘要结果（32 位小写 Hex）",
            "计算摘要",
            None,
            |app| app.run_md5(),
            None,
            |app| &mut app.crypto.md5_input,
            |app| &mut app.crypto.md5_output,
        );
    }

    // ==================== SHA ====================

    pub fn run_sha(&mut self) {
        match crypto::sha_hash(&self.crypto.sha_input, &self.crypto.sha_type) {
            Ok(out) => {
                self.crypto.sha_output = out;
                self.toast_ok(format!("{} 摘要计算完成", self.crypto.sha_type));
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_sha_panel(&mut self, ui: &mut Ui, p: &Palette) {
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("SHA 算法").color(p.text_muted).strong());
                ComboBox::from_id_salt("sha_type_combo")
                    .selected_text(match self.crypto.sha_type.as_str() {
                        "SHA1" => "SHA-1",
                        "SHA512" => "SHA-512",
                        _ => "SHA-256",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.crypto.sha_type, "SHA1".into(), "SHA-1");
                        ui.selectable_value(&mut self.crypto.sha_type, "SHA256".into(), "SHA-256");
                        ui.selectable_value(&mut self.crypto.sha_type, "SHA512".into(), "SHA-512");
                    });
            });
        });

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "sha",
            "输入文本",
            "SHA 摘要结果",
            "计算摘要",
            None,
            |app| app.run_sha(),
            None,
            |app| &mut app.crypto.sha_input,
            |app| &mut app.crypto.sha_output,
        );
    }

    // ==================== Hex ====================

    pub fn run_to_hex(&mut self) {
        match crypto::to_hex(&self.crypto.hex_input, &self.crypto.hex_charset) {
            Ok(out) => {
                self.crypto.hex_output = out;
                self.toast_ok("文本转 Hex 完成");
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn run_hex_to_str(&mut self) {
        match crypto::hex_to_string(&self.crypto.hex_input, &self.crypto.hex_charset) {
            Ok(out) => {
                self.crypto.hex_output = out;
                self.toast_ok("Hex 转文本完成");
            }
            Err(e) => self.toast_err(e),
        }
    }

    pub fn render_hex_panel(&mut self, ui: &mut Ui, p: &Palette) {
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("字符编码").color(p.text_muted).strong());
                charset_combo(ui, "hex_charset_combo", &mut self.crypto.hex_charset);
            });
        });

        ui.add_space(8.0);
        self.render_crypto_io(
            ui,
            p,
            "hex",
            "输入文本或 16 进制字符串",
            "转换结果",
            "文本 → Hex",
            Some("Hex → 文本"),
            |app| app.run_to_hex(),
            Some(|app: &mut CodeToolsApp| app.run_hex_to_str()),
            |app| &mut app.crypto.hex_input,
            |app| &mut app.crypto.hex_output,
        );
    }

    // ==================== 通用加解密 I/O 栈 ====================

    #[allow(clippy::too_many_arguments)]
    fn render_crypto_io(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        id_prefix: &str,
        in_hint: &str,
        out_hint: &str,
        primary_label: &str,
        secondary_label: Option<&str>,
        on_primary: fn(&mut CodeToolsApp),
        on_secondary: Option<fn(&mut CodeToolsApp)>,
        get_in: fn(&mut CodeToolsApp) -> &mut String,
        get_out: fn(&mut CodeToolsApp) -> &mut String,
    ) {
        let ctx = ui.ctx().clone();
        let mut copy_req: Option<String> = None;
        let mut do_primary = false;
        let mut do_secondary = false;
        let mut do_swap = false;
        let mut do_clear_all = false;

        card_frame(p).show(ui, |ui| {
            // 输入框
            let in_str = get_in(self);
            ui.horizontal(|ui| {
                ui.label(RichText::new("输入").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "清空", false).clicked() {
                        in_str.clear();
                    }
                    if mini_btn(ui, p, "复制", false).clicked() {
                        copy_req = Some(in_str.clone());
                    }
                    ui.label(
                        RichText::new(counter_text(in_str, false))
                            .size(12.0)
                            .color(p.text_dim),
                    );
                });
            });
            mono_multiline(
                ui,
                &format!("{id_prefix}_in"),
                in_str,
                5,
                in_hint,
                false,
            );

            ui.add_space(8.0);

            // 操作按钮栏
            ui.horizontal_wrapped(|ui| {
                if primary_btn(ui, p, primary_label).clicked() {
                    do_primary = true;
                }
                if let Some(sec_label) = secondary_label
                    && secondary_btn(ui, p, sec_label).clicked()
                {
                    do_secondary = true;
                }
                if secondary_label.is_some() && ghost_btn(ui, p, "⇄ 互换").clicked() {
                    do_swap = true;
                }
                if ghost_btn(ui, p, "清空").clicked() {
                    do_clear_all = true;
                }
            });

            ui.add_space(8.0);

            // 输出框
            let out_str = get_out(self);
            ui.horizontal(|ui| {
                ui.label(RichText::new("输出").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mini_btn(ui, p, "清空", false).clicked() {
                        out_str.clear();
                    }
                    if mini_btn(ui, p, "复制", true).clicked() {
                        copy_req = Some(out_str.clone());
                    }
                    ui.label(
                        RichText::new(counter_text(out_str, false))
                            .size(12.0)
                            .color(p.text_dim),
                    );
                });
            });
            mono_multiline(
                ui,
                &format!("{id_prefix}_out"),
                out_str,
                5,
                out_hint,
                true,
            );
        });

        if do_primary {
            on_primary(self);
        }
        if do_secondary && let Some(sec) = on_secondary {
            sec(self);
        }
        if do_swap {
            let a = get_in(self).clone();
            let b = get_out(self).clone();
            *get_in(self) = b;
            *get_out(self) = a;
            self.toast_info("已互换输入与输出内容");
        }
        if do_clear_all {
            get_in(self).clear();
            get_out(self).clear();
        }
        if let Some(txt) = copy_req {
            self.copy_text(&ctx, &txt, "已复制到剪贴板");
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_sym_params(
    ui: &mut Ui,
    p: &Palette,
    id_prefix: &str,
    key_hint: &str,
    key: &mut String,
    iv: &mut String,
    mode: &mut String,
    padding: &mut String,
    out_fmt: &mut String,
    charset: &mut String,
) {
    card_frame(p).show(ui, |ui| {
        ui.columns(2, |cols| {
            cols[0].horizontal(|ui| {
                ui.label(RichText::new("密钥 Key").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(counter_text(key, true))
                            .size(12.0)
                            .color(p.text_dim),
                    );
                });
            });
            cols[0].add(
                TextEdit::singleline(key)
                    .font(TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .hint_text(key_hint),
            );

            cols[1].horizontal(|ui| {
                ui.label(RichText::new("偏移量 IV").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(counter_text(iv, true))
                            .size(12.0)
                            .color(p.text_dim),
                    );
                });
            });
            cols[1].add(
                TextEdit::singleline(iv)
                    .font(TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .hint_text("16 字节 IV（ECB 模式可留空）"),
            );
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("加密模式").color(p.text_muted));
            ComboBox::from_id_salt(format!("{id_prefix}_mode"))
                .width(90.0)
                .selected_text(mode.as_str())
                .show_ui(ui, |ui| {
                    for m in ["CBC", "ECB", "CFB", "OFB", "CTR"] {
                        ui.selectable_value(mode, m.to_string(), m);
                    }
                });

            ui.add_space(10.0);
            ui.label(RichText::new("填充模式").color(p.text_muted));
            ComboBox::from_id_salt(format!("{id_prefix}_pad"))
                .width(140.0)
                .selected_text(match padding.as_str() {
                    "PKCS5Padding" | "PKCS7Padding" => "PKCS5 / PKCS7",
                    other => other,
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(padding, "ZeroPadding".into(), "ZeroPadding");
                    ui.selectable_value(padding, "PKCS5Padding".into(), "PKCS5 / PKCS7");
                    ui.selectable_value(padding, "NoPadding".into(), "NoPadding");
                    ui.selectable_value(padding, "ISO10126Padding".into(), "ISO10126Padding");
                });

            ui.add_space(10.0);
            ui.label(RichText::new("密文格式").color(p.text_muted));
            ComboBox::from_id_salt(format!("{id_prefix}_out"))
                .width(90.0)
                .selected_text(if out_fmt == "base64" { "Base64" } else { "Hex" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(out_fmt, "hex".into(), "Hex");
                    ui.selectable_value(out_fmt, "base64".into(), "Base64");
                });

            ui.add_space(10.0);
            ui.label(RichText::new("字符编码").color(p.text_muted));
            charset_combo(ui, &format!("{id_prefix}_charset"), charset);
        });
    });
}

fn charset_combo(ui: &mut Ui, id: &str, charset: &mut String) {
    ComboBox::from_id_salt(id)
        .width(125.0)
        .selected_text(if charset == "UTF-16" {
            "UTF-16 (带 BOM)"
        } else {
            charset.as_str()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(charset, "UTF-8".into(), "UTF-8");
            ui.selectable_value(charset, "ISO-8859-1".into(), "ISO-8859-1");
            ui.selectable_value(charset, "US-ASCII".into(), "US-ASCII");
            ui.selectable_value(charset, "UTF-16BE".into(), "UTF-16BE");
            ui.selectable_value(charset, "UTF-16LE".into(), "UTF-16LE");
            ui.selectable_value(charset, "UTF-16".into(), "UTF-16 (带 BOM)");
        });
}
