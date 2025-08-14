# cat24c32-rs

[![Crates.io](https://img.shields.io/crates/v/cat24c32-rs.svg)](https://crates.io/crates/cat24c32-rs)
[![Documentation](https://docs.rs/cat24c32-rs/badge.svg)](https://docs.rs/cat24c32-rs)
[![License: MIT OR Apache-2.0](https://img.shields.io/crates/l/cat24c32-rs.svg)](https://github.com/PixmaNts/cat24c32-rs)

Platform-agnostic Rust driver for the CAT24C32 EEPROM Serial 32-Kb I2C device using the [`embedded-hal`] traits.


## The Device

The CAT24C32 is an EEPROM Serial 32-Kb I2C device, internally organized as 4096 words of 8 bits each. It features a 32-byte page write buffer and supports the Standard (100 kHz), Fast (400 kHz) and Fast-Plus (1 MHz) I2C protocol. External address pins make it possible to address up to eight CAT24C32 devices on the same bus.
### Features

- Supports Standard, Fast and Fast-Plus I2C Protocol
- 1.7 V to 5.5 V Supply Voltage Range
- 32-Byte Page Write Buffer
- Hardware Write Protection for Entire Memory
- Schmitt Triggers and Noise Suppression Filters on I2C Bus Inputs (SCL and SDA)
- Low Power CMOS Technology
- 1,000,000 Program/Erase Cycles
- 100 Year Data Retention
- Industrial and Extended Temperature Range
- PDIP, SOIC, TSSOP, UDFN, US 8-lead, WLCSP 4-ball and 5-ball Packages
- This Device is Pb-Free, Halogen Free/BFR Free, and RoHS Compliant

**Datasheet:** [CAT24C32](https://www.onsemi.com/download/data-sheet/pdf/cat24c32-d.pdf)



## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
cat24c32-rs = "0.2.0"
embedded-hal = "1.0.0"
```

To use this driver, import this crate and an `embedded_hal` implementation, then instantiate the device:

```rust
use cat24c32_rs::{Cat24c32, SlaveAddr};
use linux_embedded_hal::I2cdev;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dev = I2cdev::new("/dev/i2c-1")?;
    let mut eeprom = Cat24c32::new(dev, SlaveAddr::Default);

    // Write a byte
    eeprom.write_byte(0x00, 0x42)?;

    // Read a byte
    let value = eeprom.read_byte(0x00)?;
    println!("Read value: 0x{:02X}", value);

    // Write a page (up to 32 bytes)
    let data = [0xAA; 32];
    eeprom.write_page(0x00, &data)?;

    // Read multiple bytes
    let mut buffer = [0u8; 32];
    eeprom.read_data(0x00, &mut buffer)?;
    println!("Read data: {:?}", buffer);

    Ok(())
}
```

### Using with embedded-storage

The driver also implements the `embedded-storage` traits for ecosystem compatibility:

```rust
use cat24c32_rs::Cat24c32;
use embedded_storage::{ReadStorage, Storage};
use embedded_storage::nor_flash::NorFlash;

fn storage_example() -> Result<(), Box<dyn std::error::Error>> {
    let dev = I2cdev::new("/dev/i2c-1")?;
    let mut eeprom = Cat24c32::new(dev, SlaveAddr::Default);

    // Using ReadStorage trait
    let mut buffer = [0u8; 64];
    ReadStorage::read(&mut eeprom, 0x0000, &mut buffer)?;
    
    // Using NorFlash trait (automatic page write optimization)
    let data = b"Hello, embedded-storage!";
    NorFlash::write(&mut eeprom, 0x0100, data)?;
    
    // Check capacity
    assert_eq!(ReadStorage::capacity(&eeprom), 4096); // 4KB

    Ok(())
}
```

### Using with async (optional)

For async support, enable the `async` feature:

```toml
[dependencies]
cat24c32-rs = { version = "0.2.0", features = ["async"] }
```

```rust
use cat24c32_rs::{Cat24c32, SlaveAddr};

async fn async_example() -> Result<(), Box<dyn std::error::Error>> {
    // Requires an async I2C implementation
    let dev = /* your async I2C implementation */;
    let mut eeprom = Cat24c32::new(dev, SlaveAddr::Default);

    // Async operations yield control during I2C transfers
    eeprom.write_byte_async(0x00, 0x42).await?;
    let value = eeprom.read_byte_async(0x00).await?;
    
    Ok(())
}
```

## Support

For questions, issues, feature requests, and other changes, please file an
[issue in the github project](https://github.com/PixmaNts/cat24c32-rs/issues).

## License

Licensed under either of

 * Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
   http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   http://opensource.org/licenses/MIT)

at your option.

### Contributing

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.

[`embedded-hal`]: https://github.com/rust-embedded/embedded-hal