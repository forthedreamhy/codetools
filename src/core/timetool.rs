use chrono::{
    DateTime, Datelike, FixedOffset, Local, NaiveDate, NaiveDateTime, Offset, TimeZone, Timelike,
    Utc, Weekday,
};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

/// Unix 时间戳转时间的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimestampToTimeResult {
    pub formatted: String,
    pub formatted_ms: String,
    pub iso8601: String,
    pub weekday: String,
    pub timezone: String,
    pub seconds: i64,
    pub millis: i64,
}

/// 时间字符串转 Unix 时间戳的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeToTimestampResult {
    pub value: String,
    pub unit: String,
    pub seconds: i64,
    pub millis: i64,
    pub micros: i64,
    pub nanos: String,
    pub formatted: String,
    pub timezone: String,
}

/// 常用零点时间戳表格中的一行。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonTimestampItem {
    pub name: String,
    pub formatted: String,
    pub seconds: i64,
    pub millis: i64,
}

enum ResolvedTz {
    Local,
    Utc,
    Iana(Tz),
}

impl ResolvedTz {
    fn parse(tz: &str) -> Result<Self, String> {
        let trimmed = tz.trim();
        let upper = trimmed.to_ascii_uppercase();
        match upper.as_str() {
            "" | "LOCAL" => Ok(Self::Local),
            "UTC" | "GMT" => Ok(Self::Utc),
            _ => trimmed
                .parse::<Tz>()
                .map(Self::Iana)
                .map_err(|_| format!("不支持的时区: {tz}")),
        }
    }

    fn to_fixed(&self, utc: DateTime<Utc>) -> DateTime<FixedOffset> {
        match self {
            Self::Local => utc.with_timezone(&Local).fixed_offset(),
            Self::Utc => utc.fixed_offset(),
            Self::Iana(tz) => utc.with_timezone(tz).fixed_offset(),
        }
    }

    fn localize_naive(&self, naive: NaiveDateTime) -> Result<DateTime<FixedOffset>, String> {
        match self {
            Self::Local => Local
                .from_local_datetime(&naive)
                .earliest()
                .map(|dt| dt.fixed_offset())
                .ok_or_else(|| "本地时区下该时间不存在（可能落在夏令时跳变区间）".to_string()),
            Self::Utc => Ok(Utc.from_utc_datetime(&naive).fixed_offset()),
            Self::Iana(tz) => tz
                .from_local_datetime(&naive)
                .earliest()
                .map(|dt| dt.fixed_offset())
                .ok_or_else(|| "目标时区下该时间不存在（可能落在夏令时跳变区间）".to_string()),
        }
    }
}

pub(crate) fn weekday_cn(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Sun => "星期日",
        Weekday::Mon => "星期一",
        Weekday::Tue => "星期二",
        Weekday::Wed => "星期三",
        Weekday::Thu => "星期四",
        Weekday::Fri => "星期五",
        Weekday::Sat => "星期六",
    }
}

fn format_offset_label(offset_sec: i32) -> String {
    let sign = if offset_sec < 0 { "-" } else { "+" };
    let abs = offset_sec.abs();
    let h = abs / 3600;
    let m = (abs % 3600) / 60;
    format!("UTC{sign}{h:02}:{m:02}")
}

/// 将 Unix 时间戳转换为格式化时间。
/// unit: "s" | "ms" | "us" | "ns"
pub fn timestamp_to_time(
    ts_str: &str,
    unit: &str,
    tz: &str,
) -> Result<TimestampToTimeResult, String> {
    let raw = ts_str.trim();
    if raw.is_empty() {
        return Err("时间戳不能为空".to_string());
    }
    let val: i64 = raw
        .parse()
        .map_err(|_| format!("不合法的时间戳整数: {raw}"))?;
    let rtz = ResolvedTz::parse(tz)?;

    let norm_unit = match unit.trim().to_ascii_lowercase().as_str() {
        "" | "s" | "sec" | "second" => "s",
        "ms" | "milli" | "millisecond" => "ms",
        "us" | "μs" | "micro" | "microsecond" => "us",
        "ns" | "nano" | "nanosecond" => "ns",
        _ => return Err(format!("不支持的时间戳单位: {unit}")),
    };

    let utc = match norm_unit {
        "s" => DateTime::from_timestamp(val, 0),
        "ms" => DateTime::from_timestamp_millis(val),
        "us" => DateTime::from_timestamp_micros(val),
        "ns" => Some(DateTime::from_timestamp_nanos(val)),
        _ => None,
    }
    .ok_or_else(|| format!("时间戳超出有效范围: {raw}"))?;

    let dt = rtz.to_fixed(utc);
    let offset_sec = dt.offset().fix().local_minus_utc();

    let (formatted_sub, iso) = match norm_unit {
        "us" => (
            dt.format("%Y-%m-%d %H:%M:%S%.6f").to_string(),
            format_rfc3339_trim_nanos(&dt),
        ),
        "ns" => (
            dt.format("%Y-%m-%d %H:%M:%S%.9f").to_string(),
            format_rfc3339_trim_nanos(&dt),
        ),
        _ => (
            dt.format("%Y-%m-%d %H:%M:%S%.3f").to_string(),
            dt.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        ),
    };

    Ok(TimestampToTimeResult {
        formatted: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        formatted_ms: formatted_sub,
        iso8601: iso,
        weekday: weekday_cn(dt.weekday()).to_string(),
        timezone: format_offset_label(offset_sec),
        seconds: dt.timestamp(),
        millis: dt.timestamp_millis(),
    })
}

