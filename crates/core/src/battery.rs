//! The battery levels of wireless devices, as another program reports them.
//!
//! The Wireless Device Battery Monitor ("BatteryHub") reads the level of a wireless mouse, headset,
//! keyboard or gamepad and writes one small file whenever the devices change:
//! `%LOCALAPPDATA%\WirelessBattery\status.json`. Silk Taskbar reads that file, and the history file it
//! writes beside it, and nothing else of it. The files are deleted when BatteryHub exits, so a
//! missing file means no levels, not an error.
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    /// What BatteryHub calls the device; the same for as long as it is connected.
    pub key: String,
    pub name: String,
    /// `mouse`, `headset`, `keyboard`, `gamepad`, `phone`, `touchpad` or `other`.
    pub kind: String,
    /// How it is connected, for example `Bluetooth` or `2.4 GHz receiver`.
    pub via: String,
    /// Extra breakdown for earbuds and similar devices, for example `L 80%, R 75%`.
    pub detail: String,
    /// Percent that is left, -1 when unknown.
    pub percent: i32,
    pub charging: bool,
    /// The battery is full.
    pub full: bool,
    /// The level is the last one read; the device sleeps.
    pub asleep: bool,
    pub connected: bool,
    pub low: bool,
    /// Seconds since the last confirmed reading, when BatteryHub tells it.
    pub reading_age: Option<i64>,
    /// Predicted hours left, from the history file (conservative estimate).
    pub runtime_hours: Option<f64>,
    /// A rougher hours-left guess from the current discharge, when the estimate above is not ready.
    pub rough_hours: Option<f64>,
    /// Minutes until full while charging, from observed readings during this charge.
    pub minutes_to_full: Option<i32>,
}

impl Device {
    /// The level as a number the interface can show: 0–100, or 0 when unknown.
    pub fn shown(&self) -> u32 {
        self.percent.clamp(0, 100) as u32
    }
    pub fn known(&self) -> bool {
        self.percent >= 0
    }
    /// What the settings remember a device by.
    pub fn id(&self) -> &str {
        if self.key.is_empty() {
            &self.name
        } else {
            &self.key
        }
    }
    /// The kind to show. BatteryHub has no kind of its own for speakers and calls them headsets, so the name
    /// has to tell them apart.
    pub fn looks_like(&self) -> &str {
        if matches!(self.kind.as_str(), "headset" | "other" | "") && is_speaker(&self.name) {
            "speaker"
        } else {
            &self.kind
        }
    }
    /// Whether it may be either: then the user can say which.
    pub fn plays_sound(&self) -> bool {
        matches!(self.looks_like(), "headset" | "speaker")
    }
}

/// Whether a name is that of a loudspeaker.
fn is_speaker(name: &str) -> bool {
    let name = name.to_lowercase();
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
    if has(&["headset", "headphone", "headphones", "earphones", "earbuds", "buds", "tai"]) {
        return false;
    }
    // Of these makers it takes the model too, as they make headphones as well.
    has(&["speaker", "speakers", "loudspeaker", "soundbar", "boombox", "partybox", "soundlink", "megaboom", "wonderboom", "homepod", "loa"])
        || has(&["jbl"]) && has(&["flip", "charge", "clip", "go", "xtreme", "pulse"])
        || has(&["marshall"]) && has(&["emberton", "stanmore", "acton", "woburn", "kilburn", "stockwell", "middleton", "willen", "tufton"])
        || has(&["srs"])
}

/// One battery of a device that has several, such as the left earbud, the right one and the case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub label: String,
    pub percent: i32,
}

impl Device {
    /// The separate levels in `detail`, for example `L 80%, R 75%, case 40%`.
    pub fn parts(&self) -> Vec<Part> {
        self.detail.split(',').filter_map(parse_part).collect()
    }
}

fn parse_part(raw: &str) -> Option<Part> {
    let token = raw.trim().trim_end_matches('%').trim();
    if token.is_empty() {
        return None;
    }
    let end = token.char_indices().rev().find(|(_, c)| !c.is_ascii_digit()).map_or(0, |(i, c)| i + c.len_utf8());
    let digits = &token[end..];
    if digits.is_empty() {
        return None;
    }
    let percent: i32 = digits.parse().ok()?;
    if !(0..=100).contains(&percent) {
        return None;
    }
    let label = token[..end].trim_end_matches([':', ' ', '=', '-']).trim();
    if label.is_empty() {
        return None;
    }
    Some(Part { label: label.to_owned(), percent })
}

/// The file BatteryHub keeps for other programs. `None` when Windows does not say where.
pub fn path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("WirelessBattery").join("status.json"))
}

