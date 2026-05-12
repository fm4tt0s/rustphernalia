# Rust-Phernalia - FIT Device Viewer

A GUI application to view device and sensor information from FIT files. POC, experimenting and experiencing Rust, no guarantees at all 🙂

## What is FIT?

FIT (Flexible and Interoperable Data Transfer) is a binary file format used by Garmin and other fitness device manufacturers to store workout data, device information, and sensor telemetry.

## Features

- 📂 Open and parse FIT files
- 📊 View all devices/sensors found in the file
- 🔋 Battery status with color-coded indicators
- 📡 ANT+ device information
- 📋 Copy device information to clipboard
- 🔍 View all raw fields for debugging

## Installation

### Prerequisites

- Rust 1.95 or later
- Cargo (comes with Rust)

### Build from source

```bash
git clone https://github.com/fm4tt0s/rustphernalia.git
cd rustphernalia
cargo build --release
```

The binary will be at `target/release/fit-device-viewer`

## Usage

1. Run the application:
   ```bash
   cargo run --release
   ```

2. Click "Open FIT File" and select a `.fit` file

3. Browse devices in the left panel

4. View detailed information in the main panel

5. Toggle "Show all fields" to see raw FIT data

6. Click "Copy Info" to copy device details to the clipboard

## Development

### Running in debug mode

```bash
cargo run
```

### Running tests

```bash
cargo test
```

### Building for release

```bash
cargo build --release
```

## Project Structure

```
.
├── src/
│   ├── main.rs          # Application entry point
│   ├── app.rs           # GUI implementation (egui)
│   └── device_info.rs   # FIT parsing logic
├── Cargo.toml           # Project manifest
└── README.md           # This file
```

## Dependencies

- **eframe/egui** - Immediate mode GUI framework
- **fitparser** - FIT file parsing
- **rfd** – Native file dialogs
- **anyhow** - Error handling

## License

MIT OR Apache-2.0

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- Built with [egui](https://github.com/emilk/egui)
- FIT parsing via [fitparser](https://github.com/stadelmanma/fitparse-rs)