fn format_rfc3339_trim_nanos(dt: &DateTime<FixedOffset>) -> String {
    let ns = dt.nanosecond();
    if ns == 0 {
        return dt.format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    }
    let frac = format!("{ns:09}");
    let trimmed = frac.trim_end_matches('0');
    format!(
        "{}.{}{}",
        dt.format("%Y-%m-%dT%H:%M:%S"),
        trimmed,
        dt.format("%:z")
    )
}

/// 将日期时间字符串转换为指定单位的 Unix 时间戳。
pub fn time_to_timestamp(
    time_str: &str,
    unit: &str,
    tz: &str,
) -> Result<TimeToTimestampResult, String> {
    let raw = time_str.trim();
    if raw.is_empty() {
        return Err("时间字符串不能为空".to_string());
    }
    let rtz = ResolvedTz::parse(tz)?;
    let dt = parse_flexible_time(raw, &rtz)?;
    let offset_sec = dt.offset().fix().local_minus_utc();

    // 使用 i128 计算纳秒，避免 1678~2262 年外 i64 溢出
    let secs = dt.timestamp();
    let nanos_i128 = (secs as i128) * 1_000_000_000 + (dt.nanosecond() as i128);
    let nanos_str = nanos_i128.to_string();

    let millis = dt.timestamp_millis();
    let micros = dt.timestamp_micros();

    let norm_unit = match unit.trim().to_ascii_lowercase().as_str() {
        "" | "s" | "sec" | "second" => "s",
        "ms" | "milli" | "millisecond" => "ms",
        "us" | "μs" | "micro" | "microsecond" => "us",
        "ns" | "nano" | "nanosecond" => "ns",
        _ => return Err(format!("不支持的时间戳单位: {unit}")),
    };

    let out = match norm_unit {
        "s" => secs.to_string(),
        "ms" => millis.to_string(),
        "us" => micros.to_string(),
        "ns" => nanos_str.clone(),
        _ => unreachable!(),
    };

    Ok(TimeToTimestampResult {
        value: out,
        unit: norm_unit.to_string(),
        seconds: secs,
        millis,
        micros,
        nanos: nanos_str,
        formatted: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        timezone: format_offset_label(offset_sec),
    })
}

fn parse_flexible_time(s: &str, rtz: &ResolvedTz) -> Result<DateTime<FixedOffset>, String> {
    // 1. 优先尝试带时区的 RFC3339 格式
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(rtz.to_fixed(dt.with_timezone(&Utc)));
    }

    // 2. 常见本地日期时间格式
    let dt_formats = [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d %H:%M",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y%m%d%H%M%S",
    ];
    for fmt in dt_formats {
        if let Ok(naive) = NaiveDateTime::parse_from_str(s, fmt) {
            return rtz.localize_naive(naive);
        }
    }

    // 3. 仅日期格式
    let d_formats = ["%Y-%m-%d", "%Y/%m/%d", "%Y%m%d"];
    for fmt in d_formats {
        if let Ok(date) = NaiveDate::parse_from_str(s, fmt)
            && let Some(naive) = date.and_hms_opt(0, 0, 0)
        {
            return rtz.localize_naive(naive);
        }
    }

    Err("无法解析时间格式（示例：2026-12-16 09:25:51 或 2026-12-16）".to_string())
}

/// 返回今日零点、本周一零点、本月初零点、今年初零点对照表。
pub fn get_common_timestamps(tz: &str) -> Result<Vec<CommonTimestampItem>, String> {
    let rtz = ResolvedTz::parse(tz)?;
    let now = rtz.to_fixed(Utc::now());
    let today_date = now.date_naive();
    let offset_days = i64::from(today_date.weekday().num_days_from_monday());
    let monday_date = today_date - chrono::Duration::days(offset_days);
    let month_start_date =
        NaiveDate::from_ymd_opt(today_date.year(), today_date.month(), 1).unwrap();
    let year_start_date = NaiveDate::from_ymd_opt(today_date.year(), 1, 1).unwrap();

    let build = |name: &str, d: NaiveDate| -> Result<CommonTimestampItem, String> {
        let naive = d.and_hms_opt(0, 0, 0).unwrap();
        let dt = rtz.localize_naive(naive)?;
        Ok(CommonTimestampItem {
            name: name.to_string(),
            formatted: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
            seconds: dt.timestamp(),
            millis: dt.timestamp_millis(),
        })
    };

    Ok(vec![
        build("今日零点", today_date)?,
        build("本周一零点", monday_date)?,
        build("本月初零点", month_start_date)?,
        build("今年初零点", year_start_date)?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timezone_dst_and_nanos_overflow() {
        // 夏季 EDT (UTC-04:00) vs 冬季 EST (UTC-05:00)
        let summer = timestamp_to_time("1782864000", "s", "America/New_York").unwrap();
        assert_eq!(summer.timezone, "UTC-04:00");

        let winter = timestamp_to_time("1767225600", "s", "America/New_York").unwrap();
        assert_eq!(winter.timezone, "UTC-05:00");

        // 超出 i64 纳秒年份上限（2300 年）不溢出
        let far = time_to_timestamp("2300-01-01 00:00:00", "ns", "UTC").unwrap();
        assert!(
            far.value.starts_with("10413792000"),
            "unexpected far future nanos: {:?}",
            far
        );

        let common = get_common_timestamps("UTC").unwrap();
        assert_eq!(common.len(), 4);
    }
}
