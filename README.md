# ProcessCTRL

ProcessCTRL is a Linux terminal UI for monitoring processes and applying a focused set of resource-control operations from the shell.

It combines a live system dashboard, a process list, a per-process detail view, signal management, priority controls, and cgroup-based memory limits in a single TUI application.

## Highlights

- Live CPU, memory, disk I/O, and GPU overview
- Process table with PID, name, CPU, memory, I/O, user, nice, and I/O priority
- Per-process detail screen with short history charts
- Signal sending for `SIGTERM`, `SIGKILL`, `SIGSTOP`, `SIGCONT`, `SIGHUP`, and `SIGINT`
- Nice and ionice adjustment
- cgroup memory limit control for `memory.high` and `memory.max`
- Frozen processes pinned to the top of the list

## Platform Support

- Linux only
- NVIDIA GPU monitoring when `nvidia-smi` is available
- cgroup v2 and cgroup v1 memory-controller support

There is no macOS or Windows support.

## Install

### From GitHub Releases

Download the artifact that matches your distro and architecture from Releases.

Available release formats:

- `.deb` for Debian and Ubuntu style systems
- `.rpm` for Fedora, RHEL, Rocky, AlmaLinux, openSUSE style systems
- `.tar.gz` for manual installation

Examples:

```bash
# Debian/Ubuntu
sudo apt install ./processctrl_<version>_<arch>.deb

# Fedora/RHEL family
sudo dnf install ./processctrl-<version>-1.<arch>.rpm

# Manual installation from tarball
tar -xzf processctrl-<version>-linux-<arch>.tar.gz
sudo install -m 755 processctrl /usr/local/bin/processctrl
```

### From Source

```bash
git clone https://github.com/RFalcon-Mick/ProcessCTRL.git
cd ProcessCTRL
cargo build --release
```

Binary output:

```bash
target/release/processctrl
```

## Run

```bash
processctrl
```

For full control features, run with privileges that can modify process priority and cgroup settings:

```bash
sudo processctrl
```

## Permissions

ProcessCTRL can run as a regular user, but control operations depend on kernel permissions and process ownership.

| Capability | Typical requirement |
|---|---|
| View process list and global stats | Regular user |
| Read some per-process I/O details | May be limited by ownership or kernel policy |
| Signal your own processes | Regular user |
| Signal other users' processes | Elevated privileges |
| Change nice / ionice | Usually root or matching capabilities |
| Change cgroup memory limits | Usually root |

Notes:

- If cgroup support is unavailable for the selected process, memory-limit writes will fail.
- If `nvidia-smi` is missing or no NVIDIA GPU is present, the GPU panel stays empty and the app keeps working.

## Usage Model

### List View

The main screen shows:

- Global CPU, memory, disk I/O, and GPU panels
- A live process table
- Footer hints for the current mode

The process table currently exposes keyboard sorting for:

- CPU
- Memory
- Read I/O rate
- PID

### Detail View

Press Enter on a selected process to open the detail screen. It includes:

- User, state, CPU, memory, I/O, and GPU summary for the selected process
- CPU, memory, I/O, and GPU history charts
- Editable fields for nice, ionice, `memory.high`, and `memory.max`
- Action rows for freeze/resume and terminate

Resource-control changes are staged and applied with Enter. Action rows execute immediately.

## Keybindings

### List View

| Key | Action |
|---|---|
| `Up` / `k` | Move selection up |
| `Down` / `j` | Move selection down |
| `PageUp` / `PageDown` | Move by page |
| `Home` / `End` | Jump to first or last row |
| `Enter` | Open detail view |
| `/` | Filter by process name |
| `1` | Sort by CPU |
| `2` | Sort by memory |
| `3` | Sort by read I/O rate |
| `4` | Sort by PID |
| `K` | Open signal picker |
| `q` / `Esc` | Quit |
| `Ctrl+C` | Force quit |

### Detail View

| Key | Action |
|---|---|
| `Up` / `Down` | Move between fields |
| `Left` / `Right` | Adjust selected field |
| `Enter` | Apply pending changes or run selected action |
| `K` | Open signal picker |
| `q` / `Esc` | Return to list view |

### Search Mode

| Key | Action |
|---|---|
| Type text | Update the process-name filter |
| `Backspace` | Delete one character |
| `Enter` | Keep filter and return |
| `Esc` | Cancel search |

### Signal Picker

| Key | Action |
|---|---|
| `Up` / `Down` | Select signal |
| `Enter` | Send selected signal |
| `q` / `Esc` | Cancel |

## Data Sources

ProcessCTRL reads runtime data directly from Linux interfaces:

- `/proc/stat` for CPU usage
- `/proc/meminfo` for memory usage
- `/proc/diskstats` for disk throughput
- `/proc/<pid>/...` for per-process state, memory, and I/O data
- `/sys/fs/cgroup` for cgroup memory control
- `nvidia-smi` for NVIDIA GPU metrics

## Project Layout

```text
src/
├── app/      # State, actions, and input handling
├── model/    # Shared process and GPU data structures
├── sys/      # Linux data collection and control operations
├── ui/       # Ratatui rendering code
└── utils/    # Formatting helpers
```

## Release Workflow

This repository includes a GitHub Actions workflow that can build and publish Linux release artifacts to GitHub Releases when a version tag is pushed.

Current target triples:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `armv7-unknown-linux-gnueabihf`

## Limitations

- Linux only
- NVIDIA-only GPU monitoring
- UI shortcuts currently expose only part of the internal sorting options
- Control operations depend on system permissions and kernel support

## Development

```bash
cargo build
cargo run
```

## License

Apache-2.0. See LICENSE for details.
