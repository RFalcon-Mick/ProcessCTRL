#[derive(Debug, Clone, Default)]
pub struct GpuDeviceInfo {
    pub index: u32,
    pub name: String,
    pub utilization: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub temperature_c: Option<u32>,
    pub power_watts: Option<f32>,
    pub fan_percent: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct GpuProcessInfo {
    pub pid: i32,
    pub gpu_index: u32,
    pub used_gpu_memory_bytes: u64,
}
