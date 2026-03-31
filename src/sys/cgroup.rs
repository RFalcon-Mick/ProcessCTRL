use std::fs;
use std::path::{Path, PathBuf};
use anyhow::Result;

#[derive(Debug)]
pub enum CgroupVersion {
    V2,
    V1,
    Unknown,
}

pub fn detect_cgroup_version() -> CgroupVersion {
    if Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
        CgroupVersion::V2
    } else if Path::new("/sys/fs/cgroup/memory").exists() {
        CgroupVersion::V1
    } else {
        CgroupVersion::Unknown
    }
}

/// Find the cgroup v2 path for a process from /proc/<pid>/cgroup
fn find_process_cgroup_v2(pid: i32) -> Result<PathBuf> {
    let content = fs::read_to_string(format!("/proc/{}/cgroup", pid))
        .map_err(|e| anyhow::anyhow!("Cannot read /proc/{}/cgroup: {}", pid, e))?;
    for line in content.lines() {
        // cgroup v2 line format: "0::<path>"
        if line.starts_with("0::") {
            let cg_path = line.trim_start_matches("0::");
            if cg_path.is_empty() || cg_path == "/" {
                return Ok(PathBuf::from("/sys/fs/cgroup"));
            }
            return Ok(PathBuf::from(format!("/sys/fs/cgroup{}", cg_path)));
        }
    }
    anyhow::bail!("Cannot find cgroup v2 path for PID {}", pid)
}

/// Find the cgroup v1 memory path for a process
fn find_process_cgroup_v1_memory(pid: i32) -> Result<PathBuf> {
    let content = fs::read_to_string(format!("/proc/{}/cgroup", pid))
        .map_err(|e| anyhow::anyhow!("Cannot read /proc/{}/cgroup: {}", pid, e))?;
    for line in content.lines() {
        // v1 format: "<hierarchy-id>:<controllers>:<path>"
        let parts: Vec<&str> = line.splitn(3, ':').collect();
        if parts.len() == 3 && parts[1].contains("memory") {
            let cg_path = parts[2];
            if cg_path.is_empty() || cg_path == "/" {
                return Ok(PathBuf::from("/sys/fs/cgroup/memory"));
            }
            return Ok(PathBuf::from(format!("/sys/fs/cgroup/memory{}", cg_path)));
        }
    }
    anyhow::bail!("Cannot find cgroup v1 memory path for PID {}", pid)
}

pub fn set_memory_limit(pid: i32, high: Option<u64>, max: Option<u64>) -> Result<()> {
    match detect_cgroup_version() {
        CgroupVersion::V2 => set_memory_v2(pid, high, max),
        CgroupVersion::V1 => set_memory_v1(pid, high.or(max)),
        CgroupVersion::Unknown => anyhow::bail!("cgroup not available on this system"),
    }
}

fn set_memory_v2(pid: i32, high: Option<u64>, max: Option<u64>) -> Result<()> {
    let cg_path = find_process_cgroup_v2(pid)?;

    if !cg_path.exists() {
        anyhow::bail!("cgroup path does not exist: {}", cg_path.display());
    }

    // Set memory.high (soft limit)
    if let Some(high) = high {
        let target = cg_path.join("memory.high");
        fs::write(&target, format!("{}", high))
            .map_err(|e| anyhow::anyhow!("Cannot write {}: {} (try sudo)", target.display(), e))?;
    }

    // Set memory.max (hard limit)
    if let Some(max) = max {
        let target = cg_path.join("memory.max");
        fs::write(&target, format!("{}", max))
            .map_err(|e| anyhow::anyhow!("Cannot write {}: {} (try sudo)", target.display(), e))?;
    }

    Ok(())
}

fn set_memory_v1(pid: i32, limit: Option<u64>) -> Result<()> {
    let cg_path = find_process_cgroup_v1_memory(pid)?;

    if !cg_path.exists() {
        anyhow::bail!("cgroup path does not exist: {}", cg_path.display());
    }

    if let Some(limit) = limit {
        let target = cg_path.join("memory.limit_in_bytes");
        fs::write(&target, format!("{}", limit))
            .map_err(|e| anyhow::anyhow!("Cannot write {}: {} (try sudo)", target.display(), e))?;
    }

    Ok(())
}
