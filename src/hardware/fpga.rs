use std::time::Duration;

#[cfg(not(feature="mock_ftdi"))]
use libftd2xx::{Ft2232h, FtdiCommon, DeviceTypeError, FtStatus};

#[cfg(feature = "mock_ftdi")]
use {
    crate::hardware::ft2232h::Ft2232h,
    libftd2xx::{DeviceTypeError, FtStatus},
};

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
}