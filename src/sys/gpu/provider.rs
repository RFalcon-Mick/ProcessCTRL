use super::model::{GpuDeviceInfo, GpuProcessInfo};

pub trait GpuProvider {
    fn available(&self) -> bool;
    fn list_devices(&mut self) -> anyhow::Result<Vec<GpuDeviceInfo>>;
    fn list_processes(&mut self) -> anyhow::Result<Vec<GpuProcessInfo>>;
}
