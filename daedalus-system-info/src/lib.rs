#![no_std]
pub mod hw {
    pub mod drivers {
        pub trait Driver {
            type Error;
            fn init(&mut self) -> Result<(), Self::Error>;
            fn read(&mut self) -> Result<u32, Self::Error>;
            fn write(&mut self, value: u32) -> Result<(), Self::Error>;
        }
    }

    pub mod sensors {
        pub trait Sensor {
            type Error;
            fn get_temperature(&mut self) -> Result<f32, Self::Error>;
            fn get_humidity(&mut self) -> Result<f32, Self::Error>;
        }
    }
}

pub mod utils {
    pub fn to_bytes(val: u32) -> [u8; 4] {
        val.to_be_bytes()
    }
}



