# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2025-08-14

### Added
- **Async support** with optional `async` feature flag
- New async API methods when `async` feature is enabled:
  - `write_byte_async()` - Async single byte write
  - `read_byte_async()` - Async single byte read  
  - `read_data_async()` - Async sequential read
  - `read_current_address_async()` - Async current address pointer read
  - `write_page_async()` - Async page write (up to 32 bytes)
- `embedded-hal-async = "1.0.0"` dependency (optional, behind feature flag)
- Comprehensive async integration tests (7 new tests)
- Async usage documentation and examples

### Features
- **True async behavior**: Uses `async`/`await` with actual yielding points during I2C operations
- **Feature flag controlled**: Zero-cost when async is disabled (default)
- **Ecosystem compatible**: Works with Embassy, async-std, tokio, and other async runtimes
- **Same error handling**: Async methods use the same `Error<E>` types as sync methods
- **Separate trait bounds**: Uses `embedded_hal_async::i2c::I2c` trait for async operations

## [0.1.0] - 2025-08-14

### Added
- **Initial release** of CAT24C32 EEPROM driver
- Simple, focused `Cat24c32` struct for CAT24C32 EEPROM devices
- Platform-agnostic design using embedded-hal 1.0 traits
- Single byte read/write operations (`read_byte`, `write_byte`)
- Sequential read operations (`read_data`)  
- Page write operations with 32-byte page support (`write_page`)
- Current address pointer reading (`read_current_address`)
- Multiple device support via configurable slave addresses (`SlaveAddr`)
- Support for up to 8 devices on same I2C bus using A2, A1, A0 address pins
- Comprehensive embedded-storage trait implementations:
  - `ReadStorage` and `Storage` for basic storage operations
  - `ReadNorFlash` and `NorFlash` for flash-like operations
  - Automatic page write optimization in NorFlash implementation
- Memory capacity: 32 Kb (4096 bytes, address range 0x0000-0x0FFF)
- Support for Standard (100 kHz), Fast (400 kHz) and Fast-Plus (1 MHz) I2C protocols
- Comprehensive test suite with 21 integration tests
- Complete rustdoc documentation with examples
- Dual MIT/Apache-2.0 licensing
- OSS community standards compliance

### Features
- **Simple API**: `Cat24c32::new(i2c, address)` constructor
- **Smart writing**: Automatic page boundary detection and optimization  
- **Error handling**: Comprehensive error types with NorFlashError compatibility
- **No-std support**: Works in embedded environments
- **Type safety**: Compile-time guarantees for address ranges and data sizes
- **Ecosystem integration**: Compatible with embedded-storage traits

[Unreleased]: https://github.com/PixmaNts/cat24c32-rs/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/PixmaNts/cat24c32-rs/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/PixmaNts/cat24c32-rs/releases/tag/v0.1.0