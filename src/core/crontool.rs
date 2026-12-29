use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// 单个 Cron 字段的中文释义。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldBreakdown {
    pub label: String,
    pub raw: String,
    pub meaning: String,
}

/// 一次未来执行时间。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextRunItem {
    pub index: usize,
    pub time: String,
    pub weekday: String,
    pub relative: String,
}

/// Cron 表达式的完整解析结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
    pub expression: String,
    pub format: String,
    pub summary: String,
    pub fields: Vec<FieldBreakdown>,
    pub next_runs: Vec<NextRunItem>,
}

const WEEKDAY_CN: [&str; 7] = [
    "星期日",
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
];
const WEEKDAY_SHORT_CN: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

#[derive(Debug, Clone)]
struct FieldMatcher {
    raw: String,
    any: bool,
    question: bool,
    values: BTreeSet<i32>,
    last_day: bool,
    last_weekday: bool,
    last_offset: i32,
    nearest_wd: i32,
    last_dow: i32, // -1 表示未启用，0..6 表示周日..周六
    nth_dow: i32,  // -1 表示未启用
    nth_order: i32,
}

impl FieldMatcher {
    fn new(raw: &str) -> Self {
        Self {
            raw: raw.to_string(),
            any: false,
            question: false,
            values: BTreeSet::new(),
            last_day: false,
            last_weekday: false,
            last_offset: 0,
            nearest_wd: 0,
            last_dow: -1,
            nth_dow: -1,
            nth_order: 0,
        }
    }

    fn has(&self, v: i32) -> bool {
        if self.any || self.question {
            return true;
        }
        self.values.contains(&v)
    }

    fn single_fixed(&self) -> Option<i32> {
        if !self.any && !self.question && self.values.len() == 1 {
            self.values.iter().next().copied()
        } else {
            None
        }
    }
}

struct ParsedCron {
    has_seconds: bool,
    has_year: bool,
    quartz_dow: bool,
    sec: FieldMatcher,
    min: FieldMatcher,
    hour: FieldMatcher,
    dom: FieldMatcher,
    month: FieldMatcher,
    dow: FieldMatcher,
    year: Option<FieldMatcher>,
}

/// 解析 Cron 表达式，返回中文释义、字段拆解和接下来 count 次执行时间。
/// dow_mode: "standard" (0/7=周日, 1=周一..6=周六) | "quartz" (1=周日, 2=周一..7=周六)
pub fn parse_and_preview(expr: &str, dow_mode: &str, count: usize) -> Result<ParseResult, String> {
    parse_and_preview_from(expr, dow_mode, count, Local::now().naive_local())
}

