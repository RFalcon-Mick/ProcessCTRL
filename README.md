<p align="center">
  <h1 align="center">ProcessCTRL</h1>
  <p align="center">
    <strong>A modern, terminal-based Linux process manager and resource controller</strong>
  </p>
  <p align="center">
    <a href="#features">Features</a> •
    <a href="#installation">Installation</a> •
    <a href="#usage">Usage</a> •
    <a href="#keybindings">Keybindings</a> •
    <a href="#architecture">Architecture</a> •
    <a href="#license">License</a>
  </p>
</p>

---

**ProcessCTRL** is a high-performance TUI (Terminal User Interface) application written in Rust for real-time Linux process monitoring and resource control. It provides an intuitive dashboard with live CPU, memory, disk I/O, and GPU metrics, along with powerful per-process resource management capabilities including CPU priority tuning, I/O scheduling, cgroup memory limits, and signal dispatch.

Built with [Ratatui](https://ratatui.rs/) and a Catppuccin-inspired color theme, ProcessCTRL delivers a visually polished experience directly in your terminal.

## Features

### Real-Time System Dashboard
- **CPU Usage** — Global and per-core utilization with color-coded gauge
- **Memory Usage** — Used/total with percentage, live gauge visualization
- **Disk I/O** — Aggregate read/write throughput rates
- **GPU Monitoring** — NVIDIA GPU utilization, temperature, and per-process VRAM usage (via `nvidia-smi`)

### Process Management
- **Interactive Process Table** — Sortable by CPU, memory, I/O read, I/O write, PID, or name
- **Process Search** — Real-time fuzzy filtering by process name
- **Signal Dispatch** — Send `SIGTERM`, `SIGKILL`, `SIGSTOP`, `SIGCONT`, `SIGHUP`, `SIGINT` via popup selector
- **Process Freeze** — One-click `SIGSTOP` with frozen process pinning to list top

### Per-Process Resource Control (Detail View)
- **CPU Priority (nice)** — Adjust nice value from -20 to 19
- **I/O Scheduling Class** — Set ionice class: Realtime, Best-Effort, Idle (with priority level 0–7)
- **cgroup Memory Limits** — Configure `memory.high` and `memory.max` soft/hard limits via cgroup v2/v1
- **Live Sparkline Charts** — Per-process CPU, memory, I/O read/write, and GPU history graphs

### Design
- **Catppuccin-Inspired Theme** — Carefully chosen accent colors for readability and aesthetics
- **Zero Dependencies on External Tools** — Reads directly from `/proc`, `/sys/fs/cgroup`, and `libc` syscalls
- **Lightweight** — Minimal resource footprint; single static binary

## Screenshots

> *Coming soon — run `processctrl` in a modern terminal emulator for the full experience.*

## Requirements

- **Operating System:** Linux (kernel 4.x+)
- **Rust Toolchain:** 1.70+ (2021 edition)
- **Optional:** NVIDIA GPU drivers + `nvidia-smi` for GPU monitoring
- **Permissions:** Root or `CAP_SYS_NICE` / `CAP_SYS_RESOURCE` for priority and cgroup operations

## Installation

### From Source

```bash
git clone https://github.com/RFalcon-Mick/ProcessCTRL.git
cd ProcessCTRL
cargo build --release
```

The binary will be located at `target/release/processctrl`.

### Run Directly

```bash
cargo run --release
```

### Install System-Wide

```bash
sudo cp target/release/processctrl /usr/local/bin/
```

## Usage

```bash
# Run with default settings (requires terminal with 256-color support)
processctrl

# Run with elevated privileges for full resource control
sudo processctrl
```

ProcessCTRL launches into the **List View** showing all system processes with a dashboard of global resource metrics at the top.

## Keybindings

### List View (Main Screen)

| Key | Action |
|---|---|
| `↑` / `k` | Move selection up |
| `↓` / `j` | Move selection down |
| `PgUp` / `PgDn` | Page up / down |
| `Home` / `End` | Jump to first / last process |
| `Enter` | Open process detail view |
| `/` | Enter search mode |
| `1` | Sort by CPU usage |
| `2` | Sort by memory usage |
| `3` | Sort by I/O read rate |
| `4` | Sort by PID |
| `K` | Open signal dispatch popup |
| `r` | Force refresh |
| `q` / `Esc` | Quit |
| `Ctrl+C` | Force quit (any mode) |

### Detail View

| Key | Action |
|---|---|
| `↑` / `↓` | Navigate control fields |
| `←` / `→` | Adjust selected value |
| `Enter` | Apply pending changes / Execute action |
| `K` | Send signal to process |
| `q` / `Esc` | Return to list view |

### Search Mode

| Key | Action |
|---|---|
| *Type* | Filter processes by name |
| `Enter` | Apply filter and return to list |
| `Esc` | Cancel search |

### Signal Popup

| Key | Action |
|---|---|
| `↑` / `↓` | Select signal |
| `Enter` | Send selected signal |
| `q` / `Esc` | Cancel |

## Architecture

```
processctrl/
├── src/
│   ├── main.rs              # Entry point, terminal setup, event loop
│   ├── app/
│   │   ├── state.rs          # Application state (App struct, modes, sort keys)
│   │   ├── actions.rs         # State mutations (enter/exit modes, apply changes)
│   │   └── event.rs           # Keyboard event handling and dispatch
│   ├── model/
│   │   └── process.rs         # ProcessInfo data model, IoClass enum
│   ├── sys/
│   │   ├── cpu.rs             # /proc/stat CPU statistics reader
│   │   ├── memory.rs          # /proc/meminfo memory statistics reader
│   │   ├── io.rs              # /proc/diskstats I/O throughput calculator
│   │   ├── process.rs         # /proc/<pid>/ process scanner
│   │   ├── priority.rs        # nice(2), ioprio_set(2), kill(2) syscall wrappers
│   │   ├── cgroup.rs          # cgroup v1/v2 memory limit controller
│   │   └── gpu/
│   │       ├── mod.rs          # GPU provider factory
│   │       ├── model.rs        # GPU data models
│   │       ├── nvidia.rs       # NVIDIA GPU provider (nvidia-smi)
│   │       └── provider.rs     # GPU provider trait
│   ├── ui/
│   │   ├── mod.rs             # Top-level draw dispatcher
│   │   ├── theme.rs           # Catppuccin-inspired color palette
│   │   ├── layout.rs          # Responsive layout constraints
│   │   ├── dashboard.rs       # CPU/MEM/IO/GPU gauge widgets
│   │   ├── process_table.rs   # Sortable process list table
│   │   ├── detail.rs          # Per-process detail & control panel
│   │   ├── gpu.rs             # GPU dashboard widget
│   │   └── footer.rs          # Context-sensitive help bar
│   └── utils/
│       └── format.rs          # Human-readable byte/rate formatters
└── Cargo.toml
```

### Key Design Decisions

- **Direct `/proc` and `/sys` Access** — No dependency on external monitoring tools; all system data is read from the Linux virtual filesystem for maximum performance and minimal overhead.
- **cgroup v1/v2 Dual Support** — Automatic detection and seamless fallback for memory limit management across different kernel configurations.
- **Trait-Based GPU Abstraction** — The `GpuProvider` trait enables pluggable GPU backends; currently ships with NVIDIA support via `nvidia-smi`, with a no-op fallback for systems without discrete GPUs.
- **Deferred Apply Pattern** — In the detail view, resource adjustments (nice, ionice, cgroup limits) are staged as pending changes and applied atomically on `Enter`, preventing accidental modifications.
- **1-Second Tick Cycle** — Process data refreshes every second with delta-based CPU and I/O rate calculations for accurate real-time metrics.

## Dependencies

| Crate | Purpose |
|---|---|
| [ratatui](https://crates.io/crates/ratatui) `0.29` | Terminal UI framework |
| [crossterm](https://crates.io/crates/crossterm) `0.28` | Cross-platform terminal manipulation |
| [libc](https://crates.io/crates/libc) `0.2` | POSIX syscall bindings (nice, ioprio, kill) |
| [anyhow](https://crates.io/crates/anyhow) `1` | Ergonomic error handling |

## Contributing

Contributions are welcome! Please open an issue or submit a pull request on [GitHub](https://github.com/RFalcon-Mick/ProcessCTRL).

## Authors

**Darjeeling_Teabag** — [AIVARC STUDIO](https://github.com/RFalcon-Mick)

## License

This project is open source. See the repository for license details.

---

<p align="center">
  <sub>Built with 🦀 Rust and ❤️ by AIVARC STUDIO</sub>
</p>
