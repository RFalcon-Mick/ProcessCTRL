use crate::app::state::{App, DetailField, Mode, SortKey, SIGNAL_OPTIONS};
use crate::model::process::IoClass;
use crate::sys::{cgroup, priority};

impl App {
    pub fn enter_detail(&mut self) {
        if self.selected_process().is_some() {
            self.mode = Mode::Detail;
            self.detail_focus = DetailField::Nice;
            self.detail_cpu_history.clear();
            self.detail_mem_history.clear();
            self.detail_io_read_history.clear();
            self.detail_io_write_history.clear();
            self.detail_gpu_history.clear();
            // Reset pending adjustments
            self.pending_nice = None;
            self.pending_io_class = None;
            self.pending_mem_high = None;
            self.pending_mem_max = None;
            // Clear any leftover status
            self.status_msg = None;
            self.confirm_flash = None;
        }
    }

    pub fn exit_detail(&mut self) {
        self.mode = Mode::List;
        self.sort_changed = true;
        self.tracked_pid = None;
        self.pending_nice = None;
        self.pending_io_class = None;
        self.pending_mem_high = None;
        self.pending_mem_max = None;
    }

    pub fn enter_search(&mut self) {
        self.mode = Mode::Search;
        self.search_query.clear();
    }

    pub fn exit_search(&mut self) {
        self.mode = Mode::List;
        self.search_query.clear();
        self.update_filter();
    }

    pub fn apply_search(&mut self) {
        self.mode = Mode::List;
        self.update_filter();
        self.selected_index = 0;
    }

    pub fn enter_signal(&mut self) {
        if self.selected_process().is_some() {
            self.mode = Mode::Signal;
            self.signal_index = 0;
        }
    }

    pub fn exit_signal(&mut self) {
        self.mode = Mode::List;
    }

    pub fn send_selected_signal(&mut self) {
        if let Some(pid) = self.selected_pid() {
            let (sig, name) = SIGNAL_OPTIONS[self.signal_index];
            match priority::send_signal(pid, sig) {
                Ok(_) => self.set_success(format!("✓ Sent {} to PID {}", name, pid)),
                Err(e) => self.set_error(format!("✗ Failed: {}", e)),
            }
        }
        self.mode = Mode::List;
    }

    pub fn cycle_sort(&mut self, key: SortKey) {
        if self.sort_by == key {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_by = key;
            self.sort_ascending = false;
        }
        // Tell tick() to reset selection to index 0
        self.sort_changed = true;
        self.selected_index = 0;
        self.tracked_pid = None;
    }

    /// Freeze (SIGSTOP) the selected process and pin it to list top
    fn freeze_process(&mut self, pid: i32) {
        if self.frozen_pids.contains(&pid) {
            return;
        }
        match priority::send_signal(pid, 19) {
            Ok(_) => {
                self.frozen_pids.insert(pid);
                self.set_success(format!("✓ Frozen PID {} (SIGSTOP)", pid));
            }
            Err(e) => self.set_error(format!("✗ Freeze failed: {}", e)),
        }
    }

    /// Unfreeze (SIGCONT) the selected process
    fn unfreeze_process(&mut self, pid: i32) {
        if !self.frozen_pids.contains(&pid) {
            return;
        }
        match priority::send_signal(pid, 18) {
            Ok(_) => {
                self.frozen_pids.remove(&pid);
                self.set_success(format!("✓ Resumed PID {} (SIGCONT)", pid));
            }
            Err(e) => self.set_error(format!("✗ Resume failed: {}", e)),
        }
    }

    // --- Pending adjustment methods (modify pending, do NOT apply) ---

    pub fn detail_adjust_left(&mut self) {
        // Clear status while user is editing
        self.status_msg = None;
        self.confirm_flash = None;

        match self.detail_focus {
            DetailField::Freeze | DetailField::Terminate => {} // action buttons, no adjust
            DetailField::Nice => {
                let current = self.pending_nice
                    .or_else(|| self.selected_process().map(|p| p.nice))
                    .unwrap_or(0);
                self.pending_nice = Some((current - 1).clamp(-20, 19));
            }
            DetailField::IoClass => {
                let current = self.pending_io_class
                    .or_else(|| self.selected_process().map(|p| p.io_class))
                    .unwrap_or(IoClass::None);
                self.pending_io_class = Some(match current {
                    IoClass::None => IoClass::Realtime(4),
                    IoClass::Realtime(_) => IoClass::Idle,
                    IoClass::Idle => IoClass::BestEffort(4),
                    IoClass::BestEffort(_) => IoClass::None,
                });
            }
            DetailField::IoLevel => {
                let current = self.pending_io_class
                    .or_else(|| self.selected_process().map(|p| p.io_class))
                    .unwrap_or(IoClass::None);
                self.pending_io_class = Some(match current {
                    IoClass::BestEffort(l) => IoClass::BestEffort(l.saturating_sub(1)),
                    IoClass::Realtime(l) => IoClass::Realtime(l.saturating_sub(1)),
                    other => other,
                });
            }
            DetailField::MemHigh => {
                let current = self.pending_mem_high
                    .or_else(|| self.selected_process().and_then(|p| p.cgroup_mem_high))
                    .unwrap_or(0);
                let step: u64 = 64 * 1024 * 1024;
                self.pending_mem_high = Some(current.saturating_sub(step));
            }
            DetailField::MemMax => {
                let current = self.pending_mem_max
                    .or_else(|| self.selected_process().and_then(|p| p.cgroup_mem_max))
                    .unwrap_or(0);
                let step: u64 = 64 * 1024 * 1024;
                self.pending_mem_max = Some(current.saturating_sub(step));
            }
        }
    }