/// The history file BatteryHub writes next to the status file.
pub fn history_path(status: &std::path::Path) -> PathBuf {
    status.with_file_name("battery_history.tsv")
}

/// The devices in `json`, in the order BatteryHub shows them. `None` when it cannot be read, for example
/// because the file is just being written.
pub fn parse(json: &str) -> Option<Vec<Device>> {
    // Some editors and scripts put a mark in front.
    let v = serde_json::from_str::<serde_json::Value>(json.trim_start_matches('\u{feff}')).ok()?;
    let list = v.get("devices")?.as_array()?;
    let devices = list
        .iter()
        .map(|d| Device {
            key: text(d, "key"),
            name: text(d, "name"),
            kind: text(d, "kind"),
            via: text(d, "via"),
            detail: text(d, "detail"),
            percent: d.get("percent").and_then(|p| p.as_i64()).unwrap_or(-1) as i32,
            charging: flag(d, "charging"),
            full: flag(d, "full"),
            asleep: flag(d, "asleep"),
            connected: d.get("connected").and_then(|b| b.as_bool()).unwrap_or(true),
            low: flag(d, "low"),
            reading_age: d.get("reading_age_seconds").and_then(|x| x.as_i64()),
            runtime_hours: None,
            rough_hours: None,
            minutes_to_full: None,
        })
        .filter(|d| !d.name.is_empty())
        .collect();
    Some(devices)
}

/// The readings BatteryHub records over time, in its tab-separated history file.
/// Each row is: Unix seconds, device key as 8-digit hex per character, percent, charging (0/1).
pub mod history {
    use std::collections::HashMap;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Sample {
        pub timestamp: i64,
        pub percent: i32,
        pub charging: bool,
    }

    pub type History = HashMap<String, Vec<Sample>>;

    /// Parses the whole file. Malformed rows and an incomplete final line are left out.
    pub fn parse(text: &str) -> History {
        let mut out: History = HashMap::new();
        for row in text.lines() {
            let mut fields = row.trim_end_matches('\r').split('\t');
            let (Some(ts), Some(key), Some(pct), Some(charge), None) = (fields.next(), fields.next(), fields.next(), fields.next(), fields.next()) else {
                continue;
            };
            let (Ok(timestamp), Some(key), Ok(percent), Ok(charging)) = (ts.parse::<i64>(), unhex_key(key), pct.parse::<i32>(), charge.parse::<u8>()) else {
                continue;
            };
            if charging > 1 || !(0..=100).contains(&percent) {
                continue;
            }
            out.entry(key).or_default().push(Sample { timestamp, percent, charging: charging != 0 });
        }
        for samples in out.values_mut() {
            samples.sort_by_key(|s| s.timestamp);
        }
        out
    }

    fn unhex_key(encoded: &str) -> Option<String> {
        if encoded.is_empty() || !encoded.len().is_multiple_of(8) || encoded.len() > 256 * 8 {
            return None;
        }
        let mut units = Vec::with_capacity(encoded.len() / 8);
        for chunk in encoded.as_bytes().chunks(8) {
            let s = std::str::from_utf8(chunk).ok()?;
            let n = u32::from_str_radix(s, 16).ok()?;
            if n == 0 || n > u16::MAX as u32 {
                return None;
            }
            units.push(n as u16);
        }
        String::from_utf16(&units).ok()
    }

    /// Conservative time-to-empty from observed discharge, as BatteryHub computes it.
    /// `None` when charging, when there are too few or stale readings, or when the trend is flat.
    pub fn estimate_runtime(samples: &[Sample], now: i64) -> Option<f64> {
        let mut points = samples.to_vec();
        if points.is_empty() {
            return None;
        }
        points.sort_by_key(|s| s.timestamp);
        let latest = *points.last()?;
        if latest.timestamp > now + 300 || now - latest.timestamp > 3 * 3600 {
            return None;
        }
        if latest.charging {
            return None;
        }
        if latest.percent == 0 {
            return Some(0.0);
        }
        let mut start = points.len() - 1;
        while start > 0 {
            let previous = points[start - 1];
            let current = points[start];
            let gap = current.timestamp - previous.timestamp;
            let difference = current.percent - previous.percent;
            if previous.charging || current.charging || gap <= 0 || gap > 4 * 3600 || !(-25..=1).contains(&difference) {
                break;
            }
            start -= 1;
        }
        let count = points.len() - start;
        if count < 4 {
            return None;
        }
        let observation_hours = (latest.timestamp - points[start].timestamp) as f64 / 3600.0;
        if observation_hours < 2.0 {
            return None;
        }
        let drop = points[start].percent - latest.percent;
        if drop < 3 {
            return None;
        }
        let per_hour = drop as f64 / observation_hours;
        if !(0.02..=12.0).contains(&per_hour) {
            return None;
        }
        let hours = latest.percent as f64 / per_hour;
        if !hours.is_finite() || hours > 90.0 * 24.0 {
            return None;
        }
        Some(hours)
    }

