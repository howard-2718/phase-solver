// *** FILE FOR GLOBAL CONSTANTS
use std::f32::consts::PI;

// *** PHASE CALIBRATION
pub const PHASE_CALIBRATION: [u8; 256] = [69, 90, 69, 64, 83, 76, 82, 85, 69, 70, 90, 68, 57, 213, 55, 49, 58, 83, 82, 82, 53, 76, 71, 86, 87, 76, 58, 
68, 92, 101, 56, 90, 75, 92, 57, 69, 75, 63, 96, 62, 87, 60, 99, 77, 136, 58, 61, 77, 71, 50, 67, 59, 99, 68, 58, 59, 68, 69, 85, 74, 90, 62, 74, 
109, 197, 64, 75, 89, 67, 63, 62, 89, 73, 55, 95, 63, 102, 70, 54, 76, 86, 67, 87, 63, 81, 80, 74, 82, 95, 58, 58, 79, 54, 67, 59, 86, 87, 61, 69, 
83, 61, 56, 66, 83, 78, 59, 113, 77, 99, 58, 63, 77, 57, 60, 55, 86, 67, 61, 86, 93, 190, 90, 60, 67, 55, 77, 67, 61, 54, 209, 78, 55, 67, 77, 78, 
61, 77, 67, 60, 55, 22, 57, 107, 60, 55, 49, 60, 74, 76, 52, 63, 69, 52, 68, 57, 0, 59, 56, 59, 67, 70, 81, 54, 49, 54, 82, 67, 48, 61, 49, 87, 92, 
60, 56, 53, 58, 81, 87, 102, 54, 82, 51, 64, 79, 98, 64, 52, 80, 61, 78, 135, 76, 53, 61, 58, 80, 52, 54, 80, 83, 67, 63, 193, 55, 82, 65, 58, 84, 
79, 74, 55, 75, 83, 53, 65, 83, 67, 53, 79, 59, 69, 52, 62, 59, 62, 64, 80, 69, 76, 74, 50, 86, 80, 55, 68, 66, 52, 108, 56, 63, 79, 73, 0, 0, 76, 
57, 56, 77, 59, 58, 66, 68, 56, 68, 111, 69];

// *** FPGA SERIALS
pub const FPGA_0_SERIAL: &str = "REV1CHB";
pub const FPGA_1_SERIAL: &str = "REV1CHA";

// *** FPGA CONSTANTS
pub const COMMAND_PREFIX: u64 = 0xAA;
pub const COMMAND_SUFFIX: u64 = 0x55;

pub const NUM_TRANSDUCERS_PER_FPGA: usize = 128;
pub const PHASE_CONV_FACTOR: f32 = 256.0 / (2.0 * PI);

// *** HAT CONSTANTS
pub const TRANSDUCER_SPACING: f32 = 0.01126;
pub const EMITTER_RADIUS: f32 = 0.005;

pub const WAVE_LENGTH: f32 = 343.0 / 40000.0; // Speed of sound could be calibrated
pub const OMEGA: f32 = 2.0 * PI * WAVE_LENGTH;
pub const K: f32 = 2.0 * PI / WAVE_LENGTH;

pub const P_0: f32 = 1.293; // Density of air