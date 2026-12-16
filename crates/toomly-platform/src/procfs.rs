//! Direct `/proc` and `/sys` kernel telemetry without background daemons.

use std::fs;
use std::time::Instant;

/// Snapshot of system CPU, memory, thermal, fan, backlight, and network metrics.
#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    /// Total CPU utilization percentage (`0.0..=100.0`).
    pub cpu_percent: f64,
    /// Used RAM in mebibytes.
    pub mem_used_mib: u64,
    /// Total RAM in mebibytes.
    pub mem_total_mib: u64,
    /// Highest reported CPU/package thermal zone temperature in Celsius.
    pub max_temp_celsius: Option<f64>,
    /// First detected fan speed in RPM, if exposed by `hwmon`.
    pub fan_rpm: Option<u64>,
    /// Display backlight percentage (`0..=100`) from `/sys/class/backlight`.
    pub backlight_percent: Option<u8>,
    /// Instantaneous network receive rate in bytes/sec.
    pub net_rx_bytes_per_sec: u64,
    /// Instantaneous network transmit rate in bytes/sec.
    pub net_tx_bytes_per_sec: u64,
}

/// Stateful `/proc/stat` and `/proc/net/dev` delta sampler with minimal overhead.
#[derive(Debug)]
pub struct ProcSampler {
    prev_total: u64,
    prev_idle: u64,
    prev_rx: u64,
    prev_tx: u64,
    prev_time: Option<Instant>,
}

impl Default for ProcSampler {
    fn default() -> Self {
        Self {
            prev_total: 0,
            prev_idle: 0,
            prev_rx: 0,
            prev_tx: 0,
            prev_time: None,
        }
    }
}

impl ProcSampler {
    /// Reads current Linux kernel counters from `/proc` and `/sys`.
    #[must_use]
    pub fn sample(&mut self) -> SystemSnapshot {
        let now = Instant::now();
        let cpu_percent = self.sample_cpu();
        let (mem_used_mib, mem_total_mib) = sample_memory();
        let max_temp_celsius = sample_max_thermal_c();
        let fan_rpm = sample_fan_rpm();
        let backlight_percent = sample_backlight_percent();
        let (rx, tx) = sample_net_dev();

        let (net_rx_bytes_per_sec, net_tx_bytes_per_sec) = match self.prev_time {
            Some(prev) => {
                let elapsed = now.duration_since(prev).as_secs_f64();
                if elapsed > 0.05 {
                    let drx = rx.saturating_sub(self.prev_rx) as f64 / elapsed;
                    let dtx = tx.saturating_sub(self.prev_tx) as f64 / elapsed;
                    (drx as u64, dtx as u64)
                } else {
                    (0, 0)
                }
            }
            None => (0, 0),
        };

        self.prev_rx = rx;
        self.prev_tx = tx;
        self.prev_time = Some(now);

        SystemSnapshot {
            cpu_percent,
            mem_used_mib,
            mem_total_mib,
            max_temp_celsius,
            fan_rpm,
            backlight_percent,
            net_rx_bytes_per_sec,
            net_tx_bytes_per_sec,
        }
    }

    fn sample_cpu(&mut self) -> f64 {
        let Ok(stat) = fs::read_to_string("/proc/stat") else {
            return 0.0;
        };
        let Some(first_line) = stat.lines().next() else {
            return 0.0;
        };
        let parts: Vec<u64> = first_line
            .split_whitespace()
            .skip(1)
            .filter_map(|s| s.parse::<u64>().ok())
            .collect();

        if parts.len() < 4 {
            return 0.0;
        }
        let idle = parts[3].saturating_add(*parts.get(4).unwrap_or(&0));
        let total: u64 = parts.iter().sum();

        let delta_total = total.saturating_sub(self.prev_total);
        let delta_idle = idle.saturating_sub(self.prev_idle);

        let had_baseline = self.prev_total > 0;
        self.prev_total = total;
        self.prev_idle = idle;

        if !had_baseline || delta_total == 0 {
            return 0.0;
        }
        let busy = delta_total.saturating_sub(delta_idle);
        ((busy as f64) / (delta_total as f64)) * 100.0
    }
}

fn sample_memory() -> (u64, u64) {
    let Ok(meminfo) = fs::read_to_string("/proc/meminfo") else {
        return (0, 0);
    };
    let mut total_kib = 0_u64;
    let mut avail_kib = 0_u64;
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kib = parse_kib(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kib = parse_kib(rest);
        }
    }
    let used_kib = total_kib.saturating_sub(avail_kib);
    (used_kib / 1024, total_kib / 1024)
}

fn parse_kib(raw: &str) -> u64 {
    raw.split_whitespace()
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

fn sample_max_thermal_c() -> Option<f64> {
    let entries = fs::read_dir("/sys/class/thermal").ok()?;
    let mut max_c: Option<f64> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("thermal_zone") {
            continue;
        }
        let temp_path = entry.path().join("temp");
        if let Ok(raw) = fs::read_to_string(temp_path) {
            if let Ok(milli_c) = raw.trim().parse::<i64>() {
                let c = (milli_c as f64) / 1000.0;
                if (0.0..150.0).contains(&c) {
                    max_c = Some(max_c.map_or(c, |prev| prev.max(c)));
                }
            }
        }
    }
    max_c
}

fn sample_fan_rpm() -> Option<u64> {
    let entries = fs::read_dir("/sys/class/hwmon").ok()?;
    for entry in entries.flatten() {
        let Ok(files) = fs::read_dir(entry.path()) else {
            continue;
        };
        for file in files.flatten() {
            let fname = file.file_name().to_string_lossy().to_string();
            if fname.starts_with("fan") && fname.ends_with("_input") {
                if let Ok(raw) = fs::read_to_string(file.path()) {
                    if let Ok(rpm) = raw.trim().parse::<u64>() {
                        return Some(rpm);
                    }
                }
            }
        }
    }
    None
}

fn sample_backlight_percent() -> Option<u8> {
    let entries = fs::read_dir("/sys/class/backlight").ok()?;
    for entry in entries.flatten() {
        let base = entry.path();
        let cur: u64 = fs::read_to_string(base.join("brightness"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let max: u64 = fs::read_to_string(base.join("max_brightness"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        if max > 0 {
            let pct = ((cur * 100) / max).min(100);
            return u8::try_from(pct).ok();
        }
    }
    None
}

fn sample_net_dev() -> (u64, u64) {
    let Ok(raw) = fs::read_to_string("/proc/net/dev") else {
        return (0, 0);
    };
    let mut rx = 0_u64;
    let mut tx = 0_u64;
    for line in raw.lines().skip(2) {
        let Some((iface, stats)) = line.split_once(':') else {
            continue;
        };
        if iface.trim() == "lo" {
            continue;
        }
        let cols: Vec<u64> = stats
            .split_whitespace()
            .filter_map(|s| s.parse::<u64>().ok())
            .collect();
        if cols.len() >= 9 {
            rx = rx.saturating_add(cols[0]);
            tx = tx.saturating_add(cols[8]);
        }
    }
    (rx, tx)
}
