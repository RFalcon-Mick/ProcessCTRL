#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: i32,
    pub name: String,
    pub user: String,
    pub state: char,
    pub cpu_usage: f32,
    pub mem_rss: u64,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub io_read_rate: f64,
    pub io_write_rate: f64,
    pub nice: i32,
    pub io_class: IoClass,
    pub cgroup_mem_high: Option<u64>,
    pub cgroup_mem_max: Option<u64>,
    pub gpu_memory_bytes: Option<u64>,
    pub gpu_index: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IoClass {
    None,
    Realtime(u8),
    BestEffort(u8),
    Idle,
}

impl std::fmt::Display for IoClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IoClass::None => write!(f, "none"),
            IoClass::Realtime(l) => write!(f, "RT/{}", l),
            IoClass::BestEffort(l) => write!(f, "BE/{}", l),
            IoClass::Idle => write!(f, "idle"),
        }
    }
}

impl IoClass {
    pub fn class_num(&self) -> i32 {
        match self {
            IoClass::None => 0,
            IoClass::Realtime(_) => 1,
            IoClass::BestEffort(_) => 2,
            IoClass::Idle => 3,
        }
    }

    pub fn level(&self) -> u8 {
        match self {
            IoClass::Realtime(l) | IoClass::BestEffort(l) => *l,
            _ => 0,
        }
    }

    pub fn from_raw(class: i32, data: i32) -> Self {
        match class {
            1 => IoClass::Realtime(data.clamp(0, 7) as u8),
            2 => IoClass::BestEffort(data.clamp(0, 7) as u8),
            3 => IoClass::Idle,
            _ => IoClass::None,
        }
    }
}