    /// A rough time-to-empty from the current discharge, with as little as one hour and one point
    /// of decline. Used only as an approximation while the estimate above is not ready.
    pub fn rough_runtime(samples: &[Sample], now: i64) -> Option<f64> {
        let mut points = samples.to_vec();
        if points.len() < 2 {
            return None;
        }
        points.sort_by_key(|s| s.timestamp);
        let latest = *points.last()?;
        if latest.charging || latest.percent <= 0 || now - latest.timestamp > 24 * 3600 {
            return None;
        }
        let mut start = points.len() - 1;
        while start > 0 && !points[start - 1].charging && points[start - 1].percent >= points[start].percent {
            start -= 1;
        }
        let hours = (latest.timestamp - points[start].timestamp) as f64 / 3600.0;
        let drop = points[start].percent - latest.percent;
        if hours < 1.0 || drop < 1 {
            return None;
        }
        let per_hour = drop as f64 / hours;
        let left = latest.percent as f64 / per_hour;
        (left.is_finite() && left <= 90.0 * 24.0).then_some(left)
    }
}

/// How long the current charge has taken so far, from the readings seen while charging.
/// Same rules as BatteryHub: a fresh charge starts when charging begins or the level drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ChargeTracker {
    pub start_time: i64,
    pub start_percent: i32,
    pub last_percent: i32,
}

impl Default for ChargeTracker {
    fn default() -> Self {
        ChargeTracker { start_time: 0, start_percent: -1, last_percent: -1 }
    }
}

impl ChargeTracker {
    pub fn observe(&mut self, charging: bool, percent: i32, now: i64) {
        if !charging || !(0..=100).contains(&percent) {
            *self = Self::default();
            return;
        }
        if self.start_percent < 0 || percent < self.last_percent {
            self.start_time = now;
            self.start_percent = percent;
        }
        self.last_percent = percent;
    }

    /// Minutes until 100%, or `None` when there is no reliable estimate yet. `Some(0)` when full.
    pub fn minutes_to_full(&self, now: i64) -> Option<i32> {
        if self.start_percent < 0 || self.last_percent < 0 {
            return None;
        }
        if self.last_percent >= 100 {
            return Some(0);
        }
        let elapsed = now - self.start_time;
        let rise = self.last_percent - self.start_percent;
        if elapsed < 10 * 60 || rise < 3 {
            return None;
        }
        let per_minute = rise as f64 * 60.0 / elapsed as f64;
        if !(0.1..=5.0).contains(&per_minute) {
            return None;
        }
        let minutes = ((100 - self.last_percent) as f64 / per_minute + 0.5) as i32;
        (minutes <= 24 * 60).then_some(minutes)
    }
}

