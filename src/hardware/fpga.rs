use std::time::Duration;

use crate::globals::{COMMAND_PREFIX, COMMAND_SUFFIX, PHASE_CONV_FACTOR};

#[cfg(not(feature="mock_ftdi"))]
use libftd2xx::{Ft2232h, FtdiCommon, DeviceTypeError, FtStatus, TimeoutError};

#[cfg(feature = "mock_ftdi")]
use {
    crate::hardware::ft2232h::Ft2232h,
    libftd2xx::{DeviceTypeError, FtStatus, TimeoutError},
};

#[repr(u64)]
enum CommandEnum {
    PhaseData = 0x0001,
    BurstPhase = 0x0002,
    TestLED = 0x1ED0,
    ReadTest = 0xBEEF,
    WriteTest = 0xCAFE,
    CalibratePhase = 0x0003,
    GlobalEnable = 0x0004,
}

pub struct FPGA {
    serial: &'static str,
    ftdev: Ft2232h,
}

impl FPGA {
    // Creates an FPGA to wrap and handle the FTDI device
    pub fn new(serial: &'static str) -> Result<Self, DeviceTypeError> {
        let ftdev = Ft2232h::with_serial_number(serial)?;

        let mut fpga = FPGA {
            serial,
            ftdev,
        };

        fpga.open()?;

        Ok(fpga)
    }

    // Resets and configures the connection to the FTDI device
    pub fn open(&mut self) -> Result<(), FtStatus> {
        self.ftdev.reset()?;

        // Sets timeouts to flush receive buffer. The default is 16ms; ranges from 2ms to 255ms
        self.ftdev.set_timeouts(Duration::from_millis(255), Duration::from_millis(255))?;
        
        // Sets USB buffer size, ranges from 64B to 64kB
        self.ftdev.set_usb_parameters(64 * 1024)?;

        // Set flow control to RTS_CTS to prevent data loss and optimize performance
        self.ftdev.set_flow_control_rts_cts()?;
        Ok(())
    }

    // Returns a command in a vector of bytes of length 8 to send to the FPGA
    fn cmd(&self, command: CommandEnum, data: u32) -> [u8;8] {
        // The write_all command writes the byte at the lowest index of the vector first
        // However, the FPGA interprets the command bytes in big endian
        // Thus, we need to shuffle the suffix byte to the lowest index, etc.
        ((COMMAND_PREFIX << 56) | ((command as u64) << 40) | ((data as u64) << 8) | COMMAND_SUFFIX).to_le_bytes()
    }

    // Sets multiple phases and enables transducers at the specified transducer addresses
    // "phases" are the radian values of the phase, between [0, 2pi]
    // "addresses" corresponds with phases by index
    // Note that this is near identical to set_multi_bytes (see below)
    pub fn set_multi(&mut self, phases: &[f32], addresses: &[u8]) -> Result<(), TimeoutError> {
        // Determine size of phase and address data in bytes
        let payload_bytes: u32 = (phases.len().min(addresses.len()) * 2) as u32;

        // Prepend command, then zip together transducer addresses and phases into a buffer
        let buf = (self.cmd(CommandEnum::BurstPhase, payload_bytes)).into_iter()
            .chain(phases.into_iter()
                .map(|&phi| phi)
                .map(|phi| {
                    let phi = (phi * PHASE_CONV_FACTOR).round() as u8;
                    if phi == 0x55 {
                        0x54
                    } else if phi == 0xAA {
                        0xAB
                    } else {
                        phi
                    }
                })
                .zip(addresses.into_iter()
                .map(|&adr| adr))
                .flat_map(|(phi, adr)| vec![phi, adr]))
            .collect::<Vec<u8>>();
        
        // Write the buffer to the fpga
        self.ftdev.write_all(&buf)?;
        Ok(())
    }

    // Sets multiple phases and enables transducers at the specified transducer addresses
    // "phases" are discretized values of the phase, between [0, 255]
    // "addresses" corresponds with phases by index
    // Note that this is near identical to set_multi (see above)
    pub fn set_multi_bytes(&mut self, phases: &[u8], addresses: &[u8]) -> Result<(), TimeoutError> {
        // Determine size of phase and address data in bytes
        let payload_bytes: u32 = (phases.len().min(addresses.len()) * 2) as u32;

        // Prepend command, then zip together transducer addresses and phases into a buffer
        let buf = (self.cmd(CommandEnum::BurstPhase, payload_bytes)).into_iter()
            .chain(phases.into_iter()
                .map(|&phi|{
                    if phi == 0x55 {
                        0x54
                    } else if phi == 0xAA {
                        0xAB
                    } else {
                        phi
                    }
                })
                .zip(addresses.into_iter()
                .map(|&adr| adr))
                .flat_map(|(phi, adr)| vec![phi, adr]))
            .collect::<Vec<u8>>();
        
        // Write the buffer to the fpga
        self.ftdev.write_all(&buf)?;    
        Ok(())
    }

    

    pub fn set_phase_calibration(&mut self) -> Result<(), TimeoutError> {
        self.ftdev.write_all(&self.cmd(CommandEnum::CalibratePhase, 0x0000))?;
        Ok(())
    }
}