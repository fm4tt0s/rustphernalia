# Changelog

All notable changes to this project will be documented in this file.

## [0.1.1] – 2024 (Code Review & Improvements)

### Fixed
- **Critical:** Fixed device deduplication bug that used unstable debug formatting (`{:?}`) for generating unique keys. Now uses proper `Hash` and `Eq` traits for reliable deduplication.
- Improved error messages to show a full error chain using `{:#}` formatter

### Changed
- Replaced `String` with `PathBuf` for file path storage (more idiomatic Rust)
- Optimized `display_name()` method to reduce unnecessary cloning
- Simplified value-matching patterns in field extraction
- Better display of filenames in the top panel (shows only filename, not full path)

### Added
- **New Feature:** "Copy Info" button to copy device information to clipboard
- Module-level documentation in `device_info.rs` and `main.rs`
- Comprehensive unit tests for `DeviceInfo` methods
- Added `env_logger` for better debugging support
- Created comprehensive README.md with usage instructions
- Added `.gitignore` for Rust projects
- Added emoji icons to UI buttons for better UX
- Better release profile optimizations in Cargo.toml

### Code Quality
- Introduced `DeviceKey` struct for proper deduplication
- Added inline documentation for public methods
- Improved code organization and readability
- Better Rust idioms throughout

## [0.1.0] – Initial Release

### Added
- Basic FIT file parsing
- Device list view
- Device detail view
- ANT+ information display
- Battery status with color coding
- Raw fields view
- File dialog integration

