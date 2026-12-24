# hardware_monitor

A small command-line tool, written in Rust, that samples CPU and memory usage every 5 seconds and prints each reading to the terminal.

## Requirements

- Rust 1.95 or later
- [`sysinfo`](https://crates.io/crates/sysinfo) 0.40

## Getting started

```bash
git clone <repository-url>
cd hardware_monitor
cargo run --release
```

If you are setting the project up from scratch, add the dependency with:

```bash
cargo add sysinfo@0.40
```

The first reading appears after about 5 seconds. Press `Ctrl+C` to stop.

## Output

One line per sample (values are illustrative):

```text
seq=1 ts=1798070400 cpu=7.3% mem=8234567680/17179869184
seq=2 ts=1798070405 cpu=12.1% mem=8301248512/17179869184
```

| Field | Meaning |
|-------|---------|
| `seq` | Sample number, starting at 1 |
| `ts`  | Unix timestamp in seconds |
| `cpu` | CPU usage across all cores, as a percentage |
| `mem` | Used memory / total memory, in bytes |

## How it works

The program splits collection and output across two threads connected by an `mpsc` channel:

```text
collector thread  ── HardwareInfo ──▶  main thread
(sample every 5 s)     (channel)       (print)
```

- **Collector thread:** takes an initial CPU reading as a baseline (usage is calculated from the difference between two refreshes), then loops: sleep, refresh, build a `HardwareInfo`, send it.
- **Main thread:** receives each `HardwareInfo` and prints it.

The collector checks a shared `AtomicBool` before each iteration and also exits if the receiver has been dropped.

## Current limitations

- The sampling interval is hard-coded to 5 seconds.
- Nothing sets the shutdown flag to `false` yet, so `Ctrl+C` terminates the process without a graceful shutdown.
- Readings are only printed; they are not saved or sent anywhere.
- The program panics at startup if `sysinfo` cannot initialize, such as on an unsupported platform.

## Possible improvements

- Handle `Ctrl+C` (for example, with the `ctrlc` crate) to stop the collector cleanly
- Make the interval configurable from the command line
- Show memory in GiB or as a percentage
- Export readings as JSON or CSV