fn text(v: &serde_json::Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_owned()
}
fn flag(v: &serde_json::Value, k: &str) -> bool {
    v.get(k).and_then(|x| x.as_bool()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
  "version": 1,
  "updated": "2026-12-27T10:00:00Z",
  "source": "snapshot",
  "devices": [
    {"key": "steelseries:1", "name": "Aerox 3 Wireless", "kind": "mouse", "via": "2.4 GHz",
     "percent": 64, "live": true, "charging": false, "asleep": false, "connected": true, "low": false,
     "levelText": "", "detail": "", "millivolts": 3920, "reading_age_seconds": 12},
    {"key": "sony:2", "name": "WH-1000XM5", "kind": "headset", "via": "Bluetooth",
     "percent": 15, "live": true, "charging": true, "asleep": false, "connected": true, "low": true,
     "levelText": "Low", "detail": "L 20%, R 10%, case 40%", "millivolts": 0}
  ]
}"#;

    #[test]
    fn reads_the_devices_in_order() {
        let list = parse(SAMPLE).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].name.as_str(), list[0].percent, list[0].kind.as_str()), ("Aerox 3 Wireless", 64, "mouse"));
        assert_eq!((list[0].via.as_str(), list[0].reading_age), ("2.4 GHz", Some(12)));
        assert!(list[1].charging && list[1].low && !list[1].asleep);
        assert_eq!(list[1].shown(), 15);
    }
    #[test]
    fn reads_the_separate_batteries_of_one_device() {
        let list = parse(SAMPLE).unwrap();
        assert_eq!(list[0].parts(), vec![]);
        let parts = list[1].parts();
        assert_eq!(parts.len(), 3);
        assert_eq!((parts[0].label.as_str(), parts[0].percent), ("L", 20));
        assert_eq!((parts[1].label.as_str(), parts[1].percent), ("R", 10));
        assert_eq!((parts[2].label.as_str(), parts[2].percent), ("case", 40));
        assert!(parse_part("no numbers").is_none());
        assert!(parse_part("L 200%").is_none());
    }
    #[test]
    fn no_devices_is_not_the_same_as_an_unreadable_file() {
        assert_eq!(parse(r#"{"devices": []}"#), Some(vec![]));
        assert_eq!(parse("\u{feff}{\"devices\": []}"), Some(vec![]));
        // Half of a file, as it is while somebody writes it.
        assert_eq!(parse(&SAMPLE[..SAMPLE.len() / 2]), None);
        for bad in ["{}", "not json", ""] {
            assert_eq!(parse(bad), None);
        }
    }
    #[test]
    fn a_level_that_is_unknown_stays_unknown() {
        let list = parse(r#"{"devices": [{"name": "Mouse", "percent": -1}]}"#).unwrap();
        assert_eq!(list.len(), 1);
        assert!(!list[0].known());
        assert_eq!(list[0].shown(), 0);
        assert!(list[0].connected, "a device without the field counts as connected");
    }
    #[test]
    fn speakers_are_told_from_headphones_by_name() {
        let look = |name: &str, kind: &str| Device { name: name.into(), kind: kind.into(), ..Default::default() }.looks_like().to_string();
        for n in ["JBL Flip 6", "JBL GO 3", "Loa Bluetooth", "SRS-XB13", "Marshall Emberton II", "Desk Speaker", "Bose SoundLink Mini"] {
            assert_eq!(look(n, "headset"), "speaker", "{n}");
        }
        for n in ["WH-1000XM5", "JBL Tune 510BT", "Marshall Major IV", "Tai nghe Loa Loa", "Galaxy Buds2", "Google Headset", "Lost and Found"] {
            assert_eq!(look(n, "headset"), "headset", "{n}");
        }
        assert_eq!(look("Speaker Mouse", "mouse"), "mouse");
    }
    #[test]
    fn a_device_without_a_name_is_left_out() {
        assert_eq!(parse(r#"{"devices": [{"key": "x", "percent": 50}]}"#), Some(vec![]));
    }
    #[test]
    fn reads_history_and_estimates_the_time_left() {
        let key = "kysona:373B:10C9";
        let hex: String = key.chars().map(|c| format!("{:08X}", c as u32)).collect();
        let now = 1_800_000_000i64;
        let mut text = String::new();
        for (i, pct) in [60, 58, 55, 52, 50, 48, 45, 43, 40].iter().enumerate() {
            let ts = now - (8 - i as i64) * 1800;
            text.push_str(&format!("{ts}\t{hex}\t{pct}\t0\n"));
        }
        text.push_str("garbage\n");
        let history = history::parse(&text);
        let samples = history.get(key).expect("key decoded");
        assert_eq!(samples.len(), 9);
        let hours = history::estimate_runtime(samples, now).expect("estimate ready");
        assert!((hours - 8.0).abs() < 0.5, "40% left at 5 points per hour is about 8 h, got {hours}");
        assert!(history::rough_runtime(samples, now).is_some());
        assert_eq!(history::estimate_runtime(samples, now + 4 * 3600), None, "stale");
    }
    #[test]
    fn a_rough_estimate_needs_less_history() {
        let now = 1_800_000_000i64;
        let samples = [history::Sample { timestamp: now - 3600, percent: 51, charging: false }, history::Sample { timestamp: now, percent: 49, charging: false }];
        assert!(history::estimate_runtime(&samples, now).is_none());
        let rough = history::rough_runtime(&samples, now).expect("rough");
        assert!((rough - 24.5).abs() < 0.5);
    }
    #[test]
    fn a_charge_needs_ten_minutes_and_three_points() {
        let mut t = ChargeTracker::default();
        t.observe(true, 20, 1000);
        t.observe(true, 23, 1000 + 10 * 60);
        let mins = t.minutes_to_full(1000 + 10 * 60).expect("estimate");
        assert!((mins - 257).abs() <= 2, "got {mins}");
        t.observe(true, 100, 1000 + 20 * 60);
        assert_eq!(t.minutes_to_full(1000 + 20 * 60), Some(0));
        t.observe(false, 100, 1000 + 21 * 60);
        assert_eq!(t.minutes_to_full(1000 + 21 * 60), None);
    }
}