/// 从指定基准时间 `now` 开始解析与计算未来执行时间。
pub fn parse_and_preview_from(
    expr: &str,
    dow_mode: &str,
    count: usize,
    now: NaiveDateTime,
) -> Result<ParseResult, String> {
    let count = if count == 0 {
        5
    } else if count > 20 {
        20
    } else {
        count
    };

    let raw = expr.trim();
    if raw.is_empty() {
        return Err("Cron 表达式不能为空".to_string());
    }
    let expanded = expand_macro(raw);
    let parts: Vec<&str> = expanded.split_whitespace().collect();
    let quartz_dow = dow_mode.trim().eq_ignore_ascii_case("quartz");

    let (format_label, has_seconds, has_year, sec_str, min_str, hour_str, dom_str, month_str, dow_str, year_str) =
        match parts.len() {
            5 => (
                "5 位标准 Cron（分 时 日 月 周）",
                false,
                false,
                "0",
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                parts[4],
                "",
            ),
            6 => (
                "6 位 Cron（秒 分 时 日 月 周）",
                true,
                false,
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                parts[4],
                parts[5],
                "",
            ),
            7 => (
                "7 位 Quartz Cron（秒 分 时 日 月 周 年）",
                true,
                true,
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                parts[4],
                parts[5],
                parts[6],
            ),
            n => {
                return Err(format!("Cron 字段数量应为 5、6 或 7 位，当前为 {n} 位"));
            }
        };

    let sec = parse_numeric_field(sec_str, 0, 59, false, false)
        .map_err(|e| format!("秒字段「{sec_str}」不合法: {e}"))?;
    let min = parse_numeric_field(min_str, 0, 59, false, false)
        .map_err(|e| format!("分字段「{min_str}」不合法: {e}"))?;
    let hour = parse_numeric_field(hour_str, 0, 23, false, false)
        .map_err(|e| format!("时字段「{hour_str}」不合法: {e}"))?;
    let dom = parse_dom_field(dom_str).map_err(|e| format!("日字段「{dom_str}」不合法: {e}"))?;
    let month = parse_numeric_field(month_str, 1, 12, false, true)
        .map_err(|e| format!("月字段「{month_str}」不合法: {e}"))?;
    let dow = parse_dow_field(dow_str, quartz_dow)
        .map_err(|e| format!("周字段「{dow_str}」不合法: {e}"))?;
    let year = if has_year {
        Some(
            parse_numeric_field(year_str, 1970, 2099, false, false)
                .map_err(|e| format!("年字段「{year_str}」不合法: {e}"))?,
        )
    } else {
        None
    };

    let pc = ParsedCron {
        has_seconds,
        has_year,
        quartz_dow,
        sec,
        min,
        hour,
        dom,
        month,
        dow,
        year,
    };

    let fields = build_field_breakdowns(
        &pc, sec_str, min_str, hour_str, dom_str, month_str, dow_str, year_str,
    );
    let summary = build_chinese_summary(
        &pc, sec_str, min_str, hour_str, dom_str, month_str, dow_str, year_str,
    );
    let next_times = compute_next_runs(&pc, now, count);

    let next_runs = next_times
        .into_iter()
        .enumerate()
        .map(|(i, nt)| {
            let wd_idx = nt.weekday().num_days_from_sunday() as usize;
            let diff = nt.signed_duration_since(now);
            NextRunItem {
                index: i + 1,
                time: nt.format("%Y-%m-%d %H:%M:%S").to_string(),
                weekday: WEEKDAY_CN[wd_idx].to_string(),
                relative: format_relative_duration(diff),
            }
        })
        .collect();

    Ok(ParseResult {
        expression: raw.to_string(),
        format: format_label.to_string(),
        summary,
        fields,
        next_runs,
    })
}

pub fn parse_and_preview_utc_from<Tz: TimeZone>(
    expr: &str,
    dow_mode: &str,
    count: usize,
    now: DateTime<Tz>,
) -> Result<ParseResult, String> {
    parse_and_preview_from(expr, dow_mode, count, now.naive_local())
}

fn expand_macro(s: &str) -> &str {
    match s.to_ascii_lowercase().as_str() {
        "@yearly" | "@annually" => "0 0 0 1 1 *",
        "@monthly" => "0 0 0 1 * *",
        "@weekly" => "0 0 0 * * SUN",
        "@daily" | "@midnight" => "0 0 0 * * *",
        "@hourly" => "0 0 * * * *",
        _ => s,
    }
}

fn month_alias(u: &str) -> Option<i32> {
    match u {
        "JAN" => Some(1),
        "FEB" => Some(2),
        "MAR" => Some(3),
        "APR" => Some(4),
        "MAY" => Some(5),
        "JUN" => Some(6),
        "JUL" => Some(7),
        "AUG" => Some(8),
        "SEP" => Some(9),
        "OCT" => Some(10),
        "NOV" => Some(11),
        "DEC" => Some(12),
        _ => None,
    }
}

fn dow_alias(u: &str) -> Option<i32> {
    match u {
        "SUN" => Some(0),
        "MON" => Some(1),
        "TUE" => Some(2),
        "WED" => Some(3),
        "THU" => Some(4),
        "FRI" => Some(5),
        "SAT" => Some(6),
        _ => None,
    }
}

