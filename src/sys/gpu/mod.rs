pub mod model;
pub mod provider;
pub mod nvidia;

pub use self::model::{GpuDeviceInfo, GpuProcessInfo};

use self::provider::GpuProvider;
use self::nvidia::NvidiaProvider;

struct NoGpuProvider;

impl GpuProvider for NoGpuProvider {
    fn available(&self) -> bool { false }
    fn list_devices(&mut self) -> anyhow::Result<Vec<GpuDeviceInfo>> { Ok(vec![]) }
    fn list_processes(&mut self) -> anyhow::Result<Vec<GpuProcessInfo>> { Ok(vec![]) }
}

pub fn create_provider() -> Box<dyn GpuProvider> {
    let nv = NvidiaProvider::new();
    if nv.available() {
        Box::new(nv)
    } else {
        Box::new(NoGpuProvider)
    }
}
