// ==================== 全局元数据与状态 ====================

const TAB_META = {
  sm2: {
    title: "SM2 加解密",
    desc: "国密非对称公私钥加解密",
    keywords: "c1c3c2 c1c2c3 hex bcd base64 pem"
  },
  sm3: {
    title: "SM3 摘要",
    desc: "国密 SM3 哈希摘要计算",
    keywords: "hash digest 256 hex"
  },
  sm4: {
    title: "SM4 加解密",
    desc: "国密 SM4 对称加解密",
    keywords: "cbc ecb cfb ofb ctr padding"
  },
  aes: {
    title: "AES 加解密",
    desc: "AES 对称加解密",
    keywords: "aes-128 aes-192 aes-256 cbc ecb cfb ofb ctr"
  },
  rsa: {
    title: "RSA 加解密",
    desc: "RSA 非对称加解密（支持分段）",
    keywords: "x509 pkcs8 pkcs1 base64 pem"
  },
  base64: {
    title: "Base64 编解码",
    desc: "Base64 编码与解码",
    keywords: "utf-8 encode decode"
  },
  md5: {
    title: "MD5 摘要",
    desc: "计算文本 MD5 摘要",
    keywords: "hash digest 32 hex"
  },
  sha: {
    title: "SHA 摘要",
    desc: "计算 SHA 系列哈希摘要",
    keywords: "sha1 sha256 sha512 hash"
  },
  hex: {
    title: "Hex 编解码",
    desc: "文本与 16 进制互转",
    keywords: "utf-8 utf-16 ascii iso-8859-1"
  },
  timestamp: {
    title: "时间戳转换",
    desc: "Unix 时间戳与日期时间互转",
    keywords: "unix ms us ns utc local"
  },
  cron: {
    title: "Cron 表达式",
    desc: "Cron 表达式解析与生成",
    keywords: "quartz spring linux schedule"
  },
  json: {
    title: "JSON 格式化",
    desc: "JSON 格式化、压缩与树形查看",
    keywords: "format compress sort escape unescape tree bigint"
  },
  jsondiff: {
    title: "JSON 对比",
    desc: "JSON 并排与语义路径对比",
    keywords: "diff compare key array"
  },
  configconv: {
    title: "配置转换",
    desc: "JSON / YAML / Properties 互转",
    keywords: "yml spring boot application.properties"
  },
  regex: {
    title: "正则测试",
    desc: "正则实时匹配、捕获组与替换",
    keywords: "regexp js go re2 replace"
  },
  caseconv: {
    title: "命名转换",
    desc: "多行批量转换编程命名风格",
    keywords: "camel pascal snake kebab constant"
  },
  mybatis: {
    title: "MyBatis SQL 还原",
    desc: "MyBatis 参数日志还原为 SQL",
    keywords: "preparing parameters log"
  },
  sqlfmt: {
    title: "SQL 格式化",
    desc: "SQL 美化、压缩与高亮",
    keywords: "format compress minify highlight"
  },
  unitconv: {
    title: "进制与字节换算",
    desc: "多进制与存储单位换算",
    keywords: "binary octal decimal hex radix bit byte iec si kib mib gib"
  },
  presets: {
    title: "密钥预设",
    desc: "本地密钥与算法参数预设管理",
    keywords: "sm2 sm4 aes rsa json"
  }
};

let currentTab = "sm2";
let allPresets = [];
const textEncoder = new TextEncoder();

// ==================== Wails RPC 封装 ====================

function backend() {
  if (window.go && window.go.main && window.go.main.App) {
    return window.go.main.App;
  }
  throw new Error("未检测到桌面运行时环境");
}

async function callGo(method, ...args) {
  const start = performance.now();
  try {
    const res = await backend()[method](...args);
    const ms = (performance.now() - start).toFixed(1);
    return { res, ms };
  } catch (err) {
    return { res: { ok: false, message: String(err) }, ms: "0" };
  }
}

// ==================== UI 工具函数 ====================

function $(id) {
  return document.getElementById(id);
}

function showToast(msg, type = "info") {
  const container = $("toastContainer");
  const el = document.createElement("div");
  el.className = `toast ${type}`;
  el.textContent = msg;
  container.appendChild(el);
  setTimeout(() => {
    el.style.opacity = "0";
    el.style.transition = "opacity 0.2s";
    setTimeout(() => el.remove(), 220);
  }, 2600);
}

function updateCounter(fieldId) {
  const el = $(fieldId);
  const badge = document.querySelector(`[data-counter="${fieldId}"]`);
  if (!el || !badge) return;
  const val = el.value || "";
  const bytes = textEncoder.encode(val).length;
  if (el.tagName === "INPUT") {
    badge.textContent = `${bytes} 字节`;
  } else {
    badge.textContent = `${val.length} 字符 / ${bytes} 字节`;
  }
}

function setFieldValue(fieldId, val) {
  const el = $(fieldId);
  if (!el) return;
  el.value = val ?? "";
  updateCounter(fieldId);
}

async function copyText(text, successMsg = "已复制到剪贴板") {
  if (!text) {
    showToast("没有可复制的内容", "info");
    return;
  }
  try {
    if (window.go?.main?.App?.CopyToClipboard) {
      const r = await window.go.main.App.CopyToClipboard(text);
      if (r && r.ok) {
        showToast(successMsg, "success");
        return;
      }
    }
    await navigator.clipboard.writeText(text);
    showToast(successMsg, "success");
  } catch {
    showToast("复制失败，请手动 Ctrl+C", "error");
  }
}

function copyField(fieldId) {
  copyText($(fieldId)?.value || "");
}

function clearField(fieldId) {
  setFieldValue(fieldId, "");
}

function clearFields(...ids) {
  ids.forEach((id) => setFieldValue(id, ""));
}

function swapFields(inId, outId) {
  const a = $(inId).value;
  const b = $(outId).value;
  setFieldValue(inId, b);
  setFieldValue(outId, a);
  showToast("已互换输入与输出内容", "info");
}

function switchTab(tab) {
  currentTab = tab;
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.tab === tab);
  });
  document.querySelectorAll(".panel").forEach((p) => {
    p.classList.toggle("active", p.id === `panel-${tab}`);
  });
  const meta = TAB_META[tab] || { title: tab.toUpperCase(), desc: "" };
  $("pageTitle").textContent = meta.title;
  $("pageDesc").textContent = meta.desc;
  if (tab === "timestamp") {
    loadCommonTimestamps();
  } else if (tab === "cron") {
    runCronParse(true);
  }
}

// ==================== 主题切换 ====================

function applyTheme(theme) {
  document.documentElement.setAttribute("data-theme", theme);
  localStorage.setItem("decode-tool-theme", theme);
  $("themeIcon").textContent = theme === "dark" ? "☀️" : "🌙";
  $("themeLabel").textContent = theme === "dark" ? "浅色模式" : "深色模式";
}

// ==================== 各算法操作 ====================