fn parse_token_num(tok: &str, min_v: i32, max_v: i32, use_month_aliases: bool) -> Result<i32, String> {
    let u = tok.trim().to_ascii_uppercase();
    if use_month_aliases && let Some(v) = month_alias(&u) {
        return Ok(v);
    }
    let v: i32 = u.parse().map_err(|_| format!("无效数值 {tok:?}"))?;
    if v < min_v || v > max_v {
        return Err(format!("数值 {v} 超出范围 [{min_v}, {max_v}]"));
    }
    Ok(v)
}

fn parse_numeric_field(
    raw: &str,
    min_v: i32,
    max_v: i32,
    allow_question: bool,
    use_month_aliases: bool,
) -> Result<FieldMatcher, String> {
    let mut m = FieldMatcher::new(raw);
    let s = raw.trim();
    if s == "*" {
        m.any = true;
        return Ok(m);
    }
    if allow_question && s == "?" {
        m.question = true;
        return Ok(m);
    }

    for seg in s.split(',') {
        let seg = seg.trim();
        if seg.is_empty() {
            return Err("包含空项".to_string());
        }
        parse_range_or_step(seg, min_v, max_v, use_month_aliases, &mut m.values)?;
    }
    Ok(m)
}

fn parse_range_or_step(
    seg: &str,
    min_v: i32,
    max_v: i32,
    use_month_aliases: bool,
    out: &mut BTreeSet<i32>,
) -> Result<(), String> {
    let mut step = 1i32;
    let mut range_part = seg;
    let has_slash = seg.contains('/');
    if has_slash {
        let sp: Vec<&str> = seg.split('/').collect();
        if sp.len() != 2 {
            return Err(format!("步长语法错误: {seg:?}"));
        }
        range_part = sp[0].trim();
        let st: i32 = sp[1]
            .trim()
            .parse()
            .map_err(|_| format!("步长必须为正整数: {:?}", sp[1]))?;
        if st <= 0 {
            return Err(format!("步长必须为正整数: {:?}", sp[1]));
        }
        step = st;
    }

    let (start, end) = if range_part == "*" {
        (min_v, max_v)
    } else if range_part.contains('-') {
        let rp: Vec<&str> = range_part.split('-').collect();
        if rp.len() != 2 {
            return Err(format!("范围语法错误: {range_part:?}"));
        }
        let s = parse_token_num(rp[0], min_v, max_v, use_month_aliases)?;
        let e = parse_token_num(rp[1], min_v, max_v, use_month_aliases)?;
        if s > e {
            return Err(format!("起始值 {s} 不能大于结束值 {e}"));
        }
        (s, e)
    } else {
        let s = parse_token_num(range_part, min_v, max_v, use_month_aliases)?;
        let e = if has_slash { max_v } else { s };
        (s, e)
    };

    let mut v = start;
    while v <= end {
        out.insert(v);
        v += step;
    }
    Ok(())
}

fn parse_dom_field(raw: &str) -> Result<FieldMatcher, String> {
    let s = raw.trim().to_ascii_uppercase();
    let mut m = FieldMatcher::new(raw);
    if s == "*" {
        m.any = true;
        return Ok(m);
    }
    if s == "?" {
        m.question = true;
        return Ok(m);
    }
    if s == "L" {
        m.last_day = true;
        return Ok(m);
    }
    if s == "LW" {
        m.last_weekday = true;
        return Ok(m);
    }
    if let Some(rest) = s.strip_prefix("L-") {
        let off: i32 = rest
            .parse()
            .map_err(|_| format!("无效的倒数天数: {raw}"))?;
        if !(1..=30).contains(&off) {
            return Err(format!("无效的倒数天数: {raw}"));
        }
        m.last_day = true;
        m.last_offset = off;
        return Ok(m);
    }
    if let Some(prefix) = s.strip_suffix('W')
        && !prefix.is_empty()
    {
        let day: i32 = prefix
            .parse()
            .map_err(|_| format!("无效的工作日设置: {raw}"))?;
        if !(1..=31).contains(&day) {
            return Err(format!("无效的工作日设置: {raw}"));
        }
        m.nearest_wd = day;
        return Ok(m);
    }
    parse_numeric_field(raw, 1, 31, true, false)
}

