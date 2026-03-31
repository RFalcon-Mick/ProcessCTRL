use std::fs;
use anyhow::Result;

#[derive(Debug, Clone, Default)]
pub struct MemInfo {
    pub total: u64,
    pub available: u64,
    pub free: u64,
    pub buffers: u64,
    pub cached: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

impl MemInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }

    pub fn usage_percent(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.used() as f32 / self.total as f32) * 100.0
    }

    pub fn swap_used(&self) -> u64 {
        self.swap_total.saturating_sub(self.swap_free)
    }

    pub fn swap_percent(&self) -> f32 {
        if self.swap_total == 0 {
            return 0.0;
        }
        (self.swap_used() as f32 / self.swap_total as f32) * 100.0
    }
}

pub fn read_meminfo() -> Result<MemInfo> {
    let content = fs::read_to_string("/proc/meminfo")?;
    let mut info = MemInfo::default();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let val: u64 = parts[1].parse().unwrap_or(0) * 1024; // kB -> bytes
        match parts[0] {
            "MemTotal:" => info.total = val,
            "MemAvailable:" => info.available = val,
            "MemFree:" => info.free = val,
            "Buffers:" => info.buffers = val,
            "Cached:" => info.cached = val,
            "SwapTotal:" => info.swap_total = val,
            "SwapFree:" => info.swap_free = val,
            _ => {}
        }
    }

    Ok(info)
}
