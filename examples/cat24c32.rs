use cat24c32_rs::{Cat24c32, SlaveAddr};
use linux_embedded_hal::I2cdev;

fn main() {
    let dev = I2cdev::new("/dev/i2c-3").unwrap();
    let mut eeprom = Cat24c32::new(dev, SlaveAddr::Alternative(true, true, true));

    let mut data = [0u8; 32];

    println!("Read data from the first page");
    match eeprom.read_data(0x0000, &mut data) {
        Ok(_) => {
            println!("Read data: {:?}", data);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    let data_to_write = [0xAA; 32];
    match eeprom.write_page(0x0000, &data_to_write) {
        Ok(_) => {
            println!("Write byte: 0xAA on the first page");
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    match eeprom.read_data(0x0000, &mut data) {
        Ok(_) => {
            println!("Read data: {:?}", data);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    println!("Clean up");
    let cleanup_data = [0xFF; 32];
    match eeprom.write_page(0x0000, &cleanup_data) {
        Ok(_) => {
            println!("Write byte: 0xFF on the first page");
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    match eeprom.read_data(0x0000, &mut data) {
        Ok(_) => {
            println!("Read data: {:?}", data);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    println!("Done");
}