    pub fn detail_adjust_right(&mut self) {
        // Clear status while user is editing
        self.status_msg = None;
        self.confirm_flash = None;

        match self.detail_focus {
            DetailField::Freeze | DetailField::Terminate => {} // action buttons, no adjust
            DetailField::Nice => {
                let current = self.pending_nice
                    .or_else(|| self.selected_process().map(|p| p.nice))
                    .unwrap_or(0);
                self.pending_nice = Some((current + 1).clamp(-20, 19));
            }
            DetailField::IoClass => {
                let current = self.pending_io_class
                    .or_else(|| self.selected_process().map(|p| p.io_class))
                    .unwrap_or(IoClass::None);
                self.pending_io_class = Some(match current {
                    IoClass::None => IoClass::BestEffort(4),
                    IoClass::BestEffort(_) => IoClass::Idle,
                    IoClass::Idle => IoClass::Realtime(4),
                    IoClass::Realtime(_) => IoClass::None,
                });
            }
            DetailField::IoLevel => {
                let current = self.pending_io_class
                    .or_else(|| self.selected_process().map(|p| p.io_class))
                    .unwrap_or(IoClass::None);
                self.pending_io_class = Some(match current {
                    IoClass::BestEffort(l) => IoClass::BestEffort((l + 1).min(7)),
                    IoClass::Realtime(l) => IoClass::Realtime((l + 1).min(7)),
                    other => other,
                });
            }
            DetailField::MemHigh => {
                let current = self.pending_mem_high
                    .or_else(|| self.selected_process().and_then(|p| p.cgroup_mem_high))
                    .unwrap_or(0);
                let step: u64 = 64 * 1024 * 1024;
                self.pending_mem_high = Some(current.saturating_add(step));
            }
            DetailField::MemMax => {
                let current = self.pending_mem_max
                    .or_else(|| self.selected_process().and_then(|p| p.cgroup_mem_max))
                    .unwrap_or(0);
                let step: u64 = 64 * 1024 * 1024;
                self.pending_mem_max = Some(current.saturating_add(step));
            }
        }
    }

    /// Apply pending adjustments on Enter, or execute action buttons
    pub fn detail_apply(&mut self) {
        // Handle action buttons first
        match self.detail_focus {
            DetailField::Freeze => {
                let pid = match self.selected_pid() {
                    Some(pid) => pid,
                    None => return,
                };
                if self.frozen_pids.contains(&pid) {
                    self.unfreeze_process(pid);
                } else {
                    self.freeze_process(pid);
                }
                return;
            }
            DetailField::Terminate => {
                let pid = match self.selected_pid() {
                    Some(pid) => pid,
                    None => return,
                };
                match priority::send_signal(pid, 15) {
                    Ok(_) => {
                        self.frozen_pids.remove(&pid);
                        self.set_success(format!("✓ Terminated PID {} (SIGTERM)", pid));
                        self.exit_detail();
                    }
                    Err(e) => self.set_error(format!("✗ Terminate failed: {}", e)),
                }
                return;
            }
            _ => {} // pending adjustments handled below
        }

        let pid = match self.selected_pid() {
            Some(pid) => pid,
            None => return,
        };

        let has_any = self.pending_nice.is_some()
            || self.pending_io_class.is_some()
            || self.pending_mem_high.is_some()
            || self.pending_mem_max.is_some();

        if !has_any {
            return;
        }

        let mut errors = Vec::new();
        let mut successes = Vec::new();

        // Apply nice
        if let Some(nice) = self.pending_nice {
            match priority::set_nice(pid, nice) {
                Ok(_) => successes.push(format!("nice={}", nice)),
                Err(e) => errors.push(format!("nice: {}", e)),
            }
        }

        // Apply IO class/level
        if let Some(io_class) = self.pending_io_class {
            match priority::set_ioprio(pid, &io_class) {
                Ok(_) => successes.push(format!("io={}", io_class)),
                Err(e) => errors.push(format!("io: {}", e)),
            }
        }

        // Apply memory high
        if let Some(mem_high) = self.pending_mem_high {
            let limit = if mem_high == 0 { None } else { Some(mem_high) };
            match cgroup::set_memory_limit(pid, limit, None) {
                Ok(_) => successes.push(format!(
                    "mem.high={}",
                    crate::utils::format::format_mem_limit(limit)
                )),
                Err(e) => errors.push(format!("mem.high: {}", e)),
            }
        }

        // Apply memory max
        if let Some(mem_max) = self.pending_mem_max {
            let limit = if mem_max == 0 { None } else { Some(mem_max) };
            match cgroup::set_memory_limit(pid, None, limit) {
                Ok(_) => successes.push(format!(
                    "mem.max={}",
                    crate::utils::format::format_mem_limit(limit)
                )),
                Err(e) => errors.push(format!("mem.max: {}", e)),
            }
        }

        // Build result message
        if errors.is_empty() {
            self.set_success(format!("✓ Applied: {}", successes.join(", ")));
        } else if successes.is_empty() {
            self.set_error(format!("✗ Failed: {}", errors.join("; ")));
        } else {
            self.set_error(format!(
                "✓ {} | ✗ {}",
                successes.join(", "),
                errors.join("; ")
            ));
        }

        // Clear pending after apply
        self.pending_nice = None;
        self.pending_io_class = None;
        self.pending_mem_high = None;
        self.pending_mem_max = None;
    }
}
