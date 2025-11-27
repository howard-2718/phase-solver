use std::error::Error;

use crate::hardware::fpga::FPGA;
use crate::globals::{FPGA_0_SERIAL, FPGA_1_SERIAL, NUM_TRANSDUCERS_PER_FPGA, PHASE_CALIBRATION};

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

    // Enables and sets all transducers to the pre-determined calibration
    pub fn set_preset_calibration(&mut self) {
        self.set_frame_bytes(&PHASE_CALIBRATION.to_vec());
    }

    // Set calibration by locking in the phase calibration to the FPGAs, then writing zeros back
    pub fn calibrate(&mut self) {
        self.fpga0.set_phase_calibration().expect(&format!("calibrate: write timed out for {}", FPGA_0_SERIAL));
        self.fpga1.set_phase_calibration().expect(&format!("calibrate: write timed out for {}", FPGA_1_SERIAL));
        self.set_frame_bytes(&vec![0; NUM_TRANSDUCERS_PER_FPGA * 2]);
    }

    // Enables all transducers and sets the transducer array to the specified phases
    // "phases" is a vector of phases of values [0 2pi] in row-major order
    // Note that this is near identical to set_frame_bytes (see below)
    pub fn set_frame(&mut self, phases: &Vec<f32>) {
        self.fpga0.set_multi(&phases[0..NUM_TRANSDUCERS_PER_FPGA], &self.order0).expect(&format!("set_frame: write timed out for {}", FPGA_0_SERIAL));
        self.fpga1.set_multi(&phases[(NUM_TRANSDUCERS_PER_FPGA)..(NUM_TRANSDUCERS_PER_FPGA * 2)], &self.order1).expect(&format!("set_frame: write timed out for {}", FPGA_1_SERIAL));
    }

    // Enables all transducers and sets the transducer array to the specified phases
    // "phases" is a vector of discretized phases of values [0 255], in row-major order
    // Note that this is near identical to set_frame (see above)
    pub fn set_frame_bytes(&mut self, phases: &Vec<u8>) {
        self.fpga0.set_multi_bytes(&phases[0..NUM_TRANSDUCERS_PER_FPGA], &self.order0).expect(&format!("set_frame_bytes: write timed out for {}", FPGA_0_SERIAL));
        self.fpga1.set_multi_bytes(&phases[(NUM_TRANSDUCERS_PER_FPGA)..(NUM_TRANSDUCERS_PER_FPGA * 2)], &self.order1).expect(&format!("set_frame_bytes: write timed out for {}", FPGA_1_SERIAL));
    }
}