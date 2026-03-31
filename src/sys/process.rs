use std::collections::HashMap;
use std::ffi::CStr;
use std::fs;
use crate::model::process::{IoClass, ProcessInfo};

#[derive(Debug, Clone, Default)]
struct ProcSnapshot {
    utime: u64,
    stime: u64,
    io_read: u64,
    io_write: u64,
}

pub struct ProcessScanner {
    prev_snapshots: HashMap<i32, ProcSnapshot>,
    prev_total_cpu: u64,
}

impl ProcessScanner {
    pub fn new() -> Self {
        Self {
            prev_snapshots: HashMap::new(),
            prev_total_cpu: 0,
        }
    }

    pub fn scan(&mut self, cpu_total: u64, interval_secs: f64) -> Vec<ProcessInfo> {
        let mut processes = Vec::new();
        let proc_dir = match fs::read_dir("/proc") {
            Ok(d) => d,
            Err(_) => return processes,
        };

        let num_cpus = num_cpus();

        for entry in proc_dir.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if let Ok(pid) = name_str.parse::<i32>() {
                if let Some(info) = self.read_process(pid, cpu_total, interval_secs, num_cpus) {
                    processes.push(info);
                }
            }
        }

        // Clean up dead processes
        let alive: std::collections::HashSet<i32> = processes.iter().map(|p| p.pid).collect();
        self.prev_snapshots.retain(|pid, _| alive.contains(pid));
        self.prev_total_cpu = cpu_total;

        processes
    }

    fn read_process(
        &mut self,
        pid: i32,
        cpu_total: u64,
        interval_secs: f64,
        num_cpus: usize,
    ) -> Option<ProcessInfo> {
        let proc_path = format!("/proc/{}", pid);

        // Read /proc/[pid]/stat
        let stat_content = fs::read_to_string(format!("{}/stat", proc_path)).ok()?;
        let (comm, stat_fields) = parse_stat(&stat_content)?;

        let state = stat_fields.first()?.chars().next()?;
        let utime: u64 = stat_fields.get(11)?.parse().ok()?;
        let stime: u64 = stat_fields.get(12)?.parse().ok()?;
        let nice: i32 = stat_fields.get(16)?.parse().ok()?;

        // Read /proc/[pid]/status for VmRSS + Uid
        let status_content = fs::read_to_string(format!("{}/status", proc_path)).ok()?;
        let (mem_rss, uid) = parse_status(&status_content);

        // Read /proc/[pid]/io (may fail due to permissions)
        let (io_read, io_write) = read_io(pid);

        // Get IO priority
        let io_class = read_ioprio(pid);

        // Resolve username
        let user = uid
            .map(|u| get_username(u))
            .unwrap_or_else(|| "?".to_string());

        // Calculate CPU usage (delta)
        let prev = self.prev_snapshots.get(&pid);
        let cpu_usage = if let Some(prev) = prev {
            let proc_delta = (utime + stime).saturating_sub(prev.utime + prev.stime);
            let total_delta = cpu_total.saturating_sub(self.prev_total_cpu);
            if total_delta > 0 {
                (proc_delta as f32 / total_delta as f32) * 100.0 * num_cpus as f32
            } else {
                0.0
            }
        } else {
            0.0
        };

        // Calculate IO rate (delta)
        let (io_read_rate, io_write_rate) = if let Some(prev) = prev {
            if interval_secs > 0.0 {
                (
                    io_read.saturating_sub(prev.io_read) as f64 / interval_secs,
                    io_write.saturating_sub(prev.io_write) as f64 / interval_secs,
                )
            } else {
                (0.0, 0.0)
            }
        } else {
            (0.0, 0.0)
        };

        // Store snapshot for next delta
        self.prev_snapshots.insert(
            pid,
            ProcSnapshot {
                utime,
                stime,
                io_read,
                io_write,
            },
        );

        Some(ProcessInfo {
            pid,
            name: comm,
            user,
            state,
            cpu_usage,
            mem_rss,
            io_read_bytes: io_read,
            io_write_bytes: io_write,
            io_read_rate,
            io_write_rate,
            nice,
            io_class,
            cgroup_mem_high: None,
            cgroup_mem_max: None,
            gpu_memory_bytes: None,
            gpu_index: None,
        })
    }
}

/// Parse /proc/[pid]/stat handling the (comm) field which may contain spaces/parens
fn parse_stat(content: &str) -> Option<(String, Vec<String>)> {
    let start = content.find('(')?;
    let end = content.rfind(')')?;
    let comm = content[start + 1..end].to_string();
    let rest = content.get(end + 2..)?;
    let fields: Vec<String> = rest.split_whitespace().map(String::from).collect();
    Some((comm, fields))
}

fn parse_status(content: &str) -> (u64, Option<u32>) {
    let mut rss: u64 = 0;
    let mut uid: Option<u32> = None;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let val: u64 = rest.split_whitespace().next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            rss = val * 1024; // kB -> bytes
        } else if let Some(rest) = line.strip_prefix("Uid:") {
            uid = rest.split_whitespace().next().and_then(|s| s.parse().ok());
        }
    }

    (rss, uid)
}

fn read_io(pid: i32) -> (u64, u64) {
    let content = match fs::read_to_string(format!("/proc/{}/io", pid)) {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };

    let mut read_bytes = 0u64;
    let mut write_bytes = 0u64;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("read_bytes:") {
            read_bytes = rest.trim().parse().unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("write_bytes:") {
            write_bytes = rest.trim().parse().unwrap_or(0);
        }
    }

    (read_bytes, write_bytes)
}

fn read_ioprio(pid: i32) -> IoClass {
    let val = unsafe {
        libc::syscall(
            libc::SYS_ioprio_get,
            1i32, // IOPRIO_WHO_PROCESS
            pid,
        ) as i32
    };
    if val < 0 {
        return IoClass::BestEffort(4);
    }
    let class = (val >> 13) & 0x3;
    let data = val & 0x7;
    IoClass::from_raw(class, data)
}

fn get_username(uid: u32) -> String {
    unsafe {
        let pw = libc::getpwuid(uid);
        if pw.is_null() {
            return format!("{}", uid);
        }
        CStr::from_ptr((*pw).pw_name)
            .to_string_lossy()
            .to_string()
    }
}

fn num_cpus() -> usize {
    fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .filter(|l| l.starts_with("processor"))
        .count()
        .max(1)
}