fn parse_dow_value(tok: &str, quartz_dow: bool) -> Result<i32, String> {
    let u = tok.trim().to_ascii_uppercase();
    if let Some(v) = dow_alias(&u) {
        return Ok(v);
    }
    let v: i32 = u.parse().map_err(|_| format!("无效星期值 {tok:?}"))?;
    if quartz_dow {
        if !(1..=7).contains(&v) {
            return Err(format!("Quartz 星期值 {v} 超出范围 [1, 7]"));
        }
        return Ok(v - 1);
    }
    if !(0..=7).contains(&v) {
        return Err(format!("星期值 {v} 超出范围 [0, 7]"));
    }
    Ok(if v == 7 { 0 } else { v })
}

fn parse_dow_field(raw: &str, quartz_dow: bool) -> Result<FieldMatcher, String> {
    let s = raw.trim().to_ascii_uppercase();
    let mut m = FieldMatcher::new(raw);
    if s == "*" {
        m.any = true;
        return Ok(m);
    }
    if s == "?" {
        m.question = true;
        return Ok(m);
    }
    if s == "L" {
        m.values.insert(6);
        return Ok(m);
    }
    if let Some(prefix) = s.strip_suffix('L')
        && !prefix.is_empty()
    {
        let v = parse_dow_value(prefix, quartz_dow)?;
        m.last_dow = v;
        return Ok(m);
    }
    if s.contains('#') {
        let sp: Vec<&str> = s.split('#').collect();
        if sp.len() != 2 {
            return Err(format!("第 N 个星期语法错误: {raw}"));
        }
        let dow_val = parse_dow_value(sp[0], quartz_dow)?;
        let nth: i32 = sp[1]
            .trim()
            .parse()
            .map_err(|_| format!("周序号必须在 1-5 之间: {}", sp[1]))?;
        if !(1..=5).contains(&nth) {
            return Err(format!("周序号必须在 1-5 之间: {}", sp[1]));
        }
        m.nth_dow = dow_val;
        m.nth_order = nth;
        return Ok(m);
    }

    for seg in s.split(',') {
        let seg = seg.trim();
        if seg.is_empty() {
            return Err("周字段包含空项".to_string());
        }
        let mut step = 1i32;
        let mut range_part = seg;
        let has_slash = seg.contains('/');
        if has_slash {
            let sp: Vec<&str> = seg.split('/').collect();
            if sp.len() != 2 {
                return Err(format!("步长语法错误: {seg:?}"));
            }
            range_part = sp[0].trim();
            let st: i32 = sp[1]
                .trim()
                .parse()
                .map_err(|_| format!("步长必须为正整数: {:?}", sp[1]))?;
            if st <= 0 {
                return Err(format!("步长必须为正整数: {:?}", sp[1]));
            }
            step = st;
        }

        if range_part == "*" {
            let mut v = 0;
            while v <= 6 {
                m.values.insert(v);
                v += step;
            }
        } else if range_part.contains('-') {
            let rp: Vec<&str> = range_part.split('-').collect();
            if rp.len() != 2 {
                return Err(format!("星期范围语法错误: {range_part:?}"));
            }
            let start = parse_dow_value(rp[0], quartz_dow)?;
            let end = parse_dow_value(rp[1], quartz_dow)?;
            let mut cur = start;
            for i in 0..7 {
                if i % step == 0 {
                    m.values.insert(cur);
                }
                if cur == end {
                    break;
                }
                cur = (cur + 1) % 7;
            }
        } else {
            let start = parse_dow_value(range_part, quartz_dow)?;
            if has_slash {
                let mut v = start;
                while v <= 6 {
                    m.values.insert(v);
                    v += step;
                }
            } else {
                m.values.insert(start);
            }
        }
    }
    Ok(m)
}

