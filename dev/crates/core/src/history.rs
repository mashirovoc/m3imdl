use crate::paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryItem {
    pub title: String,
    pub url: String,
    pub format: String,
    pub path: PathBuf,
    pub size: u64,
    /// UNIX 秒
    pub ts: u64,
}

fn file() -> PathBuf {
    paths::data_dir().join("history.json")
}
pub fn load() -> Vec<HistoryItem> {
    std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
pub fn save(items: &[HistoryItem]) {
    let _ = std::fs::create_dir_all(paths::data_dir());
    if let Ok(s) = serde_json::to_string(items) {
        let _ = std::fs::write(file(), s);
    }
}
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
/// UNIX 秒 → "YYYY-MM-DD HH:MM" (ローカル時刻)
pub fn fmt_ts(ts: u64) -> String {
    let ts = (ts as i64 + local_offset_secs()).max(0) as u64;
    let days = (ts / 86400) as i64;
    let rem = ts % 86400;
    // 1970-01-01 からの日数 → 年月日 (Howard Hinnant の方法)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, (rem / 60) % 60)
}

/// ローカル時刻との差 (秒)。Windows のタイムゾーン設定から求める。
#[cfg(windows)]
pub fn local_offset_secs() -> i64 {
    #[repr(C)]
    struct Tzi {
        bias: i32,
        _std_name: [u16; 32],
        _std_date: [u16; 8],
        std_bias: i32,
        _dst_name: [u16; 32],
        _dst_date: [u16; 8],
        dst_bias: i32,
    }
    extern "system" {
        fn GetTimeZoneInformation(t: *mut Tzi) -> u32;
    }
    let mut t: Tzi = unsafe { std::mem::zeroed() };
    let r = unsafe { GetTimeZoneInformation(&mut t) };
    let extra = if r == 2 { t.dst_bias } else { t.std_bias };
    -((t.bias + extra) as i64) * 60
}
#[cfg(not(windows))]
pub fn local_offset_secs() -> i64 {
    0
}
