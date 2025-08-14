use cat24c32_rs::{Cat24c32, Error, SlaveAddr};
use embedded_hal_mock::eh1::i2c::{Mock as I2cMock, Transaction as I2cTransaction};
use embedded_storage::ReadStorage;
use embedded_storage::nor_flash::{NorFlash, ReadNorFlash};

type TestEeprom = Cat24c32<I2cMock>;

#[test]
fn test_new_cat24c32() {
    let i2c = I2cMock::new(&[]);
    let eeprom = TestEeprom::new(i2c, SlaveAddr::Default);
    assert_eq!(eeprom.page_size(), 32);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_slave_address_variants() {
    // Test that different SlaveAddr variants can be created
    let _default = SlaveAddr::Default;
    let _alternative = SlaveAddr::Alternative(true, false, true);
    // Just test they can be created - actual addressing is internal
}

#[test]
fn test_write_byte_success() {
    let expectations = [I2cTransaction::write(0x50, vec![0x00, 0x10, 0x42])];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = eeprom.write_byte(0x0010, 0x42);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_read_byte_success() {
    let expectations = [I2cTransaction::write_read(
        0x50,
        vec![0x00, 0x10],
        vec![0x42],
    )];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = eeprom.read_byte(0x0010);
    assert_eq!(result.unwrap(), 0x42);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_read_data_success() {
    let expectations = [I2cTransaction::write_read(
        0x50,
        vec![0x00, 0x00],
        vec![0x01, 0x02, 0x03, 0x04],
    )];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let mut buffer = [0u8; 4];
    let result = eeprom.read_data(0x0000, &mut buffer);
    assert!(result.is_ok());
    assert_eq!(buffer, [0x01, 0x02, 0x03, 0x04]);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_write_page_success() {
    let data = [0xAA; 16]; // 16 bytes within page size
    let mut expected_write = vec![0x00, 0x00]; // Address bytes
    expected_write.extend_from_slice(&data); // Data bytes

    let expectations = [I2cTransaction::write(0x50, expected_write)];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = eeprom.write_page(0x0000, &data);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_write_page_too_much_data() {
    let data = [0xAA; 64]; // More than page size (32 bytes)

    let i2c = I2cMock::new(&[]);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = eeprom.write_page(0x0000, &data);
    assert!(matches!(result, Err(Error::TooMuchData)));

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_write_page_empty_data() {
    let data = [];

    let i2c = I2cMock::new(&[]);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = eeprom.write_page(0x0000, &data);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_invalid_address() {
    let i2c = I2cMock::new(&[]);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    // CAT24C32 has 12 address bits (0x0000 to 0x0FFF)
    let result = eeprom.write_byte(0x1000, 0x42);
    assert!(matches!(result, Err(Error::InvalidAddr)));

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_page_boundary_crossing() {
    let i2c = I2cMock::new(&[]);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    // Try to write across a page boundary (32-byte pages)
    // Address 0x1F (31) is the last address of page 0
    // Writing 2 bytes starting at 0x1F would cross into page 1
    let data = [0xAA, 0xBB];
    let result = eeprom.write_page(0x1F, &data);
    assert!(matches!(result, Err(Error::TooMuchData)));

    let mut i2c = eeprom.destroy();
    i2c.done();
}

// Embedded Storage tests

#[test]
fn test_read_storage_trait() {
    let expectations = [I2cTransaction::write_read(
        0x51, // Address 0x0100 uses device address 0x51 (0x50 | 0x01)
        vec![0x01, 0x00],
        vec![0xAA, 0xBB, 0xCC, 0xDD],
    )];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let mut buffer = [0u8; 4];
    let result = ReadStorage::read(&mut eeprom, 0x0100, &mut buffer);
    assert!(result.is_ok());
    assert_eq!(buffer, [0xAA, 0xBB, 0xCC, 0xDD]);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_read_storage_capacity() {
    let i2c = I2cMock::new(&[]);
    let eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    assert_eq!(ReadStorage::capacity(&eeprom), 4096);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_read() {
    let expectations = [I2cTransaction::write_read(
        0x52, // Address 0x0200 uses device address 0x52 (0x50 | 0x02)
        vec![0x02, 0x00],
        vec![0x11, 0x22],
    )];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let mut buffer = [0u8; 2];
    let result = ReadNorFlash::read(&mut eeprom, 0x0200, &mut buffer);
    assert!(result.is_ok());
    assert_eq!(buffer, [0x11, 0x22]);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_write_single_page() {
    let data = [0x55; 16];
    let mut expected_write = vec![0x00, 0x00];
    expected_write.extend_from_slice(&data);

    let expectations = [I2cTransaction::write(0x50, expected_write)];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    let result = NorFlash::write(&mut eeprom, 0x0000, &data);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_write_byte_by_byte() {
    let data = [0x11, 0x22];
    let expectations = [
        I2cTransaction::write(0x50, vec![0x00, 0x3F, 0x11]),
        I2cTransaction::write(0x50, vec![0x00, 0x40, 0x22]),
    ];

    let i2c = I2cMock::new(&expectations);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    // Write at address 0x50 - this should use page write if it fits within page boundary
    // Let's use address 0x3F (63) which is at the end of a 32-byte page (pages are 0x00-0x1F, 0x20-0x3F, 0x40-0x5F, etc)
    // Writing 2 bytes at 0x3F should cross page boundary and force byte-by-byte writes
    let result = NorFlash::write(&mut eeprom, 0x3F, &data);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_erase() {
    let i2c = I2cMock::new(&[]);
    let mut eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    // Erase should be a no-op for EEPROM
    let result = NorFlash::erase(&mut eeprom, 0x0000, 0x1000);
    assert!(result.is_ok());

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_capacity() {
    let i2c = I2cMock::new(&[]);
    let eeprom = TestEeprom::new(i2c, SlaveAddr::Default);

    assert_eq!(ReadNorFlash::capacity(&eeprom), 4096);

    let mut i2c = eeprom.destroy();
    i2c.done();
}

#[test]
fn test_nor_flash_constants() {
    // Test the associated constants
    assert_eq!(<TestEeprom as NorFlash>::WRITE_SIZE, 1);
    assert_eq!(<TestEeprom as NorFlash>::ERASE_SIZE, 1);
    assert_eq!(<TestEeprom as ReadNorFlash>::READ_SIZE, 1);
}
