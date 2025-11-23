use std::error::Error;

use crate::hardware::fpga::FPGA;
use crate::globals::{FPGA_0_SERIAL, FPGA_1_SERIAL, NUM_TRANSDUCERS_PER_FPGA};

pub struct Board {
    fpga0: FPGA,
    fpga1: FPGA,
    order0: Vec<u8>,
    order1: Vec<u8>,
}

impl Board {
    // Initialize a Board, throwing errors if either FPGA does not initialize correctly
    pub fn new() -> Result<Self, Box<dyn Error>> {
        // Initialize FPGAs
        let fpga0 = FPGA::new(FPGA_0_SERIAL).map_err(|e| format!("Initialization failed for {}: {}", FPGA_0_SERIAL, e))?;
        let fpga1 = FPGA::new(FPGA_1_SERIAL).map_err(|e| format!("Initialization failed for {}: {}", FPGA_1_SERIAL, e))?;

        // Build the address vectors
        let order0: Vec<u8> = (0..NUM_TRANSDUCERS_PER_FPGA as u8).collect();
        let order1: Vec<u8> = (0..NUM_TRANSDUCERS_PER_FPGA as u8).collect();

        Ok(Self {
            fpga0,
            fpga1,
            order0,
            order1,
        })
    }
}