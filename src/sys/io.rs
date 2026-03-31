use std::fs;
use anyhow::Result;

#[derive(Debug, Clone, Default)]
pub struct DiskStats {
    pub read_bytes: u64,
    pub write_bytes: u64,
}

pub fn read_disk_stats() -> Result<DiskStats> {
    let content = fs::read_to_string("/proc/diskstats")?;
    let mut stats = DiskStats::default();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 14 {
            continue;
        }

        let name = parts[2];
        // Skip virtual devices
        if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("dm-") {
            continue;
        }

        // sectors_read = field index 5, sectors_written = field index 9
        // Each sector is 512 bytes
        let sectors_read: u64 = parts[5].parse().unwrap_or(0);
        let sectors_written: u64 = parts[9].parse().unwrap_or(0);

        stats.read_bytes += sectors_read * 512;
        stats.write_bytes += sectors_written * 512;
    }

    Ok(stats)
}

pub fn calc_io_rate(prev: &DiskStats, curr: &DiskStats, interval_secs: f64) -> (f64, f64) {
    if interval_secs <= 0.0 {
        return (0.0, 0.0);
    }
    let read_rate = curr.read_bytes.saturating_sub(prev.read_bytes) as f64 / interval_secs;
    let write_rate = curr.write_bytes.saturating_sub(prev.write_bytes) as f64 / interval_secs;
    (read_rate, write_rate)
}
