// Copyright (c) 2025 z3phyrl
// Licensed under the MIT License. See LICENSE file for details.

use std::ffi::{CString, NulError};

use nusb::DeviceInfo;

mod ext;
mod protocol;

pub use protocol::AOAProtocol;
pub use ext::{AOAProtocolExt, GetIOEndpointsError};

const GET_PROTOCOL: u8 = 51;
const SEND_STRING: u8 = 52;
const START: u8 = 53;

const AM_VID: u16 = 0x18D1;

const IO_PID: u16 = 0x2D00;
const IO_ADB_PID: u16 = 0x2D01;

#[repr(u16)]
#[derive(Debug)]
pub enum AccessoryMode {
    IO = IO_PID,
    IOADB = IO_ADB_PID,
}

pub trait AOAState {
    fn accessory_mode(&self) -> Option<AccessoryMode>;
}

impl AOAState for DeviceInfo {
    fn accessory_mode(&self) -> Option<AccessoryMode> {
        if self.vendor_id() == AM_VID {
            match self.product_id() {
                IO_PID => Some(AccessoryMode::IO),
                IO_ADB_PID => Some(AccessoryMode::IOADB),
                _ => None,
            }
        } else {
            None
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct AccessoryInfo {
    manufacturer: Option<CString>,
    model: Option<CString>,
    description: Option<CString>,
    version: Option<CString>,
    uri: Option<CString>,
    serial_number: Option<CString>,
}

#[derive(Default, Debug)]
pub struct AccessoryInfoBuilder<'a> {
    manufacturer: Option<&'a str>,
    model: Option<&'a str>,
    description: Option<&'a str>,
    version: Option<&'a str>,
    uri: Option<&'a str>,
    serial_number: Option<&'a str>,
}

impl<'a> AccessoryInfoBuilder<'a> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn manufacturer(self, str: &'a str) -> Self {
        Self {
            manufacturer: Some(str),
            ..self
        }
    }
    pub fn model(self, str: &'a str) -> Self {
        Self {
            model: Some(str),
            ..self
        }
    }
    pub fn description(self, str: &'a str) -> Self {
        Self {
            description: Some(str),
            ..self
        }
    }
    pub fn version(self, str: &'a str) -> Self {
        Self {
            version: Some(str),
            ..self
        }
    }
    pub fn uri(self, str: &'a str) -> Self {
        Self {
            uri: Some(str),
            ..self
        }
    }
    pub fn serial_number(self, str: &'a str) -> Self {
        Self {
            serial_number: Some(str),
            ..self
        }
    }
    pub fn build(self) -> Result<AccessoryInfo, NulError> {
        Ok(AccessoryInfo {
            manufacturer: self.manufacturer.map(|s| CString::new(s)).transpose()?,
            model: self.model.map(|s| CString::new(s)).transpose()?,
            description: self.description.map(|s| CString::new(s)).transpose()?,
            version: self.version.map(|s| CString::new(s)).transpose()?,
            uri: self.uri.map(|s| CString::new(s)).transpose()?,
            serial_number: self.serial_number.map(|s| CString::new(s)).transpose()?,
        })
    }
}

impl<'a> AccessoryInfo {
    pub fn builder() -> AccessoryInfoBuilder<'a> {
        AccessoryInfoBuilder::new()
    }
}
