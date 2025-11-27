use std::time::Duration;

use libftd2xx::{FtStatus, TimeoutError};

pub struct Ft2232h {
    last_write: Vec<u8>,
}

impl Ft2232h {
    pub fn with_serial_number(_serial_number: &str) -> Result<Ft2232h, FtStatus> {
        Ok(Ft2232h { last_write: Vec::new()})
    }

    pub fn reset(&mut self) -> Result<(), FtStatus> {
        Ok(())
    }

    pub fn set_timeouts(&mut self, _read_timeout: Duration, _write_timeout: Duration) -> Result<(), FtStatus>  {
        Ok(())
    }

    pub fn set_usb_parameters(&mut self, _in_transfer_size: u32) -> Result<(), FtStatus> {
        Ok(())
    }

    pub fn set_flow_control_rts_cts(&mut self) -> Result<(), FtStatus> {
        Ok(())
    }

    pub fn write_all(&mut self, buf: &[u8]) -> Result<(), TimeoutError> {
        self.last_write = buf.to_vec();
        Ok(())
    }
}