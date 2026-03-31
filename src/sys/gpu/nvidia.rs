use std::collections::HashMap;
use std::process::Command;
use super::model::{GpuDeviceInfo, GpuProcessInfo};
use super::provider::GpuProvider;

pub struct NvidiaProvider {
    is_available: bool,
    uuid_to_index: HashMap<String, u32>,
}

impl NvidiaProvider {
    pub fn new() -> Self {
        let is_available = Command::new("nvidia-smi")
            .arg("-L")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        Self {
            is_available,
            uuid_to_index: HashMap::new(),
        }
    }
}

impl GpuProvider for NvidiaProvider {
    fn available(&self) -> bool {
        self.is_available
    }

    fn list_devices(&mut self) -> anyhow::Result<Vec<GpuDeviceInfo>> {
        if !self.is_available {
            return Ok(vec![]);
        }

        let output = Command::new("nvidia-smi")
            .args([
                "--query-gpu=index,uuid,name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw,fan.speed",
                "--format=csv,noheader,nounits",
            ])
            .output()?;

        if !output.status.success() {
            anyhow::bail!("nvidia-smi failed");
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut devices = Vec::new();
        self.uuid_to_index.clear();

        for line in stdout.lines() {
            let fields: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if fields.len() < 7 {
                continue;
            }

            let index: u32 = fields[0].parse().unwrap_or(0);
            let uuid = fields[1].to_string();
            let name = fields[2].to_string();
            let utilization: f32 = fields[3].parse().unwrap_or(0.0);
            let mem_used_mib: f64 = fields[4].parse().unwrap_or(0.0);
            let mem_total_mib: f64 = fields[5].parse().unwrap_or(0.0);
            let temp: Option<u32> = fields[6].parse().ok();
            let power: Option<f32> = fields.get(7).and_then(|s| s.parse().ok());
            let fan: Option<u32> = fields.get(8).and_then(|s| s.parse().ok());

            self.uuid_to_index.insert(uuid, index);

            devices.push(GpuDeviceInfo {
                index,
                name,
                utilization,
                memory_used_bytes: (mem_used_mib * 1024.0 * 1024.0) as u64,
                memory_total_bytes: (mem_total_mib * 1024.0 * 1024.0) as u64,
                temperature_c: temp,
                power_watts: power,
                fan_percent: fan,
            });
        }

        Ok(devices)
    }

    fn list_processes(&mut self) -> anyhow::Result<Vec<GpuProcessInfo>> {
        if !self.is_available {
            return Ok(vec![]);
        }

        let output = Command::new("nvidia-smi")
            .args([
                "--query-compute-apps=gpu_uuid,pid,used_memory",
                "--format=csv,noheader,nounits",
            ])
            .output()?;

        if !output.status.success() {
            return Ok(vec![]);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut procs = Vec::new();

        for line in stdout.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if fields.len() < 3 {
                continue;
            }

            let uuid = fields[0];
            let pid: i32 = match fields[1].parse() {
                Ok(p) => p,
                Err(_) => continue,
            };
            let mem_mib: f64 = fields[2].parse().unwrap_or(0.0);
            let gpu_index = self.uuid_to_index.get(uuid).copied().unwrap_or(0);

            procs.push(GpuProcessInfo {
                pid,
                gpu_index,
                used_gpu_memory_bytes: (mem_mib * 1024.0 * 1024.0) as u64,
            });
        }

        Ok(procs)
    }
}