// ==================== 未来执行时间计算（跳跃推进） ====================

fn days_in_month(year: i32, month: u32) -> i32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let next_first = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    let last = next_first - Duration::days(1);
    last.day() as i32
}

fn match_dom(m: &FieldMatcher, t: NaiveDateTime) -> bool {
    if m.any || m.question {
        return true;
    }
    let last = days_in_month(t.year(), t.month());
    let day = t.day() as i32;
    if m.last_weekday {
        let mut target = last;
        let cand = NaiveDate::from_ymd_opt(t.year(), t.month(), target as u32).unwrap();
        match cand.weekday() {
            chrono::Weekday::Sat => target = last - 1,
            chrono::Weekday::Sun => target = last - 2,
            _ => {}
        }
        return day == target;
    }
    if m.last_day {
        let target = (last - m.last_offset).max(1);
        return day == target;
    }
    if m.nearest_wd > 0 {
        if m.nearest_wd > last {
            return false;
        }
        let mut target = m.nearest_wd;
        let cand = NaiveDate::from_ymd_opt(t.year(), t.month(), target as u32).unwrap();
        match cand.weekday() {
            chrono::Weekday::Sat => {
                if target == 1 {
                    target = 3;
                } else {
                    target -= 1;
                }
            }
            chrono::Weekday::Sun => {
                if target == last {
                    target = last - 2;
                } else {
                    target += 1;
                }
            }
            _ => {}
        }
        return day == target;
    }
    m.values.contains(&day)
}

fn match_dow(m: &FieldMatcher, t: NaiveDateTime) -> bool {
    if m.any || m.question {
        return true;
    }
    let wd = t.weekday().num_days_from_sunday() as i32;
    if m.last_dow >= 0 {
        if wd != m.last_dow {
            return false;
        }
        let last = days_in_month(t.year(), t.month());
        return (t.day() as i32) + 7 > last;
    }
    if m.nth_dow >= 0 {
        if wd != m.nth_dow {
            return false;
        }
        let order = ((t.day() as i32) - 1) / 7 + 1;
        return order == m.nth_order;
    }
    m.values.contains(&wd)
}

fn match_day(pc: &ParsedCron, t: NaiveDateTime) -> bool {
    let dom_restricted = !pc.dom.any && !pc.dom.question;
    let dow_restricted = !pc.dow.any && !pc.dow.question;
    if dom_restricted && dow_restricted {
        match_dom(&pc.dom, t) || match_dow(&pc.dow, t)
    } else if dom_restricted {
        match_dom(&pc.dom, t)
    } else if dow_restricted {
        match_dow(&pc.dow, t)
    } else {
        true
    }
}