async function runSM2Encrypt() {
  const { res, ms } = await callGo(
    "SM2Encrypt",
    $("sm2-pub").value,
    $("sm2-in").value,
    $("sm2-out").value,
    $("sm2-order").value,
    $("sm2-charset").value
  );
  if (res.ok) {
    setFieldValue("sm2-res", res.data);
    showToast(`SM2 加密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runSM2Decrypt() {
  const { res, ms } = await callGo(
    "SM2Decrypt",
    $("sm2-priv").value,
    $("sm2-in").value,
    $("sm2-out").value,
    $("sm2-order").value,
    $("sm2-charset").value
  );
  if (res.ok) {
    setFieldValue("sm2-res", res.data);
    showToast(`SM2 解密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function genSM2Keys() {
  const { res, ms } = await callGo("GenerateSM2KeyPair");
  if (res.ok && res.data) {
    setFieldValue("sm2-pub", res.data.publicKey);
    setFieldValue("sm2-priv", res.data.privateKey);
    showToast(`已生成新的 SM2 密钥对 (${ms} ms)`, "success");
  } else {
    showToast(res.message || "生成失败", "error");
  }
}

async function runSM3() {
  const { res, ms } = await callGo("SM3Hash", $("sm3-in").value);
  if (res.ok) {
    setFieldValue("sm3-res", res.data);
    showToast(`SM3 摘要计算完成 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runSM4Encrypt() {
  const { res, ms } = await callGo(
    "SM4Encrypt",
    $("sm4-in").value,
    $("sm4-key").value,
    $("sm4-iv").value,
    $("sm4-mode").value,
    $("sm4-pad").value,
    $("sm4-out").value,
    $("sm4-charset").value
  );
  if (res.ok) {
    setFieldValue("sm4-res", res.data);
    showToast(`SM4 加密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runSM4Decrypt() {
  const { res, ms } = await callGo(
    "SM4Decrypt",
    $("sm4-in").value,
    $("sm4-key").value,
    $("sm4-iv").value,
    $("sm4-mode").value,
    $("sm4-pad").value,
    $("sm4-out").value,
    $("sm4-charset").value
  );
  if (res.ok) {
    setFieldValue("sm4-res", res.data);
    showToast(`SM4 解密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runAESEncrypt() {
  const { res, ms } = await callGo(
    "AESEncrypt",
    $("aes-in").value,
    $("aes-key").value,
    $("aes-iv").value,
    $("aes-mode").value,
    $("aes-pad").value,
    $("aes-out").value,
    $("aes-charset").value
  );
  if (res.ok) {
    setFieldValue("aes-res", res.data);
    showToast(`AES 加密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runAESDecrypt() {
  const { res, ms } = await callGo(
    "AESDecrypt",
    $("aes-in").value,
    $("aes-key").value,
    $("aes-iv").value,
    $("aes-mode").value,
    $("aes-pad").value,
    $("aes-out").value,
    $("aes-charset").value
  );
  if (res.ok) {
    setFieldValue("aes-res", res.data);
    showToast(`AES 解密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runRSAEncrypt() {
  const { res, ms } = await callGo(
    "RSAEncrypt",
    $("rsa-pub").value,
    $("rsa-in").value,
    $("rsa-out").value,
    $("rsa-charset").value
  );
  if (res.ok) {
    setFieldValue("rsa-res", res.data);
    showToast(`RSA 加密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runRSADecrypt() {
  const { res, ms } = await callGo(
    "RSADecrypt",
    $("rsa-priv").value,
    $("rsa-in").value,
    $("rsa-out").value,
    $("rsa-charset").value
  );
  if (res.ok) {
    setFieldValue("rsa-res", res.data);
    showToast(`RSA 解密成功 (${ms} ms)`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function genRSAKeys() {
  const bits = parseInt($("rsa-bits").value, 10) || 2048;
  showToast(`正在生成 ${bits} 位 RSA 密钥对...`, "info");
  const { res, ms } = await callGo("GenerateRSAKeyPair", bits);
  if (res.ok && res.data) {
    setFieldValue("rsa-pub", res.data.publicKey);
    setFieldValue("rsa-priv", res.data.privateKey);
    showToast(`已生成 ${bits} 位 RSA 密钥对 (${ms} ms)`, "success");
  } else {
    showToast(res.message || "生成失败", "error");
  }
}

async function runBase64Encode() {
  const { res } = await callGo("Base64Encode", $("b64-in").value);
  if (res.ok) {
    setFieldValue("b64-res", res.data);
    showToast("Base64 编码完成", "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runBase64Decode() {
  const { res } = await callGo("Base64Decode", $("b64-in").value);
  if (res.ok) {
    setFieldValue("b64-res", res.data);
    showToast("Base64 解码完成", "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runMD5() {
  const { res } = await callGo("MD5Hash", $("md5-in").value);
  if (res.ok) {
    setFieldValue("md5-res", res.data);
    showToast("MD5 摘要计算完成", "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runSHA() {
  const { res } = await callGo("SHAHash", $("sha-in").value, $("sha-type").value);
  if (res.ok) {
    setFieldValue("sha-res", res.data);
    showToast(`${$("sha-type").value} 摘要计算完成`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runToHex() {
  const { res } = await callGo("ToHex", $("hex-in").value, $("hex-charset").value);
  if (res.ok) {
    setFieldValue("hex-res", res.data);
    showToast("已转换为 16 进制", "success");
  } else {
    showToast(res.message, "error");
  }
}

async function runHexToStr() {
  const { res } = await callGo("HexToString", $("hex-in").value, $("hex-charset").value);
  if (res.ok) {
    setFieldValue("hex-res", res.data);
    showToast("已解码为文本", "success");
  } else {
    showToast(res.message, "error");
  }
}

// ==================== 本地密钥预设管理 ====================

function maskSecret(str) {
  if (!str) return "-";
  if (str.length <= 10) return str.slice(0, 2) + "****" + str.slice(-2);
  return str.slice(0, 6) + "••••" + str.slice(-4) + ` (${str.length})`;
}

async function loadPresets() {
  try {
    const path = await backend().GetPresetFilePath();
    if (path) $("presetFilePath").textContent = path;
  } catch {}

  const { res } = await callGo("ListPresets");
  if (res.ok && Array.isArray(res.data)) {
    allPresets = res.data;
    renderPresetPickers();
    renderPresetList();
  }
}

function renderPresetPickers() {
  document.querySelectorAll(".preset-picker").forEach((sel) => {
    const algo = sel.dataset.for;
    const prev = sel.value;
    const list = allPresets.filter((p) => p.algo === algo);
    sel.innerHTML = "";
    const placeholder = document.createElement("option");
    placeholder.value = "";
    placeholder.textContent = list.length ? `-- 选择 ${algo} 预设 (${list.length}) --` : `暂无本地 ${algo} 预设`;
    sel.appendChild(placeholder);
    list.forEach((p) => {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.textContent = p.name;
      sel.appendChild(opt);
    });
    if (list.some((p) => p.id === prev)) {
      sel.value = prev;
    }
  });
}

function renderPresetList() {
  const container = $("presetList");
  container.innerHTML = "";
  if (!allPresets.length) {
    container.innerHTML = `
      <div class="empty-state">
        <p style="font-size:15px;font-weight:600;margin-bottom:6px;">暂无本地密钥预设</p>
        <p style="font-size:12.5px;">可点击「+ 新增预设」，或在算法页点击「存为预设」。</p>
      </div>`;
    return;
  }

  allPresets.forEach((p) => {
    const card = document.createElement("div");
    card.className = "preset-card";
    const isSym = p.algo === "SM4" || p.algo === "AES";
    const details = isSym
      ? `<div>Key: <span class="mono">${escapeHTML(maskSecret(p.key))}</span></div>
         <div>IV: <span class="mono">${escapeHTML(maskSecret(p.iv))}</span></div>
         <div>参数: ${escapeHTML(p.mode || "CBC")} / ${escapeHTML(p.padding || "ZeroPadding")} / ${escapeHTML((p.outputType || "hex").toUpperCase())}</div>`
      : `<div>公钥: <span class="mono">${escapeHTML(maskSecret(p.publicKey))}</span></div>
         <div>私钥: <span class="mono">${escapeHTML(maskSecret(p.privateKey))}</span></div>
         <div>参数: ${p.algo === "SM2" ? escapeHTML(p.cipherMode || "C1C3C2") + " / " : ""}${escapeHTML((p.outputType || "hex").toUpperCase())}</div>`;

    card.innerHTML = `
      <div class="preset-card-top">
        <span class="preset-card-title"></span>
        <span class="algo-pill">${escapeHTML(p.algo || "")}</span>
      </div>
      <div class="preset-meta">
        ${details}
        ${p.remark ? `<div>备注: <span class="remark-text"></span></div>` : ""}
      </div>
      <div class="preset-card-actions">
        <button type="button" class="btn btn-primary btn-sm" data-act="use">应用并跳转</button>
        <button type="button" class="btn btn-ghost btn-sm" data-act="edit">编辑</button>
        <button type="button" class="btn btn-danger btn-sm" data-act="del">删除</button>
      </div>
    `;
    card.querySelector(".preset-card-title").textContent = p.name;
    const remarkEl = card.querySelector(".remark-text");
    if (remarkEl) remarkEl.textContent = p.remark;

    card.querySelector('[data-act="use"]').onclick = () => {
      applyPresetObj(p, true);
    };
    card.querySelector('[data-act="edit"]').onclick = () => {
      openEditPresetModal(p);
    };
    const delBtn = card.querySelector('[data-act="del"]');
    let delConfirmTimer = null;
    delBtn.onclick = async () => {
      if (delBtn.dataset.armed !== "1") {
        delBtn.dataset.armed = "1";
        delBtn.textContent = "确认删除?";
        clearTimeout(delConfirmTimer);
        delConfirmTimer = setTimeout(() => {
          delBtn.dataset.armed = "0";
          delBtn.textContent = "删除";
        }, 3000);
        return;
      }
      clearTimeout(delConfirmTimer);
      const { res } = await callGo("DeletePreset", p.id);
      if (res.ok) {
        allPresets = res.data || [];
        renderPresetPickers();
        renderPresetList();
        showToast(`已删除预设「${p.name}」`, "success");
      } else {
        showToast(res.message, "error");
      }
    };
    container.appendChild(card);
  });
}

function applyPresetObj(p, shouldSwitch = false) {
  if (!p) return;
  if (p.algo === "SM2") {
    setFieldValue("sm2-pub", p.publicKey || "");
    setFieldValue("sm2-priv", p.privateKey || "");
    if (p.cipherMode) $("sm2-order").value = p.cipherMode;
    if (p.outputType) $("sm2-out").value = p.outputType;
    if (shouldSwitch) switchTab("sm2");
  } else if (p.algo === "SM4") {
    setFieldValue("sm4-key", p.key || "");
    setFieldValue("sm4-iv", p.iv || "");
    if (p.mode) {
      $("sm4-mode").value = p.mode;
      $("sm4-mode").dispatchEvent(new Event("change"));
    }
    if (p.padding) $("sm4-pad").value = p.padding;
    if (p.outputType) $("sm4-out").value = p.outputType;
    if (shouldSwitch) switchTab("sm4");
  } else if (p.algo === "AES") {
    setFieldValue("aes-key", p.key || "");
    setFieldValue("aes-iv", p.iv || "");
    if (p.mode) {
      $("aes-mode").value = p.mode;
      $("aes-mode").dispatchEvent(new Event("change"));
    }
    if (p.padding) $("aes-pad").value = p.padding;
    if (p.outputType) $("aes-out").value = p.outputType;
    if (shouldSwitch) switchTab("aes");
  } else if (p.algo === "RSA") {
    setFieldValue("rsa-pub", p.publicKey || "");
    setFieldValue("rsa-priv", p.privateKey || "");
    if (p.outputType) $("rsa-out").value = p.outputType;
    if (shouldSwitch) switchTab("rsa");
  }
  showToast(`已填入预设「${p.name}」`, "success");
}

function applySelectedPreset(algo) {
  const sel = document.querySelector(`.preset-picker[data-for="${algo}"]`);
  const id = sel?.value;
  if (!id) {
    showToast(`请先选择一个 ${algo} 预设`, "info");
    return;
  }
  const p = allPresets.find((x) => x.id === id);
  applyPresetObj(p, false);
}

function togglePresetModalFields() {
  const algo = $("pm-algo").value;
  const isSym = algo === "SM4" || algo === "AES";
  $("pm-sym-fields").classList.toggle("hidden", !isSym);
  $("pm-asym-fields").classList.toggle("hidden", isSym);
  $("pm-ciphermode").closest(".field").classList.toggle("hidden", algo !== "SM2");
}

function openNewPresetModal() {
  $("presetModalTitle").textContent = "新增本地密钥预设";
  $("pm-id").value = "";
  $("pm-name").value = "";
  $("pm-algo").value = "SM4";
  $("pm-pub").value = "";
  $("pm-priv").value = "";
  $("pm-key").value = "";
  $("pm-iv").value = "";
  $("pm-mode").value = "CBC";
  $("pm-padding").value = "ZeroPadding";
  $("pm-ciphermode").value = "C1C3C2";
  $("pm-outtype-asym").value = "hex";
  $("pm-outtype-sym").value = "hex";
  $("pm-remark").value = "";
  togglePresetModalFields();
  $("presetModal").classList.remove("hidden");
  $("pm-name").focus();
}

function openSavePresetModal(algo) {
  openNewPresetModal();
  $("presetModalTitle").textContent = `将当前 ${algo} 配置存为预设`;
  $("pm-algo").value = algo;
  if (algo === "SM2") {
    $("pm-pub").value = $("sm2-pub").value;
    $("pm-priv").value = $("sm2-priv").value;
    $("pm-ciphermode").value = $("sm2-order").value;
    $("pm-outtype-asym").value = $("sm2-out").value;
  } else if (algo === "SM4") {
    $("pm-key").value = $("sm4-key").value;
    $("pm-iv").value = $("sm4-iv").value;
    $("pm-mode").value = $("sm4-mode").value;
    $("pm-padding").value = $("sm4-pad").value;
    $("pm-outtype-sym").value = $("sm4-out").value;
  } else if (algo === "AES") {
    $("pm-key").value = $("aes-key").value;
    $("pm-iv").value = $("aes-iv").value;
    $("pm-mode").value = $("aes-mode").value;
    $("pm-padding").value = $("aes-pad").value;
    $("pm-outtype-sym").value = $("aes-out").value;
  } else if (algo === "RSA") {
    $("pm-pub").value = $("rsa-pub").value;
    $("pm-priv").value = $("rsa-priv").value;
    $("pm-outtype-asym").value = $("rsa-out").value;
  }
  togglePresetModalFields();
}

function openEditPresetModal(p) {
  openNewPresetModal();
  $("presetModalTitle").textContent = "编辑本地密钥预设";
  $("pm-id").value = p.id || "";
  $("pm-name").value = p.name || "";
  $("pm-algo").value = p.algo || "SM4";
  $("pm-pub").value = p.publicKey || "";
  $("pm-priv").value = p.privateKey || "";
  $("pm-key").value = p.key || "";
  $("pm-iv").value = p.iv || "";
  $("pm-mode").value = p.mode || "CBC";
  $("pm-padding").value = p.padding || "ZeroPadding";
  $("pm-ciphermode").value = p.cipherMode || "C1C3C2";
  $("pm-outtype-asym").value = p.outputType || "hex";
  $("pm-outtype-sym").value = p.outputType || "hex";
  $("pm-remark").value = p.remark || "";
  togglePresetModalFields();
}

function closePresetModal() {
  $("presetModal").classList.add("hidden");
}

async function submitPresetModal() {
  const algo = $("pm-algo").value;
  const isSym = algo === "SM4" || algo === "AES";
  const payload = {
    id: $("pm-id").value,
    name: $("pm-name").value.trim(),
    algo,
    remark: $("pm-remark").value.trim(),
    outputType: isSym ? $("pm-outtype-sym").value : $("pm-outtype-asym").value
  };
  if (isSym) {
    payload.key = $("pm-key").value;
    payload.iv = $("pm-iv").value;
    payload.mode = $("pm-mode").value;
    payload.padding = $("pm-padding").value;
  } else {
    payload.publicKey = $("pm-pub").value.trim();
    payload.privateKey = $("pm-priv").value.trim();
    if (algo === "SM2") payload.cipherMode = $("pm-ciphermode").value;
  }

  const { res } = await callGo("SavePreset", payload);
  if (res.ok) {
    allPresets = res.data || [];
    renderPresetPickers();
    renderPresetList();
    closePresetModal();
    showToast(`已保存预设「${payload.name}」`, "success");
  } else {
    showToast(res.message, "error");
  }
}

function openImportModal() {
  $("import-json").value = "";
  $("importModal").classList.remove("hidden");
  $("import-json").focus();
}

function closeImportModal() {
  $("importModal").classList.add("hidden");
}

async function submitImportJSON() {
  const raw = $("import-json").value.trim();
  if (!raw) {
    showToast("请先粘贴预设 JSON 内容", "info");
    return;
  }
  const { res } = await callGo("ImportPresetsJSON", raw);
  if (res.ok) {
    allPresets = res.data || [];
    renderPresetPickers();
    renderPresetList();
    closeImportModal();
    showToast(`导入成功，当前共 ${allPresets.length} 条预设`, "success");
  } else {
    showToast(res.message, "error");
  }
}

async function exportPresets() {
  const { res } = await callGo("ExportPresetsJSON");
  if (res.ok) {
    await copyText(res.data);
  } else {
    showToast(res.message, "error");
  }
}

function copyPresetPath() {
  copyText($("presetFilePath").textContent);
}

// ==================== 时间戳转换工具 ====================

let liveTsPaused = false;
let liveTsTimer = null;

function formatLocalDateTime(date) {
  const pad = (n) => String(n).padStart(2, "0");
  return (
    `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ` +
    `${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`
  );
}

function getCurrentTimestampByUnit(unit) {
  const nowMs = Date.now();
  switch (unit) {
    case "ms":
      return String(nowMs);
    case "us":
      return String(nowMs * 1000);
    case "ns":
      return String(BigInt(nowMs) * 1000000n);
    default:
      return String(Math.floor(nowMs / 1000));
  }
}

function updateLiveTimestamp() {
  if (liveTsPaused) return;
  const el = $("tsLiveValue");
  if (!el) return;
  const unit = $("ts-unit")?.value || "s";
  el.textContent = getCurrentTimestampByUnit(unit);
}

function toggleLiveTimestamp() {
  liveTsPaused = !liveTsPaused;
  const btn = $("tsPauseBtn");
  if (btn) btn.textContent = liveTsPaused ? "继续" : "暂停";
  if (!liveTsPaused) updateLiveTimestamp();
}

function copyLiveTimestamp() {
  const val = $("tsLiveValue")?.textContent;
  if (val && val !== "--") {
    copyText(val);
  }
}

function fillCurrentTimestamp() {
  const unit = $("ts-unit").value || "s";
  $("ts-in").value = getCurrentTimestampByUnit(unit);
  runTimestampToTime();
}

function fillCurrentTimeStr() {
  const tz = $("time-to-ts-tz").value;
  const now = new Date();
  if (tz === "UTC") {
    const pad = (n) => String(n).padStart(2, "0");
    $("time-in").value =
      `${now.getUTCFullYear()}-${pad(now.getUTCMonth() + 1)}-${pad(now.getUTCDate())} ` +
      `${pad(now.getUTCHours())}:${pad(now.getUTCMinutes())}:${pad(now.getUTCSeconds())}`;
  } else {
    $("time-in").value = formatLocalDateTime(now);
  }
  runTimeToTimestamp();
}

function copyTextValue(elId) {
  const el = $(elId);
  const val = el?.dataset?.copyValue || "";
  if (!val) {
    showToast("暂无可复制的转换结果", "info");
    return;
  }
  copyText(val);
}

async function runTimestampToTime() {
  const tsVal = $("ts-in").value.trim();
  const unit = $("ts-unit").value;
  const tz = $("ts-to-time-tz").value;
  const { res } = await callGo("TimestampToTime", tsVal, unit, tz);
  if (res.ok && res.data) {
    const d = res.data;
    const display = unit === "s" ? d.formatted : d.formattedMs;
    const resEl = $("ts-to-time-res");
    resEl.textContent = display;
    resEl.dataset.copyValue = display;
    $("ts-to-time-meta").textContent = `${d.weekday} · ${d.iso8601} (${d.timezone})`;
    showToast("时间戳转换成功", "success");
  } else {
    showToast(res.message || "转换失败", "error");
  }
}

async function runTimeToTimestamp() {
  const timeVal = $("time-in").value.trim();
  const unit = $("time-unit").value;
  const tz = $("time-to-ts-tz").value;
  const { res } = await callGo("TimeToTimestamp", timeVal, unit, tz);
  if (res.ok && res.data) {
    const d = res.data;
    const resEl = $("time-to-ts-res");
    resEl.textContent = d.value;
    resEl.dataset.copyValue = d.value;
    $("time-to-ts-meta").textContent = `秒(s): ${d.seconds}  |  毫秒(ms): ${d.millis}  (${d.timezone})`;
    showToast("时间转换成功", "success");
  } else {
    showToast(res.message || "转换失败", "error");
  }
}

async function loadCommonTimestamps() {
  const tz = $("ts-to-time-tz")?.value || "Local";
  const { res } = await callGo("GetCommonTimestamps", tz);
  const tbody = $("commonTsBody");
  if (!tbody) return;
  if (!res.ok || !Array.isArray(res.data)) return;

  tbody.innerHTML = "";
  res.data.forEach((item) => {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>${escapeHTML(item.name)}</td>
      <td class="mono ts-copy-cell" title="点击复制">${escapeHTML(item.formatted)}</td>
      <td class="mono ts-copy-cell" title="点击复制">${escapeHTML(item.seconds)}</td>
      <td class="mono ts-copy-cell" title="点击复制">${escapeHTML(item.millis)}</td>
    `;
    const cells = tr.querySelectorAll(".ts-copy-cell");
    cells[0].onclick = () => copyText(item.formatted);
    cells[1].onclick = () => copyText(String(item.seconds));
    cells[2].onclick = () => copyText(String(item.millis));
    tbody.appendChild(tr);
  });
}

function initTimestampTool() {
  const now = new Date();
  $("ts-in").value = String(Math.floor(now.getTime() / 1000));
  $("time-in").value = formatLocalDateTime(now);
  updateLiveTimestamp();
  if (liveTsTimer) clearInterval(liveTsTimer);
  liveTsTimer = setInterval(updateLiveTimestamp, 1000);

  $("ts-unit").addEventListener("change", () => {
    updateLiveTimestamp();
    if ($("ts-in").value.trim()) runTimestampToTime();
  });
  $("ts-to-time-tz").addEventListener("change", () => {
    loadCommonTimestamps();
    if ($("ts-in").value.trim()) runTimestampToTime();
  });
  $("time-to-ts-tz").addEventListener("change", () => {
    if ($("time-in").value.trim()) runTimeToTimestamp();
  });
  $("ts-in").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runTimestampToTime();
    }
  });
  $("time-in").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runTimeToTimestamp();
    }
  });

  loadCommonTimestamps();
}

// ==================== CRON 表达式解析与可视化生成器 ====================

const CRON_FIELD_CONF = {
  sec:   { label: "秒", min: 0, max: 59, allowQuestion: false, allowLast: false, unit: "秒" },
  min:   { label: "分", min: 0, max: 59, allowQuestion: false, allowLast: false, unit: "分钟" },
  hour:  { label: "时", min: 0, max: 23, allowQuestion: false, allowLast: false, unit: "小时" },
  dom:   { label: "日", min: 1, max: 31, allowQuestion: true,  allowLast: true,  unit: "天" },
  month: { label: "月", min: 1, max: 12, allowQuestion: false, allowLast: false, unit: "月" },
  dow:   { label: "周", min: 1, max: 7,  allowQuestion: true,  allowLast: false, unit: "周",
           names: { 1: "周一", 2: "周二", 3: "周三", 4: "周四", 5: "周五", 6: "周六", 7: "周日" } }
};

let cronActiveField = "sec";
let cronParseDebounce = null;
let cronGenState = createDefaultCronGenState();

function createDefaultCronGenState() {
  return {
    sec:   { mode: "specific", start: 0, end: 5, stepStart: 0, step: 5, specific: [0] },
    min:   { mode: "step",     start: 0, end: 5, stepStart: 0, step: 5, specific: [0] },
    hour:  { mode: "every",    start: 9, end: 18, stepStart: 0, step: 1, specific: [0] },
    dom:   { mode: "every",    start: 1, end: 5, stepStart: 1, step: 1, specific: [1] },
    month: { mode: "every",    start: 1, end: 6, stepStart: 1, step: 1, specific: [1] },
    dow:   { mode: "question", start: 1, end: 5, stepStart: 1, step: 1, specific: [1] }
  };
}

function buildFieldExpr(fieldKey) {
  const st = cronGenState[fieldKey];
  const conf = CRON_FIELD_CONF[fieldKey];
  const digits = parseInt($("cron-gen-digits")?.value || "6", 10);
  const dowMode = $("cron-dow-mode")?.value || "standard";

  const mapDowOut = (v) => {
    if (fieldKey !== "dow") return v;
    if (dowMode === "quartz") {
      // UI 1=周一..6=周六,7=周日 -> Quartz 2=周一..7=周六,1=周日
      return v === 7 ? 1 : v + 1;
    }
    // standard: 1..6, 0=周日
    return v === 7 ? 0 : v;
  };

  const parseIntOr = (raw, fallback) => {
    const n = parseInt(raw, 10);
    return Number.isNaN(n) ? fallback : n;
  };

  switch (st.mode) {
    case "every":
      return "*";
    case "question":
      return digits === 5 ? "*" : "?";
    case "last":
      return "L";
    case "range": {
      const a = Math.max(conf.min, Math.min(conf.max, parseIntOr(st.start, conf.min)));
      const b = Math.max(conf.min, Math.min(conf.max, parseIntOr(st.end, conf.max)));
      const lo = Math.min(a, b);
      const hi = Math.max(a, b);
      if (fieldKey === "dow") {
        const ma = mapDowOut(lo);
        const mb = mapDowOut(hi);
        if (ma <= mb) {
          return `${ma}-${mb}`;
        }
        // 跨周日（如 1-7 / 5-7 在 standard 或 quartz 下映射后倒挂）时展开为合法枚举
        const list = [];
        for (let d = lo; d <= hi; d++) list.push(mapDowOut(d));
        return list.join(",");
      }
      return `${lo}-${hi}`;
    }
    case "step": {
      const s = Math.max(conf.min, Math.min(conf.max, parseIntOr(st.stepStart, conf.min)));
      const step = Math.max(1, parseIntOr(st.step, 1));
      if (s === conf.min && fieldKey !== "dow") {
        return `*/${step}`;
      }
      return `${mapDowOut(s)}/${step}`;
    }
    case "specific": {
      const arr = (st.specific && st.specific.length ? st.specific : [conf.min])
        .slice()
        .sort((a, b) => a - b)
        .map(mapDowOut);
      return arr.join(",");
    }
    default:
      return "*";
  }
}

function syncCronFromBuilder() {
  const digits = parseInt($("cron-gen-digits")?.value || "6", 10);
  const keys = digits === 6 ? ["sec", "min", "hour", "dom", "month", "dow"] : ["min", "hour", "dom", "month", "dow"];
  const parts = keys.map((k) => {
    const val = buildFieldExpr(k);
    const prev = $(`cg-preview-${k}`);
    if (prev) prev.textContent = val;
    return val;
  });
  $("cron-expr").value = parts.join(" ");
  clearTimeout(cronParseDebounce);
  cronParseDebounce = setTimeout(() => runCronParse(true), 80);
}

function renderCronGenEditor() {
  const fieldKey = cronActiveField;
  const conf = CRON_FIELD_CONF[fieldKey];
  const st = cronGenState[fieldKey];
  const digits = parseInt($("cron-gen-digits")?.value || "6", 10);
  const editor = $("cronGenEditor");
  if (!editor) return;

  const isDow = fieldKey === "dow";
  const formatOpt = (v) => (isDow ? conf.names[v] : String(v).padStart(conf.max >= 10 && conf.min === 0 ? 2 : 1, "0"));

  let html = `
    <label class="cron-mode-row">
      <input type="radio" name="cg-mode" value="every" ${st.mode === "every" ? "checked" : ""} />
      <span>每${conf.label} (<code class="mono">*</code>)</span>
    </label>
  `;

  if (conf.allowQuestion && digits === 6) {
    html += `
      <label class="cron-mode-row">
        <input type="radio" name="cg-mode" value="question" ${st.mode === "question" ? "checked" : ""} />
        <span>不指定 (<code class="mono">?</code>)</span>
      </label>
    `;
  }

  if (conf.allowLast) {
    html += `
      <label class="cron-mode-row">
        <input type="radio" name="cg-mode" value="last" ${st.mode === "last" ? "checked" : ""} />
        <span>月末 (<code class="mono">L</code>)</span>
      </label>
    `;
  }

  html += `
    <label class="cron-mode-row">
      <input type="radio" name="cg-mode" value="range" ${st.mode === "range" ? "checked" : ""} />
      <span>周期：从</span>
      <input type="number" class="form-input mono cron-num-input" id="cg-range-start" min="${conf.min}" max="${conf.max}" value="${st.start}" />
      <span>到</span>
      <input type="number" class="form-input mono cron-num-input" id="cg-range-end" min="${conf.min}" max="${conf.max}" value="${st.end}" />
      <span>${isDow ? "（1=周一 … 7=周日）" : conf.label}</span>
    </label>
    <label class="cron-mode-row">
      <input type="radio" name="cg-mode" value="step" ${st.mode === "step" ? "checked" : ""} />
      <span>间隔：从</span>
      <input type="number" class="form-input mono cron-num-input" id="cg-step-start" min="${conf.min}" max="${conf.max}" value="${st.stepStart}" />
      <span>开始，每隔</span>
      <input type="number" class="form-input mono cron-num-input" id="cg-step-val" min="1" max="${conf.max}" value="${st.step}" />
      <span>${conf.unit}执行一次</span>
    </label>
    <div>
      <label class="cron-mode-row">
        <input type="radio" name="cg-mode" value="specific" ${st.mode === "specific" ? "checked" : ""} />
        <span>指定${conf.label}：</span>
      </label>
      <div class="cron-chip-grid ${isDow ? "wide" : ""}" id="cg-chips">
        ${Array.from({ length: conf.max - conf.min + 1 }, (_, i) => {
          const val = conf.min + i;
          const active = st.mode === "specific" && st.specific.includes(val);
          return `<button type="button" class="cron-chip mono ${active ? "selected" : ""}" data-val="${val}">${formatOpt(val)}</button>`;
        }).join("")}
      </div>
    </div>
  `;

  editor.innerHTML = html;

  const autoBalanceDomDow = () => {
    if (digits !== 6) return;
    if (fieldKey === "dom" && st.mode !== "question" && st.mode !== "every") {
      cronGenState.dow.mode = "question";
    } else if (fieldKey === "dow" && st.mode !== "question" && st.mode !== "every") {
      cronGenState.dom.mode = "question";
    }
  };

  editor.querySelectorAll('input[name="cg-mode"]').forEach((radio) => {
    radio.addEventListener("change", () => {
      st.mode = radio.value;
      autoBalanceDomDow();
      renderCronGenEditor();
      syncCronFromBuilder();
    });
  });

  const bindNum = (id, prop, targetMode) => {
    const el = $(id);
    if (!el) return;
    el.addEventListener("input", () => {
      st[prop] = parseInt(el.value, 10);
      st.mode = targetMode;
      const r = editor.querySelector(`input[name="cg-mode"][value="${targetMode}"]`);
      if (r) r.checked = true;
      autoBalanceDomDow();
      syncCronFromBuilder();
    });
  };
  bindNum("cg-range-start", "start", "range");
  bindNum("cg-range-end", "end", "range");
  bindNum("cg-step-start", "stepStart", "step");
  bindNum("cg-step-val", "step", "step");

  editor.querySelectorAll(".cron-chip").forEach((chip) => {
    chip.addEventListener("click", () => {
      const val = parseInt(chip.dataset.val, 10);
      if (st.mode !== "specific") {
        st.mode = "specific";
        st.specific = [val];
      } else {
        const idx = st.specific.indexOf(val);
        if (idx >= 0) {
          if (st.specific.length > 1) st.specific.splice(idx, 1);
        } else {
          st.specific.push(val);
        }
      }
      autoBalanceDomDow();
      renderCronGenEditor();
      syncCronFromBuilder();
    });
  });
}

function onCronGenDigitsChange() {
  const digits = parseInt($("cron-gen-digits").value, 10);
  const secTab = document.querySelector('#cronGenTabs .cron-tab[data-field="sec"]');
  if (secTab) secTab.classList.toggle("hidden", digits === 5);
  if (digits === 5 && cronActiveField === "sec") {
    selectCronGenTab("min");
  } else {
    renderCronGenEditor();
  }
  syncCronFromBuilder();
}

function selectCronGenTab(fieldKey) {
  cronActiveField = fieldKey;
  document.querySelectorAll("#cronGenTabs .cron-tab").forEach((t) => {
    t.classList.toggle("active", t.dataset.field === fieldKey);
  });
  renderCronGenEditor();
}

function resetCronBuilder() {
  cronGenState = createDefaultCronGenState();
  renderCronGenEditor();
  syncCronFromBuilder();
  showToast("已重置为默认表达式", "info");
}

function applyCronExample(expr) {
  $("cron-expr").value = expr;
  runCronParse(false);
}

async function runCronParse(silent = false) {
  const expr = $("cron-expr").value.trim();
  const dowMode = $("cron-dow-mode").value;
  const count = parseInt($("cron-count").value, 10) || 5;
  $("cron-next-title").textContent = `接下来 ${count} 次执行时间`;

  const { res } = await callGo("ParseCron", expr, dowMode, count);
  const summaryEl = $("cron-summary");
  const bdEl = $("cron-breakdown");
  const runsEl = $("cron-runs");

  if (!res.ok || !res.data) {
    summaryEl.textContent = res.message || "表达式解析失败";
    summaryEl.classList.add("error");
    $("cron-format-badge").textContent = "解析失败";
    bdEl.innerHTML = "";
    runsEl.innerHTML = `<div class="ts-result-sub">请检查 Cron 语法是否正确</div>`;
    if (!silent) showToast(res.message || "解析失败", "error");
    return;
  }

  const d = res.data;
  summaryEl.classList.remove("error");
  summaryEl.textContent = d.summary;
  $("cron-format-badge").textContent = d.format;

  bdEl.innerHTML = "";
  (d.fields || []).forEach((f) => {
    const row = document.createElement("div");
    row.className = "cron-breakdown-item";
    row.innerHTML = `
      <span class="cron-bd-label">${f.label}</span>
      <code class="cron-bd-raw mono"></code>
      <span class="cron-bd-meaning"></span>
    `;
    row.querySelector(".cron-bd-raw").textContent = f.raw;
    row.querySelector(".cron-bd-meaning").textContent = f.meaning;
    bdEl.appendChild(row);
  });

  runsEl.innerHTML = "";
  if (!d.nextRuns || !d.nextRuns.length) {
    runsEl.innerHTML = `<div class="ts-result-sub">未来 12 年内无匹配执行时间</div>`;
  } else {
    d.nextRuns.forEach((r) => {
      const item = document.createElement("div");
      item.className = "cron-run-item";
      item.title = "点击复制执行时间";
      item.innerHTML = `
        <div class="cron-run-left">
          <span class="cron-run-idx">${r.index}</span>
          <span class="cron-run-time mono">${r.time}</span>
        </div>
        <span class="cron-run-meta">${r.weekday} · ${r.relative}</span>
      `;
      item.onclick = () => copyText(r.time);
      runsEl.appendChild(item);
    });
  }

  if (!silent) showToast("CRON 解析成功", "success");
}

function initCronTool() {
  document.querySelectorAll("#cronGenTabs .cron-tab").forEach((btn) => {
    btn.addEventListener("click", () => selectCronGenTab(btn.dataset.field));
  });
  $("cron-dow-mode").addEventListener("change", () => {
    const prevDow = $("cg-preview-dow");
    if (prevDow) prevDow.textContent = buildFieldExpr("dow");
    runCronParse(true);
  });
  $("cron-count").addEventListener("change", () => runCronParse(true));
  $("cron-expr").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runCronParse(false);
    }
  });
  renderCronGenEditor();
  runCronParse(true);
}

// ==================== JSON 美化与树形视图 ====================

let jsonLastOutput = "";
let jsonActiveView = "highlight";

function escapeHTML(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function highlightJSONLine(line) {
  // 对单行格式化 JSON 做安全词法高亮，保留原始数字文本零失真
  const tokenRe = /("(?:\\.|[^"\\])*")(\s*:)?|\b(true|false)\b|\b(null)\b|(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|([{}\[\],:])/g;
  let out = "";
  let lastIdx = 0;
  let m;
  while ((m = tokenRe.exec(line)) !== null) {
    if (m.index > lastIdx) {
      out += escapeHTML(line.slice(lastIdx, m.index));
    }
    if (m[1] !== undefined) {
      if (m[2] !== undefined) {
        out += `<span class="jt-key">${escapeHTML(m[1])}</span><span class="jt-punc">${escapeHTML(m[2])}</span>`;
      } else {
        out += `<span class="jt-str">${escapeHTML(m[1])}</span>`;
      }
    } else if (m[3] !== undefined) {
      out += `<span class="jt-bool">${m[3]}</span>`;
    } else if (m[4] !== undefined) {
      out += `<span class="jt-null">null</span>`;
    } else if (m[5] !== undefined) {
      out += `<span class="jt-num">${m[5]}</span>`;
    } else if (m[6] !== undefined) {
      out += `<span class="jt-punc">${m[6]}</span>`;
    }
    lastIdx = tokenRe.lastIndex;
  }
  if (lastIdx < line.length) {
    out += escapeHTML(line.slice(lastIdx));
  }
  return out || "&nbsp;";
}

function renderJSONHighlight(text) {
  const box = $("json-view-highlight");
  if (!text) {
    box.innerHTML = `<div class="json-placeholder">点击「美化」或按 Ctrl + Enter</div>`;
    return;
  }
  const lines = text.split("\n");
  const frag = document.createDocumentFragment();
  for (let i = 0; i < lines.length; i++) {
    const row = document.createElement("div");
    row.className = "json-line";
    row.innerHTML = `<span class="json-ln">${i + 1}</span><span class="json-lc">${highlightJSONLine(lines[i])}</span>`;
    frag.appendChild(row);
  }
  box.innerHTML = "";
  box.appendChild(frag);
}

// 无损递归下降 JSON 解析器：数字保留原始字符串，不丢失 64 位雪花 ID 精度
function parseJSONLossless(src) {
  let i = 0;
  const n = src.length;
  const skipWS = () => {
    while (i < n && (src[i] === " " || src[i] === "\t" || src[i] === "\n" || src[i] === "\r")) i++;
  };
  const parseString = () => {
    const start = i++;
    while (i < n) {
      const ch = src[i++];
      if (ch === "\\") { i++; continue; }
      if (ch === '"') return JSON.parse(src.slice(start, i));
    }
    throw new Error("字符串未闭合");
  };
  const parseValue = () => {
    skipWS();
    if (i >= n) throw new Error("意外结束");
    const ch = src[i];
    if (ch === "{") {
      i++;
      const entries = [];
      skipWS();
      if (src[i] === "}") { i++; return { type: "object", entries }; }
      while (i < n) {
        skipWS();
        const key = parseString();
        skipWS();
        if (src[i++] !== ":") throw new Error("缺少冒号");
        const val = parseValue();
        entries.push({ key, val });
        skipWS();
        if (src[i] === ",") { i++; continue; }
        if (src[i] === "}") { i++; return { type: "object", entries }; }
        throw new Error("对象语法错误");
      }
    }
    if (ch === "[") {
      i++;
      const items = [];
      skipWS();
      if (src[i] === "]") { i++; return { type: "array", items }; }
      while (i < n) {
        items.push(parseValue());
        skipWS();
        if (src[i] === ",") { i++; continue; }
        if (src[i] === "]") { i++; return { type: "array", items }; }
        throw new Error("数组语法错误");
      }
    }
    if (ch === '"') {
      return { type: "string", raw: parseString() };
    }
    if (src.startsWith("true", i)) { i += 4; return { type: "boolean", raw: "true" }; }
    if (src.startsWith("false", i)) { i += 5; return { type: "boolean", raw: "false" }; }
    if (src.startsWith("null", i)) { i += 4; return { type: "null", raw: "null" }; }
    const numMatch = /^-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?/.exec(src.slice(i));
    if (numMatch) {
      i += numMatch[0].length;
      return { type: "number", raw: numMatch[0] };
    }
    throw new Error("无法识别的值");
  };
  const ast = parseValue();
  skipWS();
  if (i < n) throw new Error("存在尾随字符");
  return ast;
}

function buildJSONTreeElement(node, keyName, path, isLast, isRoot) {
  const wrap = document.createElement("div");
  wrap.className = isRoot ? "jtree-node jtree-root" : "jtree-node";
  const comma = isLast ? "" : `<span class="jt-punc">,</span>`;
  const keyHTML = keyName !== null
    ? `<span class="jt-key jtree-copyable" title="点击复制路径: ${escapeHTML(path)}">${escapeHTML(JSON.stringify(keyName))}</span><span class="jt-punc">: </span>`
    : "";

  if (node.type === "object" || node.type === "array") {
    const isObj = node.type === "object";
    const open = isObj ? "{" : "[";
    const close = isObj ? "}" : "]";
    const count = isObj ? node.entries.length : node.items.length;

    if (count === 0) {
      wrap.innerHTML = `<div class="jtree-row">${keyHTML}<span class="jt-punc">${open}${close}</span>${comma}</div>`;
    } else {
      const header = document.createElement("div");
      header.className = "jtree-row";
      const toggle = document.createElement("button");
      toggle.type = "button";
      toggle.className = "jtree-toggle";
      toggle.textContent = "▼";
      header.appendChild(toggle);

      const labelSpan = document.createElement("span");
      labelSpan.innerHTML = `${keyHTML}<span class="jt-punc">${open}</span><span class="jtree-badge">${count} 项</span>`;
      header.appendChild(labelSpan);

      const collapsedTail = document.createElement("span");
      collapsedTail.className = "hidden";
      collapsedTail.innerHTML = `<span class="jt-punc">… ${close}</span>${comma}`;
      header.appendChild(collapsedTail);
      wrap.appendChild(header);

      const children = document.createElement("div");
      children.className = "jtree-children";
      if (isObj) {
        node.entries.forEach((entry, idx) => {
          const childPath = /^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(entry.key)
            ? `${path}.${entry.key}`
            : `${path}[${JSON.stringify(entry.key)}]`;
          children.appendChild(buildJSONTreeElement(entry.val, entry.key, childPath, idx === count - 1, false));
        });
      } else {
        node.items.forEach((item, idx) => {
          children.appendChild(buildJSONTreeElement(item, null, `${path}[${idx}]`, idx === count - 1, false));
        });
      }
      const closeLine = document.createElement("div");
      closeLine.innerHTML = `<span class="jt-punc">${close}</span>${comma}`;
      children.appendChild(closeLine);
      wrap.appendChild(children);

      const setCollapsed = (flag) => {
        children.classList.toggle("collapsed", flag);
        collapsedTail.classList.toggle("hidden", !flag);
        toggle.textContent = flag ? "▶" : "▼";
      };
      toggle.onclick = () => setCollapsed(!children.classList.contains("collapsed"));
      wrap._setCollapsed = setCollapsed;
    }
  } else {
    let valHTML = "";
    let copyVal = "";
    if (node.type === "string") {
      valHTML = `<span class="jt-str jtree-copyable" title="点击复制字符串值">${escapeHTML(JSON.stringify(node.raw))}</span>`;
      copyVal = node.raw;
    } else if (node.type === "number") {
      valHTML = `<span class="jt-num jtree-copyable" title="点击复制数值">${escapeHTML(node.raw)}</span>`;
      copyVal = node.raw;
    } else if (node.type === "boolean") {
      valHTML = `<span class="jt-bool jtree-copyable" title="点击复制">${node.raw}</span>`;
      copyVal = node.raw;
    } else {
      valHTML = `<span class="jt-null">null</span>`;
      copyVal = "null";
    }
    wrap.innerHTML = `<div class="jtree-row">${keyHTML}${valHTML}${comma}</div>`;
    const valSpan = wrap.querySelector(".jt-str, .jt-num, .jt-bool");
    if (valSpan) {
      valSpan.onclick = () => copyText(copyVal);
    }
  }

  const keySpan = wrap.querySelector(":scope > .jtree-row .jt-key");
  if (keySpan) {
    keySpan.onclick = () => copyText(path);
  }
  return wrap;
}

function renderJSONTree(text) {
  const treeBox = $("json-view-tree");
  if (!text) {
    treeBox.innerHTML = `<div class="json-placeholder">暂无可折叠的 JSON 结构</div>`;
    return;
  }
  try {
    const ast = parseJSONLossless(text);
    treeBox.innerHTML = "";
    treeBox.appendChild(buildJSONTreeElement(ast, null, "$", true, true));
  } catch {
    treeBox.innerHTML = `<div class="json-placeholder">非标准 JSON 结构，请切至高亮或纯文本查看</div>`;
  }
}

function toggleAllJSONTree(expand) {
  $("json-view-tree").querySelectorAll(".jtree-node").forEach((n) => {
    if (typeof n._setCollapsed === "function") {
      n._setCollapsed(!expand);
    }
  });
}

function switchJSONView(view) {
  jsonActiveView = view;
  document.querySelectorAll("#jsonViewTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === view);
  });
  $("json-view-highlight").classList.toggle("hidden", view !== "highlight");
  $("json-view-tree").classList.toggle("hidden", view !== "tree");
  $("json-view-raw").classList.toggle("hidden", view !== "raw");
  $("jsonTreeExpandBtn").classList.toggle("hidden", view !== "tree");
  $("jsonTreeCollapseBtn").classList.toggle("hidden", view !== "tree");
  if (view === "tree" && jsonLastOutput) {
    renderJSONTree(jsonLastOutput);
  }
}

function setJSONError(msg) {
  const banner = $("json-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function applyJSONResult(res, label, ms) {
  if (!res.ok || !res.data) {
    setJSONError(res.message || `${label}失败`);
    showToast(res.message || `${label}失败`, "error");
    return;
  }
  setJSONError("");
  jsonLastOutput = res.data.output || "";
  $("json-out-stat").textContent = `${res.data.lines} 行 / ${res.data.bytes} 字节`;
  $("json-view-raw").value = jsonLastOutput;
  renderJSONHighlight(jsonLastOutput);
  if (jsonActiveView === "tree") {
    renderJSONTree(jsonLastOutput);
  }
  showToast(`${label}成功 (${ms} ms)`, "success");
}

async function runJSONFormat() {
  const { res, ms } = await callGo("JSONFormat", $("json-in").value, $("json-indent").value);
  applyJSONResult(res, "JSON 美化", ms);
}

async function runJSONCompress() {
  const { res, ms } = await callGo("JSONCompress", $("json-in").value);
  applyJSONResult(res, "JSON 压缩", ms);
}

async function runJSONSortKeys() {
  const { res, ms } = await callGo("JSONSortKeys", $("json-in").value, $("json-indent").value);
  applyJSONResult(res, "Key 排序", ms);
}

async function runJSONEscape() {
  const { res, ms } = await callGo("JSONEscape", $("json-in").value);
  applyJSONResult(res, "JSON 转义", ms);
}

async function runJSONUnescape() {
  const { res, ms } = await callGo("JSONUnescape", $("json-in").value, $("json-indent").value);
  applyJSONResult(res, "JSON 去转义", ms);
}

function copyJSONOutput() {
  if (!jsonLastOutput) {
    showToast("暂无可复制的结果", "info");
    return;
  }
  copyText(jsonLastOutput);
}

function applyJSONOutputToInput() {
  if (!jsonLastOutput) {
    showToast("当前没有可回填的输出结果", "info");
    return;
  }
  setFieldValue("json-in", jsonLastOutput);
  showToast("已将结果回填至输入框", "info");
}

function clearJSONPanel() {
  setFieldValue("json-in", "");
  jsonLastOutput = "";
  $("json-view-raw").value = "";
  $("json-out-stat").textContent = "0 行 / 0 字节";
  setJSONError("");
  renderJSONHighlight("");
  renderJSONTree("");
}

function fillJSONSample() {
  const sample = `{"service":"CodeTools","orderId":1868482910384729184,"success":true,"timestamp":1797384352,"meta":{"author":"Huay","tags":["SM2","SM4","CRON","JSON"],"extra":null}}`;
  setFieldValue("json-in", sample);
  runJSONFormat();
}

function initJSONTool() {
  document.querySelectorAll("#jsonViewTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchJSONView(btn.dataset.view));
  });
  // 支持在 JSON 输入框按 Tab 键插入两个空格
  $("json-in").addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const el = e.target;
      const start = el.selectionStart;
      const end = el.selectionEnd;
      el.value = el.value.slice(0, start) + "  " + el.value.slice(end);
      el.selectionStart = el.selectionEnd = start + 2;
      updateCounter("json-in");
    }
  });
}

// ==================== 配置格式转换 (JSON / YAML / Properties) ====================

let convTargetFormat = "yaml";
let convLastDetectedFormat = "";
const CONV_FMT_LABELS = {
  json: "JSON",
  yaml: "YAML",
  properties: "Properties"
};

function setConvError(msg) {
  const banner = $("conv-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function selectConvTarget(fmt, autoRun = true) {
  convTargetFormat = fmt;
  document.querySelectorAll("#convTargetTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.target === fmt);
  });
  $("conv-out-title").textContent = `输出 (${CONV_FMT_LABELS[fmt] || fmt})`;
  if (autoRun && $("conv-in").value.trim()) {
    runConfigConvert();
  }
}

async function runConfigConvert() {
  const input = $("conv-in").value;
  const fromFmt = $("conv-from").value;
  const indent = parseInt($("conv-indent").value, 10) || 2;
  const inferTypes = $("conv-infer-types").checked;

  const { res, ms } = await callGo("ConvertConfig", input, fromFmt, convTargetFormat, indent, inferTypes);
  if (!res.ok || !res.data) {
    setConvError(res.message || "转换失败");
    showToast(res.message || "转换失败", "error");
    return;
  }

  setConvError("");
  const d = res.data;
  $("conv-out").value = d.output || "";
  $("conv-out-stat").textContent = `${d.lines} 行 / ${d.bytes} 字节`;

  const badge = $("conv-detected-badge");
  convLastDetectedFormat = d.detectedFormat || "";
  if (fromFmt === "auto" && d.detectedFormat) {
    badge.textContent = `已识别: ${CONV_FMT_LABELS[d.detectedFormat] || d.detectedFormat}`;
    badge.classList.remove("hidden");
  } else {
    badge.classList.add("hidden");
  }
  showToast(`已转换为 ${CONV_FMT_LABELS[convTargetFormat]} (${ms} ms)`, "success");
}

function swapConfigConv() {
  const out = $("conv-out").value;
  if (!out.trim()) {
    showToast("暂无可互换的输出内容", "info");
    return;
  }
  const prevFrom = $("conv-from").value;
  let nextTarget = prevFrom !== "auto" ? prevFrom : (convLastDetectedFormat || "json");
  if (nextTarget === convTargetFormat) {
    nextTarget = convTargetFormat === "yaml" ? "json" : "yaml";
  }

  const newFrom = convTargetFormat;
  setFieldValue("conv-in", out);
  $("conv-from").value = newFrom;
  convLastDetectedFormat = "";
  $("conv-detected-badge").classList.add("hidden");
  selectConvTarget(nextTarget, true);
}

function clearConfigConv() {
  setFieldValue("conv-in", "");
  $("conv-out").value = "";
  $("conv-out-stat").textContent = "0 行 / 0 字节";
  $("conv-detected-badge").classList.add("hidden");
  setConvError("");
}

function fillConvSample(kind) {
  if (kind === "properties") {
    setFieldValue(
      "conv-in",
      `# Spring Boot application.properties\nserver.port=18081\nspring.application.name=CodeTools\nspring.datasource.url=jdbc:mysql://127.0.0.1:3306/demo?useSSL=false&serverTimezone=UTC\napp.enabled=true\napp.servers[0].host=10.0.0.1\napp.servers[0].port=8080\napp.servers[1].host=10.0.0.2\napp.servers[1].port=8081`
    );
    $("conv-from").value = "properties";
    selectConvTarget("yaml", true);
  } else if (kind === "yaml") {
    setFieldValue(
      "conv-in",
      `server:\n  port: 18081\nspring:\n  application:\n    name: CodeTools\n  redis:\n    host: 127.0.0.1\n    port: 6379\n    database: 0\napp:\n  enabled: true\n  tags:\n    - dev\n    - prod`
    );
    $("conv-from").value = "yaml";
    selectConvTarget("properties", true);
  } else {
    setFieldValue(
      "conv-in",
      `{\n  "server": { "port": 18081 },\n  "spring": { "application": { "name": "CodeTools" } },\n  "app": { "enabled": true, "orderId": 1868482910384729184, "tags": ["dev", "prod"] }\n}`
    );
    $("conv-from").value = "json";
    selectConvTarget("yaml", true);
  }
}

function initConfigConvTool() {
  document.querySelectorAll("#convTargetTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => selectConvTarget(btn.dataset.target, true));
  });
  $("conv-indent").addEventListener("change", () => {
    if ($("conv-in").value.trim()) runConfigConvert();
  });
  $("conv-infer-types").addEventListener("change", () => {
    if ($("conv-in").value.trim()) runConfigConvert();
  });
  $("conv-in").addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const el = e.target;
      const start = el.selectionStart;
      const end = el.selectionEnd;
      el.value = el.value.slice(0, start) + "  " + el.value.slice(end);
      el.selectionStart = el.selectionEnd = start + 2;
      updateCounter("conv-in");
    }
  });
}

// ==================== SQL 通用语法高亮（供 MyBatis 与 SQL 格式化共享） ====================

const SQL_HIGHLIGHT_KEYWORDS = new Set([
  "SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "IN", "IS", "NULL", "AS", "ON", "USING",
  "JOIN", "INNER", "LEFT", "RIGHT", "FULL", "OUTER", "CROSS", "NATURAL", "STRAIGHT",
  "GROUP", "BY", "HAVING", "ORDER", "ASC", "DESC", "LIMIT", "OFFSET", "UNION", "ALL", "DISTINCT",
  "INSERT", "INTO", "VALUES", "VALUE", "IGNORE", "REPLACE", "UPDATE", "SET", "DELETE", "TRUNCATE",
  "CREATE", "ALTER", "DROP", "TABLE", "VIEW", "INDEX", "DATABASE", "IF", "EXISTS", "PRIMARY", "KEY",
  "FOREIGN", "REFERENCES", "UNIQUE", "DEFAULT", "AUTO_INCREMENT", "COMMENT", "ENGINE", "CHARSET",
  "CASE", "WHEN", "THEN", "ELSE", "END", "LIKE", "ILIKE", "RLIKE", "REGEXP", "BETWEEN", "TRUE", "FALSE",
  "WITH", "RECURSIVE", "OVER", "PARTITION", "DUPLICATE", "RETURNING", "FOR", "EXPLAIN", "SHOW",
  "CAST", "CONVERT", "COALESCE", "IFNULL", "NULLIF", "COUNT", "SUM", "AVG", "MIN", "MAX", "CONCAT"
]);

function highlightSQLLine(line, state) {
  let out = "";
  let i = 0;
  const n = line.length;
  while (i < n) {
    if (state && state.inBlockComment) {
      const end = line.indexOf("*/", i);
      if (end < 0) {
        out += `<span class="sql-cmt">${escapeHTML(line.slice(i))}</span>`;
        break;
      }
      out += `<span class="sql-cmt">${escapeHTML(line.slice(i, end + 2))}</span>`;
      state.inBlockComment = false;
      i = end + 2;
      continue;
    }
    const ch = line[i];
    // 单行注释 -- 或 #（非 #{）
    if ((ch === "-" && line[i + 1] === "-") || (ch === "#" && line[i + 1] !== "{")) {
      out += `<span class="sql-cmt">${escapeHTML(line.slice(i))}</span>`;
      break;
    }
    // 块注释 /* ... */（支持跨行）
    if (ch === "/" && line[i + 1] === "*") {
      const end = line.indexOf("*/", i + 2);
      if (end < 0) {
        if (state) state.inBlockComment = true;
        out += `<span class="sql-cmt">${escapeHTML(line.slice(i))}</span>`;
        break;
      }
      const slice = line.slice(i, end + 2);
      out += `<span class="sql-cmt">${escapeHTML(slice)}</span>`;
      i += slice.length;
      continue;
    }
    // 单引号字符串
    if (ch === "'") {
      let j = i + 1;
      while (j < n) {
        if (line[j] === "\\" && j + 1 < n) {
          j += 2;
          continue;
        }
        if (line[j] === "'") {
          if (line[j + 1] === "'") {
            j += 2;
            continue;
          }
          j++;
          break;
        }
        j++;
      }
      out += `<span class="sql-str">${escapeHTML(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    // 反引号 / 双引号标识符
    if (ch === "`" || ch === '"') {
      let j = i + 1;
      while (j < n && line[j] !== ch) j++;
      if (j < n) j++;
      out += `<span class="sql-ident">${escapeHTML(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    // 占位符 ?, #{...}, ${...}
    if (ch === "?" || ((ch === "#" || ch === "$") && line[i + 1] === "{")) {
      let j = i + 1;
      if (ch !== "?") {
        const close = line.indexOf("}", i + 2);
        j = close >= 0 ? close + 1 : n;
      }
      out += `<span class="sql-ph">${escapeHTML(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    // 数字
    if (/[0-9]/.test(ch) && (i === 0 || !/[A-Za-z0-9_$]/.test(line[i - 1]))) {
      let j = i + 1;
      while (j < n && /[0-9.eE]/.test(line[j])) j++;
      out += `<span class="sql-num">${escapeHTML(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    // 单词 / 关键字
    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < n && /[A-Za-z0-9_$]/.test(line[j])) j++;
      const word = line.slice(i, j);
      if (SQL_HIGHLIGHT_KEYWORDS.has(word.toUpperCase())) {
        out += `<span class="sql-kw">${escapeHTML(word)}</span>`;
      } else {
        out += escapeHTML(word);
      }
      i = j;
      continue;
    }
    out += escapeHTML(ch);
    i++;
  }
  return out;
}

function renderSQLHighlight(containerId, text, emptyTip) {
  const container = $(containerId);
  if (!text) {
    container.innerHTML = `<div class="json-placeholder">${escapeHTML(emptyTip)}</div>`;
    return;
  }
  const lines = text.split("\n");
  const state = { inBlockComment: false };
  const html = lines
    .map((line, idx) => `<div class="json-line"><span class="json-ln">${idx + 1}</span><span class="json-lc">${highlightSQLLine(line, state)}</span></div>`)
    .join("");
  container.innerHTML = html;
}

// ==================== JSON 对比 ====================

let lastJSONDiffData = null;
let jdiffCurrentView = "side";

function setJSONDiffError(msg) {
  const banner = $("jdiff-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function switchJSONDiffView(view) {
  jdiffCurrentView = view;
  document.querySelectorAll("#jdiffViewTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === view);
  });
  $("jdiff-view-side").classList.toggle("hidden", view !== "side");
  $("jdiff-view-changes").classList.toggle("hidden", view !== "changes");
}

function renderJSONDiffResult(data) {
  const statsEl = $("jdiff-stats");
  const changeCountEl = $("jdiff-change-count");
  if (!data) {
    statsEl.innerHTML = `<span class="diff-pill neutral">等待对比</span>`;
    changeCountEl.textContent = "0";
    $("jdiff-view-side").innerHTML = `<div class="json-placeholder">输入两段 JSON 后点击「开始对比」</div>`;
    $("jdiff-view-changes").innerHTML = "";
    return;
  }

  const s = data.stats || { added: 0, removed: 0, modified: 0, unchanged: 0 };
  const changes = data.changes || [];
  changeCountEl.textContent = String(changes.length);

  if (data.equal) {
    statsEl.innerHTML = `<span class="diff-pill equal">完全一致</span><span class="diff-pill neutral">${s.unchanged} 行相同</span>`;
  } else if (data.orderOnlyDiff) {
    statsEl.innerHTML = `<span class="diff-pill equal">语义一致（仅键序不同）</span><span class="diff-pill neutral">相同行 ${s.unchanged}</span>`;
  } else {
    statsEl.innerHTML = `
      <span class="diff-pill added">+ 新增 ${s.added}</span>
      <span class="diff-pill removed">- 删除 ${s.removed}</span>
      <span class="diff-pill modified">~ 修改 ${s.modified}</span>
      <span class="diff-pill neutral">相同行 ${s.unchanged}</span>
    `;
  }

  // 渲染并排行级视图
  const onlyDiff = $("jdiff-only-diff").checked;
  const lines = (data.lines || []).filter((l) => !onlyDiff || l.type !== "equal");
  if (lines.length === 0) {
    $("jdiff-view-side").innerHTML = `<div class="json-placeholder">${data.equal ? "两段 JSON 内容完全一致，无差异行" : "无匹配显示行"}</div>`;
  } else {
    const rows = lines
      .map((l) => {
        const cls = l.type === "equal" ? "" : `jdiff-row-${l.type}`;
        const lNo = l.leftLineNo > 0 ? l.leftLineNo : "";
        const rNo = l.rightLineNo > 0 ? l.rightLineNo : "";
        const lHtml = l.leftText ? highlightJSONLine(l.leftText) : "";
        const rHtml = l.rightText ? highlightJSONLine(l.rightText) : "";
        return `<tr class="${cls}">
          <td class="jdiff-ln">${lNo}</td>
          <td class="jdiff-left-cell">${lHtml}</td>
          <td class="jdiff-ln">${rNo}</td>
          <td class="jdiff-right-cell">${rHtml}</td>
        </tr>`;
      })
      .join("");
    $("jdiff-view-side").innerHTML = `<table class="jdiff-table"><tbody>${rows}</tbody></table>`;
  }

  // 渲染语义路径差异列表
  if (changes.length === 0) {
    $("jdiff-view-changes").innerHTML = `<div class="json-placeholder">两段 JSON 语义一致</div>`;
  } else {
    const typeLabels = { added: "新增", removed: "删除", modified: "修改" };
    $("jdiff-view-changes").innerHTML = changes
      .map((c) => {
        let valsHtml = "";
        if (c.type === "added") {
          valsHtml = `<span class="jdiff-val-new mono">+ ${escapeHTML(c.newValue || "")}</span>`;
        } else if (c.type === "removed") {
          valsHtml = `<span class="jdiff-val-old mono">- ${escapeHTML(c.oldValue || "")}</span>`;
        } else {
          valsHtml = `<span class="jdiff-val-old mono">${escapeHTML(c.oldValue || "")}</span><span>→</span><span class="jdiff-val-new mono">${escapeHTML(c.newValue || "")}</span>`;
        }
        return `<div class="jdiff-change-card">
          <div class="jdiff-change-head">
            <span class="diff-pill ${c.type}">${typeLabels[c.type] || c.type}</span>
            <span class="jdiff-change-path mono">${escapeHTML(c.path)}</span>
          </div>
          <div class="jdiff-change-vals">${valsHtml}</div>
        </div>`;
      })
      .join("");
  }
}

async function runJSONDiff() {
  const left = $("jdiff-left").value;
  const right = $("jdiff-right").value;
  const sortKeys = $("jdiff-sort-keys").checked;
  const ignoreArr = $("jdiff-ignore-arr").checked;
  const indent = $("jdiff-indent").value;

  const { res, ms } = await callGo("JSONDiff", left, right, sortKeys, ignoreArr, indent);
  if (!res.ok || !res.data) {
    setJSONDiffError(res.message || "JSON 对比失败");
    showToast(res.message || "JSON 对比失败", "error");
    return;
  }
  setJSONDiffError("");
  lastJSONDiffData = res.data;
  renderJSONDiffResult(lastJSONDiffData);
  showToast(
    res.data.equal
      ? `对比完成：完全一致 (${ms} ms)`
      : res.data.orderOnlyDiff
        ? `语义一致，仅键序不同 (${ms} ms)`
        : `发现 ${res.data.changes.length} 处语义差异 (${ms} ms)`,
    "success"
  );
}

async function formatJSONDiffSide(side) {
  const id = side === "left" ? "jdiff-left" : "jdiff-right";
  const indent = $("jdiff-indent").value;
  const { res } = await callGo("JSONFormat", $(id).value, indent);
  if (!res.ok || !res.data) {
    showToast(res.message || "JSON 格式错误", "error");
    return;
  }
  setFieldValue(id, res.data.output || "");
  showToast("已美化", "success");
}

function swapJSONDiffInputs() {
  swapFields("jdiff-left", "jdiff-right");
  if ($("jdiff-left").value.trim() && $("jdiff-right").value.trim()) {
    runJSONDiff();
  }
}

function copyJSONDiffReport() {
  if (!lastJSONDiffData) {
    showToast("暂无可复制的对比结果", "info");
    return;
  }
  if (lastJSONDiffData.equal) {
    copyText("两段 JSON 完全一致（无差异）", "已复制差异摘要");
    return;
  }
  const lines = (lastJSONDiffData.changes || []).map((c) => {
    if (c.type === "added") return `[新增] ${c.path}: ${c.newValue}`;
    if (c.type === "removed") return `[删除] ${c.path}: ${c.oldValue}`;
    return `[修改] ${c.path}: ${c.oldValue} -> ${c.newValue}`;
  });
  copyText(lines.join("\n"), "已复制差异摘要");
}

function clearJSONDiff() {
  setFieldValue("jdiff-left", "");
  setFieldValue("jdiff-right", "");
  setJSONDiffError("");
  lastJSONDiffData = null;
  renderJSONDiffResult(null);
}

function fillJSONDiffSample() {
  setFieldValue(
    "jdiff-left",
    `{\n  "orderId": 1868482910384729184,\n  "app": "CodeTools",\n  "version": "1.0.0",\n  "timeout": 30,\n  "deprecated": true,\n  "tags": ["dev", "local"]\n}`
  );
  setFieldValue(
    "jdiff-right",
    `{\n  "app": "CodeTools",\n  "orderId": 1868482910384729185,\n  "version": "1.1.0",\n  "timeout": 30,\n  "tags": ["dev", "prod"],\n  "features": { "jsonDiff": true }\n}`
  );
  runJSONDiff();
}

function initJSONDiffTool() {
  document.querySelectorAll("#jdiffViewTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchJSONDiffView(btn.dataset.view));
  });
  $("jdiff-only-diff").addEventListener("change", () => {
    if (lastJSONDiffData) renderJSONDiffResult(lastJSONDiffData);
  });
  ["jdiff-sort-keys", "jdiff-ignore-arr", "jdiff-indent"].forEach((id) => {
    $(id).addEventListener("change", () => {
      if ($("jdiff-left").value.trim() && $("jdiff-right").value.trim()) runJSONDiff();
    });
  });
}

// ==================== 正则表达式测试器 ====================

let regexRightView = "matches";
let lastRegexResult = null;
let regexDebounceTimer = null;

const REGEX_PRESETS = {
  email: {
    pattern: `(?<user>[\\w.+-]+)@(?<domain>[\\w-]+(?:\\.[\\w-]+)+)`,
    flags: "g",
    text: "联系邮箱：admin@example.com，技术支持 dev.ops+01@sub.company.cn，非法：test@invalid",
    replace: "$<user> [at] $<domain>"
  },
  phone: {
    pattern: `(?<!\\d)(1[3-9]\\d)(\\d{4})(\\d{4})(?!\\d)`,
    flags: "g",
    text: "测试手机号：13812345678、19987654321，订单号 138123456789012 不应匹配",
    replace: "$1****$3"
  },
  ipv4: {
    pattern: `\\b(?:(?:25[0-5]|2[0-4]\\d|1\\d\\d|[1-9]?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1\\d\\d|[1-9]?\\d)\\b`,
    flags: "g",
    text: "节点列表：10.0.0.1、192.168.1.254、27.196.51.69，非法 999.1.2.3",
    replace: "[IP:$&]"
  },
  url: {
    pattern: `https?:\\/\\/[\\w.-]+(?::\\d+)?(?:\\/[\\w./?%&=#-]*)?`,
    flags: "gi",
    text: "访问 https://api.example.com:8443/v1/users?active=true 或 http://127.0.0.1:8080/health",
    replace: "<$&>"
  },
  date: {
    pattern: `(?<year>\\d{4})-(?<month>0[1-9]|1[0-2])-(?<day>0[1-9]|[12]\\d|3[01])(?:\\s+(?<time>\\d{2}:\\d{2}:\\d{2}))?`,
    flags: "g",
    text: "创建时间 2026-12-16 12:30:00，截止日期 2026-12-31，非法 2026-13-40",
    replace: "$<year>/$<month>/$<day>"
  },
  chinese: {
    pattern: `[\\u4e00-\\u9fa5]+`,
    flags: "g",
    text: "CodeTools 是一款纯 Go + Wails 开发者桌面工具箱 v1.0",
    replace: "【$&】"
  },
  idcard: {
    pattern: `\\b[1-9]\\d{5}(?:19|20)\\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\\d|3[01])\\d{3}[\\dXx]\\b`,
    flags: "g",
    text: "样例证件：11010519900101123X，测试 430102200012310025",
    replace: "******"
  },
  uuid: {
    pattern: `\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-7][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b`,
    flags: "gi",
    text: "traceId=0fe5f319-c522-4451-adea-1ddfe2981634, span=a7519fcb-dab7-4a0b-92a3-92d6a4db71e7",
    replace: "<UUID>"
  },
  kv: {
    pattern: `([a-zA-Z_][\\w.-]*)\\s*=\\s*([^\\s,;]+)`,
    flags: "g",
    text: "host=127.0.0.1, port=3306; env=prod, app.name=CodeTools",
    replace: '"$1": "$2"'
  }
};

function setRegexError(msg) {
  const banner = $("regex-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function getRegexFlags() {
  let f = "";
  document.querySelectorAll("#regexFlags input[type='checkbox']").forEach((cb) => {
    if (cb.checked) f += cb.value;
  });
  return f;
}

function setRegexFlags(flagsStr) {
  document.querySelectorAll("#regexFlags input[type='checkbox']").forEach((cb) => {
    cb.checked = flagsStr.includes(cb.value);
  });
}

function switchRegexRightView(view) {
  regexRightView = view;
  document.querySelectorAll("#regexRightTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === view);
  });
  $("regex-view-matches").classList.toggle("hidden", view !== "matches");
  $("regex-view-replace").classList.toggle("hidden", view !== "replace");
}

// 解析 JS 正则中每个捕获组索引对应的命名组名（避免按值相等猜测错绑）
function extractJSGroupNames(pattern) {
  const names = [];
  let inClass = false;
  for (let i = 0; i < pattern.length; i++) {
    const ch = pattern[i];
    if (ch === "\\") {
      i++;
      continue;
    }
    if (ch === "[") {
      inClass = true;
      continue;
    }
    if (ch === "]") {
      inClass = false;
      continue;
    }
    if (inClass || ch !== "(") continue;
    if (pattern[i + 1] === "?") {
      // 命名捕获组 (?<name>...)，排除后行断言 (?<=...) 和 (?<!...)
      if (pattern[i + 2] === "<" && pattern[i + 3] !== "=" && pattern[i + 3] !== "!") {
        const end = pattern.indexOf(">", i + 3);
        if (end > i + 3) {
          names.push(pattern.slice(i + 3, end));
        }
      }
      // 其余 (?...) 均为非捕获组/断言，跳过
      continue;
    }
    names.push("");
  }
  return names;
}

function runRegexInJS(pattern, flags, text, replacement) {
  const re = new RegExp(pattern, flags);
  const groupNames = extractJSGroupNames(pattern);
  const matches = [];
  let truncated = false;
  if (flags.includes("g")) {
    let m;
    while ((m = re.exec(text)) !== null) {
      if (matches.length >= 2000) {
        truncated = true;
        break;
      }
      matches.push(buildJSMatchItem(matches.length + 1, m, groupNames));
      if (m[0].length === 0) {
        const cp = text.codePointAt(re.lastIndex);
        re.lastIndex += cp !== undefined && cp > 0xffff ? 2 : 1;
      }
    }
  } else {
    const m = re.exec(text);
    if (m) {
      matches.push(buildJSMatchItem(1, m, groupNames));
    }
  }
  const replaceRe = new RegExp(pattern, flags);
  const replaced = text.replace(replaceRe, replacement);
  return {
    engine: "js",
    matchCount: matches.length,
    truncated,
    matches,
    replaced
  };
}

function buildJSMatchItem(index, m, groupNames) {
  const groups = [];
  for (let i = 1; i < m.length; i++) {
    const val = m[i];
    groups.push({
      index: i,
      name: groupNames[i - 1] || "",
      value: val === undefined ? "" : val,
      start: val === undefined ? -1 : 0,
      end: val === undefined ? -1 : 0
    });
  }
  return {
    index,
    value: m[0],
    start: m.index,
    end: m.index + m[0].length,
    groups
  };
}

function renderRegexOutput(text, data) {
  lastRegexResult = data;
  const badge = $("regex-match-badge");
  const hlView = $("regex-highlight-view");
  const matchList = $("regex-view-matches");

  if (!data) {
    badge.textContent = "0 处匹配";
    hlView.innerHTML = `<span class="json-placeholder">暂无高亮结果</span>`;
    matchList.innerHTML = `<div class="json-placeholder">暂无匹配结果</div>`;
    $("regex-replace-out").value = "";
    return;
  }

  const matches = data.matches || [];
  badge.textContent = data.truncated ? `${data.matchCount}+ 处匹配（已截断）` : `${data.matchCount} 处匹配`;
  $("regex-replace-out").value = data.replaced ?? text;

  // 高亮文本渲染
  if (!text) {
    hlView.innerHTML = `<span class="json-placeholder">测试文本为空</span>`;
  } else if (matches.length === 0) {
    hlView.innerHTML = escapeHTML(text);
  } else {
    let html = "";
    let cursor = 0;
    matches.forEach((m, idx) => {
      if (m.start > cursor) {
        html += escapeHTML(text.slice(cursor, m.start));
      }
      if (m.end > m.start) {
        const cls = idx % 2 === 0 ? "rx-hl-0" : "rx-hl-1";
        html += `<mark class="${cls}" title="匹配 #${m.index} [${m.start}, ${m.end})">${escapeHTML(text.slice(m.start, m.end))}</mark>`;
        cursor = m.end;
      }
    });
    if (cursor < text.length) {
      html += escapeHTML(text.slice(cursor));
    }
    hlView.innerHTML = html;
  }

  // 匹配与捕获组卡片渲染（移除内联 onclick，改用事件委托防 XSS 并修复复制）
  if (matches.length === 0) {
    matchList.innerHTML = `<div class="json-placeholder">未找到匹配项</div>`;
  } else {
    matchList.innerHTML = matches
      .map((m, idx) => {
        let groupsHtml = "";
        if (m.groups && m.groups.length > 0) {
          const rows = m.groups
            .map((g) => {
              const tag = g.name ? `$${g.index} (${escapeHTML(g.name)})` : `$${g.index}`;
              const valText = g.start === -1 ? "<i>未匹配</i>" : escapeHTML(g.value);
              return `<div class="rx-group-row"><span class="rx-group-tag mono">${tag}</span><span class="mono">${valText}</span></div>`;
            })
            .join("");
          groupsHtml = `<div class="rx-groups">${rows}</div>`;
        }
        return `<div class="rx-match-card">
          <div class="rx-match-head">
            <span>匹配 #${m.index} · 位置 [${m.start}, ${m.end}) · 长度 ${m.end - m.start}</span>
            <button type="button" class="mini-btn" data-rx-copy="${idx}">复制</button>
          </div>
          <div class="rx-match-val mono">${escapeHTML(m.value === "" ? "(空串匹配)" : m.value)}</div>
          ${groupsHtml}
        </div>`;
      })
      .join("");
  }
}

async function runRegexTest(silent = false) {
  const pattern = $("regex-pattern").value;
  const flags = getRegexFlags();
  const engine = $("regex-engine").value;
  const text = $("regex-text").value;
  const replacement = $("regex-replace-tpl").value;

  if (!pattern) {
    setRegexError("");
    renderRegexOutput(text, null);
    if (!silent) showToast("请输入正则表达式", "info");
    return;
  }

  if (engine === "js") {
    const t0 = performance.now();
    try {
      const data = runRegexInJS(pattern, flags, text, replacement);
      const ms = (performance.now() - t0).toFixed(1);
      setRegexError("");
      renderRegexOutput(text, data);
      if (!silent) showToast(`匹配完成：共 ${data.matchCount} 处 (${ms} ms)`, "success");
    } catch (err) {
      setRegexError(`正则表达式语法错误（JS）：${err.message || err}`);
      renderRegexOutput(text, null);
      if (!silent) showToast("正则表达式语法错误", "error");
    }
    return;
  }

  const { res, ms } = await callGo("TestRegex", pattern, flags, text, replacement);
  if (!res.ok || !res.data) {
    setRegexError(res.message || "正则执行失败");
    renderRegexOutput(text, null);
    if (!silent) showToast(res.message || "正则执行失败", "error");
    return;
  }
  setRegexError("");
  renderRegexOutput(text, res.data);
  if (!silent) showToast(`Go RE2 匹配完成：共 ${res.data.matchCount} 处 (${ms} ms)`, "success");
}

function scheduleRegexTest() {
  clearTimeout(regexDebounceTimer);
  regexDebounceTimer = setTimeout(() => runRegexTest(true), 120);
}

function applyRegexPreset(key) {
  const p = REGEX_PRESETS[key];
  if (!p) return;
  $("regex-pattern").value = p.pattern;
  setRegexFlags(p.flags);
  // phone/email/date/chinese 模板包含 JS 专属语法（前后瞻、(?<name>)、\uXXXX），自动切回 JS 引擎
  if (["phone", "email", "date", "chinese"].includes(key) && $("regex-engine").value === "go") {
    $("regex-engine").value = "js";
  }
  setFieldValue("regex-text", p.text);
  $("regex-replace-tpl").value = p.replace || "";
  runRegexTest(false);
}

function fillRegexSample() {
  applyRegexPreset("date");
}

function clearRegexTool() {
  $("regex-pattern").value = "";
  setFieldValue("regex-text", "");
  $("regex-replace-tpl").value = "";
  setRegexError("");
  renderRegexOutput("", null);
}

function copyRegexResult() {
  if (regexRightView === "replace") {
    const out = $("regex-replace-out").value;
    if (!out) {
      showToast("暂无替换结果", "info");
      return;
    }
    copyText(out, "已复制替换结果");
    return;
  }
  if (!lastRegexResult || !lastRegexResult.matches || lastRegexResult.matches.length === 0) {
    showToast("暂无匹配结果可复制", "info");
    return;
  }
  copyText(lastRegexResult.matches.map((m) => m.value).join("\n"), "已复制全部匹配项");
}

function initRegexTool() {
  document.querySelectorAll("#regexRightTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchRegexRightView(btn.dataset.view));
  });
  ["regex-pattern", "regex-text", "regex-replace-tpl"].forEach((id) => {
    $(id).addEventListener("input", scheduleRegexTest);
  });
  $("regex-engine").addEventListener("change", () => runRegexTest(true));
  document.querySelectorAll("#regexFlags input[type='checkbox']").forEach((cb) => {
    cb.addEventListener("change", () => runRegexTest(true));
  });
  $("regex-view-matches").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-rx-copy]");
    if (!btn || !lastRegexResult?.matches) return;
    const item = lastRegexResult.matches[Number(btn.dataset.rxCopy)];
    if (item) copyText(item.value, "已复制匹配项");
  });
}

// ==================== 命名风格转换 ====================

let caseDebounceTimer = null;
let lastCaseItems = [];

function setCaseError(msg) {
  const banner = $("case-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

async function runCaseConvert(silent = false) {
  const input = $("case-in").value;
  const grid = $("case-results-grid");
  if (!input.trim()) {
    setCaseError("");
    lastCaseItems = [];
    grid.innerHTML = `<div class="json-placeholder">输入内容后实时转换</div>`;
    if (!silent) showToast("请输入需要转换的变量名或文本", "info");
    return;
  }

  const { res, ms } = await callGo("ConvertCase", input);
  if (!res.ok || !res.data) {
    setCaseError(res.message || "转换失败");
    lastCaseItems = [];
    if (!silent) showToast(res.message || "转换失败", "error");
    return;
  }

  setCaseError("");
  const items = res.data.items || [];
  lastCaseItems = items;
  grid.innerHTML = items
    .map((it, idx) => `<div class="case-card">
      <div class="case-card-head">
        <span class="case-card-title">${escapeHTML(it.label)}</span>
        <button type="button" class="mini-btn accent" data-case-copy="${idx}">复制</button>
      </div>
      <div class="case-card-val mono">${escapeHTML(it.value)}</div>
    </div>`)
    .join("");
  if (!silent) showToast(`已转换 ${res.data.lineCount} 行 (${ms} ms)`, "success");
}

function fillCaseSample() {
  setFieldValue("case-in", "user_order_id\nXMLHttpRequest\nspring.datasource.max-pool-size\nGetHTTP2ResponseBody");
  runCaseConvert(false);
}

function clearCaseConv() {
  setFieldValue("case-in", "");
  setCaseError("");
  lastCaseItems = [];
  $("case-results-grid").innerHTML = `<div class="json-placeholder">输入内容后实时转换</div>`;
}

function initCaseConvTool() {
  $("case-in").addEventListener("input", () => {
    clearTimeout(caseDebounceTimer);
    caseDebounceTimer = setTimeout(() => runCaseConvert(true), 140);
  });
  $("case-results-grid").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-case-copy]");
    if (!btn) return;
    const item = lastCaseItems[Number(btn.dataset.caseCopy)];
    if (item) copyText(item.value, `已复制 ${item.label}`);
  });
}

// ==================== MyBatis 日志 SQL 还原 ====================

let mbViewMode = "highlight";
let lastMyBatisOutput = "";

function setMyBatisError(msg) {
  const banner = $("mb-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function setMyBatisWarning(msg) {
  const banner = $("mb-warn-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = `⚠ 提示：${msg}`;
    banner.classList.remove("hidden");
  }
}

function switchMyBatisView(view) {
  mbViewMode = view;
  document.querySelectorAll("#mbViewTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === view);
  });
  $("mb-view-highlight").classList.toggle("hidden", view !== "highlight");
  $("mb-view-raw").classList.toggle("hidden", view !== "raw");
}

async function runMyBatisRestore() {
  const input = $("mb-in").value;
  const formatOutput = $("mb-format").checked;
  const kwCase = $("mb-kw-case").value;
  const indent = $("mb-indent").value;

  const { res, ms } = await callGo("RestoreMyBatisSQL", input, formatOutput, kwCase, indent);
  if (!res.ok || !res.data) {
    setMyBatisError(res.message || "MyBatis 日志还原失败");
    setMyBatisWarning("");
    showToast(res.message || "还原失败", "error");
    return;
  }

  setMyBatisError("");
  setMyBatisWarning(res.data.warning || "");
  lastMyBatisOutput = res.data.output || "";
  $("mb-view-raw").value = lastMyBatisOutput;
  $("mb-out-stat").textContent = `${res.data.lines} 行 / ${res.data.bytes} 字节`;
  const badge = $("mb-count-badge");
  badge.textContent = `共 ${res.data.count} 条 SQL`;
  badge.classList.remove("hidden");
  renderSQLHighlight("mb-view-highlight", lastMyBatisOutput, "点击「还原 SQL」或按 Ctrl + Enter");
  showToast(`已还原 ${res.data.count} 条 SQL (${ms} ms)`, "success");
}

function copyMyBatisOutput() {
  if (!lastMyBatisOutput) {
    showToast("暂无可复制的 SQL", "info");
    return;
  }
  copyText(lastMyBatisOutput, "已复制还原后的 SQL");
}

function sendMyBatisToSQLFmt() {
  if (!lastMyBatisOutput) {
    showToast("请先还原 SQL", "info");
    return;
  }
  setFieldValue("sql-in", lastMyBatisOutput);
  switchTab("sqlfmt");
  runSQLFormat();
}

function fillMyBatisSample() {
  setFieldValue(
    "mb-in",
    `2026-12-16 10:20:30.123 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - ==>  Preparing: SELECT u.id, u.user_name, u.status, u.ext_json FROM sys_user u WHERE u.tenant_id = ? AND u.user_name LIKE ? AND u.create_time >= ? AND u.deleted_by IS ? AND u.ext_json = ? ORDER BY u.id DESC LIMIT ?\n2026-12-16 10:20:30.124 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - ==> Parameters: 1001(Long), %O'Brien%(String), 2026-12-01 00:00:00(Timestamp), null, {"role": "admin", "tags": ["a,b", "c(1)"]}(String), 20(Integer)\n2026-12-16 10:20:30.130 DEBUG [http-nio-8080-exec-1] c.e.m.UserMapper.selectList - <==      Total: 3`
  );
  runMyBatisRestore();
}

function clearMyBatis() {
  setFieldValue("mb-in", "");
  lastMyBatisOutput = "";
  $("mb-view-raw").value = "";
  $("mb-out-stat").textContent = "0 行 / 0 字节";
  $("mb-count-badge").classList.add("hidden");
  setMyBatisError("");
  setMyBatisWarning("");
  renderSQLHighlight("mb-view-highlight", "", "点击「还原 SQL」或按 Ctrl + Enter");
}

function initMyBatisTool() {
  document.querySelectorAll("#mbViewTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchMyBatisView(btn.dataset.view));
  });
  ["mb-format", "mb-kw-case", "mb-indent"].forEach((id) => {
    $(id).addEventListener("change", () => {
      if ($("mb-in").value.trim()) runMyBatisRestore();
    });
  });
}

// ==================== SQL 格式化与压缩 ====================

let sqlViewMode = "highlight";
let lastSQLOutput = "";

function setSQLError(msg) {
  const banner = $("sql-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function switchSQLView(view) {
  sqlViewMode = view;
  document.querySelectorAll("#sqlViewTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === view);
  });
  $("sql-view-highlight").classList.toggle("hidden", view !== "highlight");
  $("sql-view-raw").classList.toggle("hidden", view !== "raw");
}

function applySQLResult(res, ms, label) {
  if (!res.ok || !res.data) {
    setSQLError(res.message || `${label}失败`);
    showToast(res.message || `${label}失败`, "error");
    return;
  }
  setSQLError("");
  lastSQLOutput = res.data.output || "";
  $("sql-view-raw").value = lastSQLOutput;
  $("sql-out-stat").textContent = `${res.data.lines} 行 / ${res.data.bytes} 字节`;
  renderSQLHighlight("sql-view-highlight", lastSQLOutput, "点击「美化」或「压缩」查看结果");
  showToast(`${label}完成 (${ms} ms)`, "success");
}

async function runSQLFormat() {
  const { res, ms } = await callGo("FormatSQL", $("sql-in").value, $("sql-indent").value, $("sql-kw-case").value);
  applySQLResult(res, ms, "SQL 美化");
}

async function runSQLCompress() {
  const { res, ms } = await callGo("CompressSQL", $("sql-in").value, $("sql-remove-comments").checked);
  applySQLResult(res, ms, "SQL 压缩");
}

function copySQLOutput() {
  if (!lastSQLOutput) {
    showToast("暂无可复制的 SQL", "info");
    return;
  }
  copyText(lastSQLOutput, "已复制 SQL");
}

function applySQLOutputToInput() {
  if (!lastSQLOutput) {
    showToast("暂无可回填的结果", "info");
    return;
  }
  setFieldValue("sql-in", lastSQLOutput);
  showToast("已回填到输入框", "info");
}

function fillSQLSample() {
  setFieldValue(
    "sql-in",
    `select o.id, o.order_no, u.user_name, sum(i.amount) as total_amount from t_order o left join sys_user u on o.user_id = u.id inner join t_order_item i on i.order_id = o.id where o.status in (1, 2, 3) and o.create_time between '2026-11-01 00:00:00' and '2026-12-16 23:59:59' and o.user_id in (select id from sys_user where del_flag = 0) -- 仅有效订单\ngroup by o.id, o.order_no, u.user_name having sum(i.amount) > 100 order by total_amount desc limit 50;`
  );
  runSQLFormat();
}

function clearSQLPanel() {
  setFieldValue("sql-in", "");
  lastSQLOutput = "";
  $("sql-view-raw").value = "";
  $("sql-out-stat").textContent = "0 行 / 0 字节";
  setSQLError("");
  renderSQLHighlight("sql-view-highlight", "", "点击「美化」或「压缩」查看结果");
}

function initSQLFmtTool() {
  document.querySelectorAll("#sqlViewTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchSQLView(btn.dataset.view));
  });
  ["sql-kw-case", "sql-indent"].forEach((id) => {
    $(id).addEventListener("change", () => {
      if ($("sql-in").value.trim()) runSQLFormat();
    });
  });
}

// ==================== 进制与字节单位换算 ====================

let unitCurrentMode = "radix";
let unitDebounceTimer = null;
let lastRadixItems = [];
let lastByteItems = [];

function setUnitError(msg) {
  const banner = $("unit-error-banner");
  if (!msg) {
    banner.textContent = "";
    banner.classList.add("hidden");
  } else {
    banner.textContent = msg;
    banner.classList.remove("hidden");
  }
}

function switchUnitMode(mode) {
  unitCurrentMode = mode;
  document.querySelectorAll("#unitModeTabs .json-vtab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.mode === mode);
  });
  $("unit-mode-radix").classList.toggle("hidden", mode !== "radix");
  $("unit-mode-bytes").classList.toggle("hidden", mode !== "bytes");
  setUnitError("");
}

function runUnitConvPrimary() {
  if (unitCurrentMode === "radix") {
    runRadixConvert(false);
  } else {
    runByteConvert(false);
  }
}

async function runRadixConvert(silent = false) {
  const val = $("radix-in").value;
  const fromBase = parseInt($("radix-base").value, 10) || 10;
  const container = $("radix-result-table");
  const metaBar = $("radix-meta-bar");

  if (!val.trim()) {
    setUnitError("");
    metaBar.classList.add("hidden");
    lastRadixItems = [];
    container.innerHTML = `<div class="json-placeholder">输入整数后实时换算</div>`;
    if (!silent) showToast("请输入待换算的数值", "info");
    return;
  }

  const { res, ms } = await callGo("ConvertRadix", val, fromBase);
  if (!res.ok || !res.data) {
    setUnitError(res.message || "进制换算失败");
    metaBar.classList.add("hidden");
    lastRadixItems = [];
    if (!silent) showToast(res.message || "进制换算失败", "error");
    return;
  }

  setUnitError("");
  const d = res.data;
  $("radix-bit-pill").textContent = `${d.bitLength} bit`;
  $("radix-byte-pill").textContent = `${d.byteLength} Byte`;
  metaBar.classList.remove("hidden");

  lastRadixItems = d.items || [];
  container.innerHTML = lastRadixItems
    .map((it, idx) => {
      const sub = it.grouped && it.grouped !== it.value ? `<span class="unit-row-sub mono">分组：${escapeHTML(it.grouped)}</span>` : "";
      return `<div class="unit-row-card">
        <span class="unit-row-label">${escapeHTML(it.label)}</span>
        <div class="unit-row-values">
          <span class="unit-row-main mono">${escapeHTML(it.value)}</span>
          ${sub}
        </div>
        <button type="button" class="mini-btn accent" data-radix-copy="${idx}">复制</button>
      </div>`;
    })
    .join("");
  if (!silent) showToast(`进制换算完成 (${ms} ms)`, "success");
}

async function runByteConvert(silent = false) {
  const val = $("byte-in").value;
  const unit = $("byte-unit").value;
  const container = $("byte-result-groups");
  const summary = $("byte-summary-cards");

  if (!val.trim()) {
    setUnitError("");
    summary.classList.add("hidden");
    lastByteItems = [];
    container.innerHTML = `<div class="json-placeholder">输入数值后实时换算</div>`;
    if (!silent) showToast("请输入待换算的数值", "info");
    return;
  }

  const { res, ms } = await callGo("ConvertBytes", val, unit);
  if (!res.ok || !res.data) {
    setUnitError(res.message || "单位换算失败");
    summary.classList.add("hidden");
    lastByteItems = [];
    if (!silent) showToast(res.message || "单位换算失败", "error");
    return;
  }

  setUnitError("");
  const d = res.data;
  $("byte-human-iec").textContent = d.humanIEC;
  $("byte-human-si").textContent = d.humanSI;
  $("byte-total-bytes").textContent = `${d.totalBytes} B`;
  summary.classList.remove("hidden");

  lastByteItems = d.items || [];
  const groups = [
    { key: "iec", title: "IEC 二进制 (1024)" },
    { key: "si", title: "SI 十进制 (1000)" },
    { key: "bit", title: "比特 / 带宽 (bit)" }
  ];

  container.innerHTML = groups
    .map((g) => {
      const rows = lastByteItems
        .map((it, idx) => ({ it, idx }))
        .filter(({ it }) => it.group === g.key)
        .map(({ it, idx }) => {
          const isActive = it.unit === d.inputUnit ? "active-unit" : "";
          return `<div class="byte-group-row ${isActive}">
            <span class="byte-unit-name">${escapeHTML(it.unit)}</span>
            <span class="byte-unit-val mono" title="${escapeHTML(it.label)}">${escapeHTML(it.value)}</span>
            <button type="button" class="mini-btn" data-byte-copy="${idx}">复制</button>
          </div>`;
        })
        .join("");
      return `<div class="byte-group-card"><div class="byte-group-title">${g.title}</div>${rows}</div>`;
    })
    .join("");
  if (!silent) showToast(`字节单位换算完成 (${ms} ms)`, "success");
}

function fillUnitSample() {
  if (unitCurrentMode === "radix") {
    $("radix-base").value = "10";
    $("radix-in").value = "1868482910384729184";
    runRadixConvert(false);
  } else {
    $("byte-unit").value = "B";
    $("byte-in").value = "51539607552";
    runByteConvert(false);
  }
}

function clearUnitConv() {
  setUnitError("");
  if (unitCurrentMode === "radix") {
    $("radix-in").value = "";
    runRadixConvert(true);
  } else {
    $("byte-in").value = "";
    runByteConvert(true);
  }
}

function initUnitConvTool() {
  document.querySelectorAll("#unitModeTabs .json-vtab").forEach((btn) => {
    btn.addEventListener("click", () => switchUnitMode(btn.dataset.mode));
  });
  $("radix-in").addEventListener("input", () => {
    clearTimeout(unitDebounceTimer);
    unitDebounceTimer = setTimeout(() => runRadixConvert(true), 120);
  });
  $("radix-base").addEventListener("change", () => runRadixConvert(true));
  $("byte-in").addEventListener("input", () => {
    clearTimeout(unitDebounceTimer);
    unitDebounceTimer = setTimeout(() => runByteConvert(true), 120);
  });
  $("byte-unit").addEventListener("change", () => runByteConvert(true));
  $("radix-result-table").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-radix-copy]");
    if (!btn) return;
    const item = lastRadixItems[Number(btn.dataset.radixCopy)];
    if (item) copyText(item.value, `已复制 ${item.label}`);
  });
  $("byte-result-groups").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-byte-copy]");
    if (!btn) return;
    const item = lastByteItems[Number(btn.dataset.byteCopy)];
    if (item) copyText(item.value, `已复制 ${item.unit}`);
  });
}

function initNavSearch() {
  const input = $("navSearch");
  if (!input) return;
  input.addEventListener("input", () => {
    const q = input.value.trim().toLowerCase();
    document.querySelectorAll("#navMenu .nav-group").forEach((group) => {
      const groupLabel = (group.querySelector(".nav-group-label")?.textContent || "").toLowerCase();
      let visibleCount = 0;
      group.querySelectorAll(".nav-item").forEach((btn) => {
        const tab = (btn.dataset.tab || "").toLowerCase();
        const text = (btn.textContent || "").toLowerCase();
        const meta = TAB_META[tab];
        const hay = `${tab} ${text} ${groupLabel} ${meta?.title || ""} ${meta?.desc || ""} ${meta?.keywords || ""}`.toLowerCase();
        const show = !q || hay.includes(q);
        btn.classList.toggle("hidden", !show);
        if (show) visibleCount++;
      });
      group.classList.toggle("hidden", visibleCount === 0);
    });
  });
}

function initSymmetricModeSync() {
  const bind = (modeId, ivId) => {
    const modeEl = $(modeId);
    const ivEl = $(ivId);
    if (!modeEl || !ivEl) return;
    const sync = () => {
      const isECB = modeEl.value === "ECB";
      ivEl.disabled = isECB;
      ivEl.placeholder = isECB ? "ECB 模式无需 IV" : "16 字节 IV";
    };
    modeEl.addEventListener("change", sync);
    sync();
  };
  bind("sm4-mode", "sm4-iv");
  bind("aes-mode", "aes-iv");
}

// ==================== 初始化 ====================

document.addEventListener("DOMContentLoaded", () => {
  // 主题恢复
  const savedTheme = localStorage.getItem("decode-tool-theme") || "dark";
  applyTheme(savedTheme);
  $("themeToggle").addEventListener("click", () => {
    const next = document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
    applyTheme(next);
  });

  // 导航切换
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.tab));
  });

  // 实时字数/字节数统计
  document.querySelectorAll("[data-counter]").forEach((badge) => {
    const id = badge.dataset.counter;
    const el = $(id);
    if (el) {
      el.addEventListener("input", () => updateCounter(id));
      updateCounter(id);
    }
  });

  // Ctrl+Enter 触发当前面板主按钮（模态框打开时不穿透触发后台操作）
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      const modalOpen =
        !$("presetModal").classList.contains("hidden") ||
        !$("importModal").classList.contains("hidden");
      if (modalOpen) return;
      const btn = document.querySelector(`#panel-${currentTab} [data-primary]`);
      if (btn) {
        e.preventDefault();
        btn.click();
      }
    }
    if (e.key === "Escape") {
      closePresetModal();
      closeImportModal();
    }
  });

  // 加载本地预设与初始化各类开发工具
  loadPresets();
  initNavSearch();
  initSymmetricModeSync();
  initTimestampTool();
  initCronTool();
  initJSONTool();
  initJSONDiffTool();
  initConfigConvTool();
  initRegexTool();
  initCaseConvTool();
  initMyBatisTool();
  initSQLFmtTool();
  initUnitConvTool();
});
