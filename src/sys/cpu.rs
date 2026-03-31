use std::fs;
use anyhow::Result;

#[derive(Debug, Clone, Default)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    pub fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle + self.iowait
            + self.irq + self.softirq + self.steal
    }

    pub fn busy(&self) -> u64 {
        self.total() - self.idle - self.iowait
    }
}

#[derive(Debug, Clone, Default)]
pub struct CpuStats {
    pub total: CpuTimes,
    pub per_cpu: Vec<CpuTimes>,
}

pub fn read_cpu_stats() -> Result<CpuStats> {
    let content = fs::read_to_string("/proc/stat")?;
    let mut stats = CpuStats::default();

    for line in content.lines() {
        if line.starts_with("cpu ") {
            stats.total = parse_cpu_line(line)?;
        } else if line.starts_with("cpu") {
            stats.per_cpu.push(parse_cpu_line(line)?);
        }
    }

    Ok(stats)
}

fn parse_cpu_line(line: &str) -> Result<CpuTimes> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 5 {
        anyhow::bail!("invalid cpu line");
    }

    Ok(CpuTimes {
        user: parts[1].parse().unwrap_or(0),
        nice: parts[2].parse().unwrap_or(0),
        system: parts[3].parse().unwrap_or(0),
        idle: parts[4].parse().unwrap_or(0),
        iowait: parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
        irq: parts.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
        softirq: parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
        steal: parts.get(8).and_then(|s| s.parse().ok()).unwrap_or(0),
    })
}

pub fn calc_cpu_usage(prev: &CpuTimes, curr: &CpuTimes) -> f32 {
    let total_delta = curr.total().saturating_sub(prev.total());
    if total_delta == 0 {
        return 0.0;
    }
    let busy_delta = curr.busy().saturating_sub(prev.busy());
    (busy_delta as f32 / total_delta as f32) * 100.0
}