fn compute_next_runs(pc: &ParsedCron, from: NaiveDateTime, count: usize) -> Vec<NaiveDateTime> {
    let base_date = from.date();
    let mut t = base_date
        .and_hms_opt(from.hour(), from.minute(), from.second())
        .unwrap()
        + Duration::seconds(1);
    if !pc.has_seconds && t.second() != 0 {
        t = t.date().and_hms_opt(t.hour(), t.minute(), 0).unwrap() + Duration::minutes(1);
    }

    let mut max_year = from.year() + 100;
    if let Some(ref ym) = pc.year
        && !ym.any
        && let Some(&last_y) = ym.values.iter().next_back()
        && last_y > max_year
    {
        max_year = last_y;
    }

    let mut results = Vec::with_capacity(count);
    const MAX_STEPS: usize = 500_000;
    for _ in 0..MAX_STEPS {
        if results.len() >= count || t.year() > max_year {
            break;
        }
        if let Some(ref ym) = pc.year
            && !ym.has(t.year())
        {
            let Some(nd) = NaiveDate::from_ymd_opt(t.year() + 1, 1, 1) else {
                break;
            };
            t = nd.and_hms_opt(0, 0, 0).unwrap();
            continue;
        }
        if !pc.month.has(t.month() as i32) {
            let (ny, nm) = if t.month() == 12 {
                (t.year() + 1, 1)
            } else {
                (t.year(), t.month() + 1)
            };
            let Some(nd) = NaiveDate::from_ymd_opt(ny, nm, 1) else {
                break;
            };
            t = nd.and_hms_opt(0, 0, 0).unwrap();
            continue;
        }
        if !match_day(pc, t) {
            t = (t.date() + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap();
            continue;
        }
        if !pc.hour.has(t.hour() as i32) {
            let next_h = t.date().and_hms_opt(t.hour(), 0, 0).unwrap() + Duration::hours(1);
            t = next_h;
            continue;
        }
        if !pc.min.has(t.minute() as i32) {
            let next_m = t
                .date()
                .and_hms_opt(t.hour(), t.minute(), 0)
                .unwrap()
                + Duration::minutes(1);
            t = next_m;
            continue;
        }
        if !pc.sec.has(t.second() as i32) {
            t += Duration::seconds(1);
            continue;
        }

        results.push(t);
        if pc.has_seconds {
            t += Duration::seconds(1);
        } else {
            t += Duration::minutes(1);
        }
    }
    results
}

fn format_relative_duration(d: Duration) -> String {
    let total_sec = d.num_seconds();
    if total_sec < 0 {
        return "即将执行".to_string();
    }
    if total_sec < 60 {
        return format!("{total_sec} 秒后");
    }
    let days = total_sec / 86400;
    let hours = (total_sec % 86400) / 3600;
    let mins = (total_sec % 3600) / 60;
    let secs = total_sec % 60;
    if days > 0 {
        if hours > 0 {
            return format!("{days} 天 {hours} 小时后");
        }
        return format!("{days} 天后");
    }
    if hours > 0 {
        if mins > 0 {
            return format!("{hours} 小时 {mins} 分钟后");
        }
        return format!("{hours} 小时后");
    }
    if secs > 0 {
        return format!("{mins} 分 {secs} 秒后");
    }
    format!("{mins} 分钟后")
}

// ==================== 中文自然语言翻译 ====================

fn describe_simple_numeric(raw: &str, unit: &str, suffix: &str) -> String {
    let s = raw.trim();
    if s == "*" {
        return format!("每{unit}");
    }
    if s == "?" {
        return "不指定".to_string();
    }
    if let Some(step) = s.strip_prefix("*/") {
        return format!("每隔 {step} {unit}");
    }
    if !s.contains(',') {
        if let Some((left, right)) = s.split_once('/') {
            if left.contains('-') {
                return format!("在 {left} 范围内每隔 {right} {unit}");
            }
            return format!("从第 {left} {unit}开始，每隔 {right} {unit}");
        }
        if let Some((a, b)) = s.split_once('-') {
            return format!("第 {a} 至 {b} {suffix}");
        }
        return format!("第 {s} {suffix}");
    }
    format!("第 {} {suffix}", s.replace(',', "、"))
}

fn describe_dom(m: &FieldMatcher) -> String {
    let s = m.raw.trim().to_ascii_uppercase();
    if m.any {
        return "每天".to_string();
    }
    if m.question {
        return "不指定".to_string();
    }
    if s == "L" {
        return "每月最后一天".to_string();
    }
    if s == "LW" {
        return "每月最后一个工作日".to_string();
    }
    if m.last_day && m.last_offset > 0 {
        return format!("每月倒数第 {} 天", m.last_offset + 1);
    }
    if m.nearest_wd > 0 {
        return format!("每月最接近 {} 日的工作日", m.nearest_wd);
    }
    if let Some(step) = s.strip_prefix("*/") {
        return format!("每隔 {step} 天");
    }
    if !s.contains(',') && !s.contains('/') {
        if let Some((a, b)) = s.split_once('-') {
            return format!("每月 {a} 至 {b} 日");
        }
        return format!("每月 {s} 日");
    }
    format!("每月 {} 日", s.replace(',', "、"))
}

fn describe_dow(m: &FieldMatcher, quartz_dow: bool) -> String {
    if m.any {
        return "每天（不限星期）".to_string();
    }
    if m.question {
        return "不指定".to_string();
    }
    if m.last_dow >= 0 {
        return format!("每月最后一个{}", WEEKDAY_CN[m.last_dow as usize]);
    }
    if m.nth_dow >= 0 {
        return format!("每月第 {} 个{}", m.nth_order, WEEKDAY_CN[m.nth_dow as usize]);
    }
    if m.values.len() == 5 && !m.values.contains(&0) && !m.values.contains(&6) {
        return "每周一至周五（工作日）".to_string();
    }
    if m.values.len() == 2 && m.values.contains(&0) && m.values.contains(&6) {
        return "每周末（周六、周日）".to_string();
    }
    let names: Vec<&str> = m
        .values
        .iter()
        .map(|&v| WEEKDAY_SHORT_CN[v as usize])
        .collect();
    let mut label = format!("每{}", names.join("、"));
    if quartz_dow {
        label.push_str("（Quartz周规则）");
    }
    label
}

#[allow(clippy::too_many_arguments)]
fn build_field_breakdowns(
    pc: &ParsedCron,
    sec_str: &str,
    min_str: &str,
    hour_str: &str,
    dom_str: &str,
    month_str: &str,
    dow_str: &str,
    year_str: &str,
) -> Vec<FieldBreakdown> {
    let mut out = Vec::with_capacity(7);
    if pc.has_seconds {
        out.push(FieldBreakdown {
            label: "秒".to_string(),
            raw: sec_str.to_string(),
            meaning: describe_simple_numeric(sec_str, "秒", "秒"),
        });
    }
    out.push(FieldBreakdown {
        label: "分".to_string(),
        raw: min_str.to_string(),
        meaning: describe_simple_numeric(min_str, "分钟", "分"),
    });
    out.push(FieldBreakdown {
        label: "时".to_string(),
        raw: hour_str.to_string(),
        meaning: describe_simple_numeric(hour_str, "小时", "点"),
    });
    out.push(FieldBreakdown {
        label: "日".to_string(),
        raw: dom_str.to_string(),
        meaning: describe_dom(&pc.dom),
    });
    out.push(FieldBreakdown {
        label: "月".to_string(),
        raw: month_str.to_string(),
        meaning: describe_simple_numeric(month_str, "个月", "月"),
    });
    out.push(FieldBreakdown {
        label: "周".to_string(),
        raw: dow_str.to_string(),
        meaning: describe_dow(&pc.dow, pc.quartz_dow),
    });
    if pc.has_year {
        out.push(FieldBreakdown {
            label: "年".to_string(),
            raw: year_str.to_string(),
            meaning: describe_simple_numeric(year_str, "年", "年"),
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn build_chinese_summary(
    pc: &ParsedCron,
    sec_str: &str,
    min_str: &str,
    hour_str: &str,
    _dom_str: &str,
    month_str: &str,
    _dow_str: &str,
    year_str: &str,
) -> String {
    let mut parts: Vec<String> = Vec::new();

    // 1. 年
    if let Some(ref ym) = pc.year
        && !ym.any
    {
        parts.push(describe_simple_numeric(year_str, "年", "年"));
    }

    // 2. 月
    if !pc.month.any {
        if let Some(m_val) = pc.month.single_fixed() {
            parts.push(format!("每年 {m_val} 月"));
        } else {
            parts.push(describe_simple_numeric(month_str, "个月", "月"));
        }
    }

    // 3. 日 / 周
    let dom_restricted = !pc.dom.any && !pc.dom.question;
    let dow_restricted = !pc.dow.any && !pc.dow.question;
    if dom_restricted && dow_restricted {
        parts.push(format!(
            "({} 或 {})",
            describe_dom(&pc.dom),
            describe_dow(&pc.dow, pc.quartz_dow)
        ));
    } else if dom_restricted {
        parts.push(describe_dom(&pc.dom));
    } else if dow_restricted {
        parts.push(describe_dow(&pc.dow, pc.quartz_dow));
    } else if parts.is_empty() {
        if !pc.hour.any {
            parts.push("每天".to_string());
        }
    } else {
        parts.push("每天".to_string());
    }

    // 4. 时:分:秒 精细组合
    let h_fixed = pc.hour.single_fixed();
    let m_fixed = pc.min.single_fixed();
    let s_fixed = pc.sec.single_fixed();

    if let (Some(hf), Some(mf), Some(sf)) = (h_fixed, m_fixed, s_fixed) {
        if parts.is_empty() {
            parts.push("每天".to_string());
        }
        if pc.has_seconds {
            parts.push(format!("{hf:02}:{mf:02}:{sf:02}"));
        } else {
            parts.push(format!("{hf:02}:{mf:02}"));
        }
    } else {
        if !pc.hour.any {
            parts.push(describe_simple_numeric(hour_str, "小时", "点"));
        } else if !parts.is_empty() && (m_fixed.is_some() || !pc.min.any) {
            parts.push("每小时".to_string());
        }

        if pc.min.any && (!pc.has_seconds || s_fixed.is_some()) {
            parts.push("每分钟".to_string());
            if pc.has_seconds
                && let Some(sf) = s_fixed
                && sf != 0
            {
                parts.push(format!("第 {sf} 秒"));
            }
        } else if !pc.min.any {
            if pc.hour.any
                && parts.is_empty()
                && let Some(step) = min_str.trim().strip_prefix("*/")
            {
                parts.push(format!("每隔 {step} 分钟"));
            } else if pc.hour.any
                && parts.is_empty()
                && let Some(mf) = m_fixed
            {
                parts.push(format!("每小时第 {mf:02} 分"));
            } else {
                parts.push(describe_simple_numeric(min_str, "分钟", "分"));
            }

            if pc.has_seconds && !pc.sec.any && s_fixed != Some(0) {
                parts.push(describe_simple_numeric(sec_str, "秒", "秒"));
            } else if pc.has_seconds && pc.sec.any {
                parts.push("每秒".to_string());
            }
        } else if pc.has_seconds {
            if pc.sec.any {
                parts.push("每秒".to_string());
            } else {
                parts.push(describe_simple_numeric(sec_str, "秒", "秒"));
            }
        }
    }

    format!("{} 执行", parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_cron_lw_and_weekly_quartz_and_31w() {
        // 2026-10-31 是周六，LW 应当命中 2026-10-30（周五）
        let from = Utc.with_ymd_and_hms(2026, 10, 1, 0, 0, 0).unwrap();
        let res = parse_and_preview_utc_from("0 0 9 LW * ?", "quartz", 1, from).unwrap();
        assert_eq!(res.next_runs.len(), 1);
        assert_eq!(res.next_runs[0].time, "2026-10-30 09:00:00");

        // @weekly 在 Quartz 模式下不报错
        parse_and_preview_utc_from("@weekly", "quartz", 2, from).unwrap();

        // 31W 在 2 月不应触发（跳过 2026-02 直接命中 2026-03-31）
        let feb_from = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
        let res_w = parse_and_preview_utc_from("0 0 9 31W * ?", "quartz", 1, feb_from).unwrap();
        assert_eq!(res_w.next_runs.len(), 1);
        assert_eq!(res_w.next_runs[0].time, "2026-03-31 09:00:00");
    }
}
