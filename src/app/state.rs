use std::collections::HashSet;
use crate::sys::cpu::CpuStats;
use crate::sys::io::DiskStats;
use crate::sys::memory::MemInfo;
use crate::sys::process::ProcessScanner;
use crate::model::process::{ProcessInfo, IoClass};
use crate::sys::gpu::model::{GpuDeviceInfo, GpuProcessInfo};
use crate::sys::gpu::provider::GpuProvider;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    List,
    Detail,
    Search,
    Signal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SortKey {
    Cpu,
    Mem,
    IoRead,
    IoWrite,
    Pid,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DetailField {
    Nice,
    IoClass,
    IoLevel,
    MemHigh,
    MemMax,
    Freeze,
    Terminate,
}

impl DetailField {
    pub fn next(&self) -> Self {
        match self {
            Self::Nice => Self::IoClass,
            Self::IoClass => Self::IoLevel,
            Self::IoLevel => Self::MemHigh,
            Self::MemHigh => Self::MemMax,
            Self::MemMax => Self::Freeze,
            Self::Freeze => Self::Terminate,
            Self::Terminate => Self::Nice,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Self::Nice => Self::Terminate,
            Self::IoClass => Self::Nice,
            Self::IoLevel => Self::IoClass,
            Self::MemHigh => Self::IoLevel,
            Self::MemMax => Self::MemHigh,
            Self::Freeze => Self::MemMax,
            Self::Terminate => Self::Freeze,
        }
    }

    /// Whether this field is an action button (Enter to execute immediately)
    pub fn is_action(&self) -> bool {
        matches!(self, Self::Freeze | Self::Terminate)
    }
}

pub const SIGNAL_OPTIONS: &[(i32, &str)] = &[
    (15, "SIGTERM"),
    (9, "SIGKILL"),
    (19, "SIGSTOP"),
    (18, "SIGCONT"),
    (1, "SIGHUP"),
    (2, "SIGINT"),
];

pub struct App {
    pub mode: Mode,
    pub processes: Vec<ProcessInfo>,
    pub filtered_indices: Vec<usize>,
    pub selected_index: usize,
    pub tracked_pid: Option<i32>,
    pub sort_by: SortKey,
    pub sort_ascending: bool,
    pub search_query: String,
    pub detail_focus: DetailField,
    pub signal_index: usize,

    // Global stats
    pub cpu_usage: f32,
    pub per_cpu_usage: Vec<f32>,
    pub mem_info: MemInfo,
    pub disk_read_rate: f64,
    pub disk_write_rate: f64,

    // Sparkline history
    pub cpu_history: Vec<u64>,
    pub mem_history: Vec<u64>,

    // Detail page per-process sparkline
    pub detail_cpu_history: Vec<u64>,
    pub detail_mem_history: Vec<u64>,
    pub detail_io_read_history: Vec<u64>,
    pub detail_io_write_history: Vec<u64>,

    // Internal
    pub scanner: ProcessScanner,
    pub prev_cpu_stats: Option<CpuStats>,
    pub prev_disk_stats: Option<DiskStats>,

    // Status message
    pub status_msg: Option<(String, std::time::Instant)>,

    // Confirmation flash (true = success, false = error)
    pub confirm_flash: Option<(bool, std::time::Instant)>,

    // Pending adjustments (deferred apply on Enter)
    pub pending_nice: Option<i32>,
    pub pending_io_class: Option<IoClass>,
    pub pending_mem_high: Option<u64>,  // 0 = unlimited/"max"
    pub pending_mem_max: Option<u64>,   // 0 = unlimited/"max"

    // Frozen (SIGSTOP) processes — pinned to top of list
    pub frozen_pids: HashSet<i32>,

    // Flag: when true, tick() will NOT restore PID-based selection
    pub sort_changed: bool,

    // GPU monitoring
    pub gpu_devices: Vec<GpuDeviceInfo>,
    pub gpu_processes: Vec<GpuProcessInfo>,
    pub gpu_provider: Box<dyn GpuProvider>,
    pub gpu_history: Vec<u64>,
    pub detail_gpu_history: Vec<u64>,

    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            mode: Mode::List,
            processes: Vec::new(),
            filtered_indices: Vec::new(),
            selected_index: 0,
            tracked_pid: None,
            sort_by: SortKey::Cpu,
            sort_ascending: false,
            search_query: String::new(),
            detail_focus: DetailField::Nice,
            signal_index: 0,
            cpu_usage: 0.0,
            per_cpu_usage: Vec::new(),
            mem_info: MemInfo::default(),
            disk_read_rate: 0.0,
            disk_write_rate: 0.0,
            cpu_history: Vec::new(),
            mem_history: Vec::new(),
            detail_cpu_history: Vec::new(),
            detail_mem_history: Vec::new(),
            detail_io_read_history: Vec::new(),
            detail_io_write_history: Vec::new(),
            scanner: ProcessScanner::new(),
            prev_cpu_stats: None,
            prev_disk_stats: None,
            status_msg: None,
            confirm_flash: None,
            pending_nice: None,
            pending_io_class: None,
            pending_mem_high: None,
            pending_mem_max: None,
            frozen_pids: HashSet::new(),
            sort_changed: false,
            gpu_devices: Vec::new(),
            gpu_processes: Vec::new(),
            gpu_provider: crate::sys::gpu::create_provider(),
            gpu_history: Vec::new(),
            detail_gpu_history: Vec::new(),
            should_quit: false,
        }
    }

    pub fn selected_process(&self) -> Option<&ProcessInfo> {
        self.filtered_indices
            .get(self.selected_index)
            .and_then(|&idx| self.processes.get(idx))
    }

    pub fn selected_pid(&self) -> Option<i32> {
        self.selected_process().map(|p| p.pid)
    }

    pub fn set_success(&mut self, msg: String) {
        self.status_msg = Some((msg, std::time::Instant::now()));
        self.confirm_flash = Some((true, std::time::Instant::now()));
    }

    pub fn set_error(&mut self, msg: String) {
        self.status_msg = Some((msg, std::time::Instant::now()));
        self.confirm_flash = Some((false, std::time::Instant::now()));
    }

    pub fn tick(&mut self) {
        // Remember currently selected PID before re-scan
        let prev_selected_pid = self.selected_process().map(|p| p.pid)
            .or(self.tracked_pid);

        // Track whether we had previous CPU stats (for first-tick sort fix)
        let had_prev_cpu = self.prev_cpu_stats.is_some();

        // Read CPU stats
        let cpu_stats = crate::sys::cpu::read_cpu_stats().ok();

        // Calculate global CPU usage
        if let (Some(prev), Some(curr)) = (&self.prev_cpu_stats, &cpu_stats) {
            self.cpu_usage = crate::sys::cpu::calc_cpu_usage(&prev.total, &curr.total);
            self.per_cpu_usage = prev
                .per_cpu
                .iter()
                .zip(curr.per_cpu.iter())
                .map(|(p, c)| crate::sys::cpu::calc_cpu_usage(p, c))
                .collect();
        }

        // Read memory info
        if let Ok(mem) = crate::sys::memory::read_meminfo() {
            self.mem_info = mem;
        }

        // Read disk stats
        let disk_stats = crate::sys::io::read_disk_stats().ok();
        if let (Some(prev), Some(curr)) = (&self.prev_disk_stats, &disk_stats) {
            let (r, w) = crate::sys::io::calc_io_rate(prev, curr, 1.0);
            self.disk_read_rate = r;
            self.disk_write_rate = w;
        }

        // Scan processes
        let total_cpu = cpu_stats.as_ref().map(|s| s.total.total()).unwrap_or(0);
        self.processes = self.scanner.scan(total_cpu, 1.0);

        // GPU update
        if let Ok(devices) = self.gpu_provider.list_devices() {
            self.gpu_devices = devices;
        }
        if let Ok(procs) = self.gpu_provider.list_processes() {
            self.gpu_processes = procs;
        }

        // Merge GPU process info into process list
        for proc in &mut self.processes {
            proc.gpu_memory_bytes = None;
            proc.gpu_index = None;
            if let Some(gpu_proc) = self.gpu_processes.iter().find(|g| g.pid == proc.pid) {
                proc.gpu_memory_bytes = Some(gpu_proc.used_gpu_memory_bytes);
                proc.gpu_index = Some(gpu_proc.gpu_index);
            }
        }

        // Sort
        self.sort_processes();

        // Update filter
        self.update_filter();

        // Restore selection by PID to prevent flickering (unless sort just changed)
        if self.sort_changed {
            self.selected_index = 0;
            self.sort_changed = false;
        } else if let Some(pid) = prev_selected_pid {
            if let Some(new_idx) = self.filtered_indices.iter().position(|&idx| {
                self.processes.get(idx).map(|p| p.pid) == Some(pid)
            }) {
                self.selected_index = new_idx;
            }
        }

        // Clamp selection
        if !self.filtered_indices.is_empty() {
            self.selected_index = self.selected_index.min(self.filtered_indices.len() - 1);
        } else {
            self.selected_index = 0;
        }

        // Update tracked PID
        self.tracked_pid = self.selected_process().map(|p| p.pid);

        // Update history (keep last 60 samples = 60s at 1s tick)
        self.cpu_history.push(self.cpu_usage as u64);
        if self.cpu_history.len() > 60 {
            self.cpu_history.remove(0);
        }

        self.mem_history.push(self.mem_info.usage_percent() as u64);
        if self.mem_history.len() > 60 {
            self.mem_history.remove(0);
        }

        // GPU utilization history
        let avg_gpu = if self.gpu_devices.is_empty() {
            0
        } else {
            (self.gpu_devices.iter().map(|d| d.utilization).sum::<f32>()
                / self.gpu_devices.len() as f32) as u64
        };
        self.gpu_history.push(avg_gpu);
        if self.gpu_history.len() > 60 {
            self.gpu_history.remove(0);
        }

        // Update detail sparklines
        if self.mode == Mode::Detail {
            let detail_vals = self.selected_process().map(|p| {
                (p.cpu_usage as u64,
                 (p.mem_rss / 1024 / 1024) as u64,
                 (p.io_read_rate / 1024.0) as u64,
                 (p.io_write_rate / 1024.0) as u64)
            });
            if let Some((cpu_val, mem_val, io_r, io_w)) = detail_vals {
                self.detail_cpu_history.push(cpu_val);
                if self.detail_cpu_history.len() > 60 {
                    self.detail_cpu_history.remove(0);
                }
                self.detail_mem_history.push(mem_val);
                if self.detail_mem_history.len() > 60 {
                    self.detail_mem_history.remove(0);
                }
                self.detail_io_read_history.push(io_r);
                if self.detail_io_read_history.len() > 60 {
                    self.detail_io_read_history.remove(0);
                }
                self.detail_io_write_history.push(io_w);
                if self.detail_io_write_history.len() > 60 {
                    self.detail_io_write_history.remove(0);
                }

                // GPU memory in detail
                let gpu_mem = self.selected_process()
                    .and_then(|p| p.gpu_memory_bytes)
                    .map(|b| b / 1024 / 1024)
                    .unwrap_or(0);
                self.detail_gpu_history.push(gpu_mem);
                if self.detail_gpu_history.len() > 60 {
                    self.detail_gpu_history.remove(0);
                }
            }
        }

        // Save stats for next delta
        self.prev_cpu_stats = cpu_stats;
        self.prev_disk_stats = disk_stats;

        // On first tick with real CPU data, force sort reset on next tick
        if !had_prev_cpu && self.prev_cpu_stats.is_some() {
            self.sort_changed = true;
        }

        // Clear old status messages after 3 seconds
        if let Some((_, time)) = &self.status_msg {
            if time.elapsed() > std::time::Duration::from_secs(3) {
                self.status_msg = None;
            }
        }

        // Clear confirmation flash after 500ms
        if let Some((_, time)) = &self.confirm_flash {
            if time.elapsed() > std::time::Duration::from_millis(500) {
                self.confirm_flash = None;
            }
        }
    }

    fn sort_processes(&mut self) {
        let ascending = self.sort_ascending;
        let frozen = &self.frozen_pids;
        self.processes.sort_by(|a, b| {
            // Frozen processes always come first
            let a_frozen = frozen.contains(&a.pid);
            let b_frozen = frozen.contains(&b.pid);
            if a_frozen && !b_frozen {
                return std::cmp::Ordering::Less;
            }
            if !a_frozen && b_frozen {
                return std::cmp::Ordering::Greater;
            }

            let ord = match self.sort_by {
                SortKey::Cpu => a
                    .cpu_usage
                    .partial_cmp(&b.cpu_usage)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Mem => a.mem_rss.cmp(&b.mem_rss),
                SortKey::IoRead => a
                    .io_read_rate
                    .partial_cmp(&b.io_read_rate)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::IoWrite => a
                    .io_write_rate
                    .partial_cmp(&b.io_write_rate)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Pid => a.pid.cmp(&b.pid),
                SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            };
            if ascending {
                ord
            } else {
                ord.reverse()
            }
        });
    }

    pub fn update_filter(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_indices = (0..self.processes.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered_indices = self
                .processes
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.name.to_lowercase().contains(&query)
                        || p.pid.to_string().contains(&query)
                })
                .map(|(i, _)| i)
                .collect();
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if !self.filtered_indices.is_empty()
            && self.selected_index < self.filtered_indices.len() - 1
        {
            self.selected_index += 1;
        }
    }

    pub fn page_up(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(20);
    }

    pub fn page_down(&mut self) {
        if !self.filtered_indices.is_empty() {
            self.selected_index =
                (self.selected_index + 20).min(self.filtered_indices.len() - 1);
        }
    }
}
