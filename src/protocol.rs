// Copyright (c) 2025 z3phyrl
// Licensed under the MIT License. See LICENSE file for details.

use std::{
    ffi::{CString, NulError},
    pin::Pin,
    time::Duration,
};

use nusb::{
    Interface, MaybeFuture,
    transfer::{ControlIn, ControlOut, ControlType, Recipient, TransferError},
};

use crate::{AccessoryInfo, GET_PROTOCOL, SEND_STRING, START};

pub trait AOAProtocol {
    fn get_protocol(
        &self,
        timeout: Duration,
    ) -> impl MaybeFuture<Output = Result<u16, TransferError>>;
    fn send_info(
        &self,
        info: AccessoryInfo,
        timeout: Duration,
    ) -> Result<impl MaybeFuture<Output = Result<(), TransferError>>, NulError>;
    fn start(&self, timeout: Duration) -> impl MaybeFuture<Output = Result<(), TransferError>>;
}

fn send_info(
    interface: &Interface,
    index: u16,
    cstr: CString,
    timeout: Duration,
) -> impl MaybeFuture<Output = Result<(), TransferError>> {
    interface.control_out(
        ControlOut {
            control_type: ControlType::Vendor,
            recipient: Recipient::Device,
            request: SEND_STRING,
            value: 0,
            index,
            data: cstr.as_bytes(),
        },
        timeout,
    )
}

impl AOAProtocol for Interface {
    fn get_protocol(
        &self,
        timeout: Duration,
    ) -> impl MaybeFuture<Output = Result<u16, TransferError>> {
        self.control_in(
            ControlIn {
                control_type: ControlType::Vendor,
                recipient: Recipient::Device,
                request: GET_PROTOCOL,
                value: 0,
                index: 0,
                length: 2,
            },
            timeout,
        )
        .map(|res: Result<Vec<u8>, TransferError>| res.map(|v| u16::from_le_bytes([v[0], v[1]])))
    }
    fn send_info(
        &self,
        info: AccessoryInfo,
        timeout: Duration,
    ) -> Result<impl MaybeFuture<Output = Result<(), TransferError>>, NulError> {
        Ok(SendInfo {
            interface: self.clone(),
            timeout,
            info,
        })
    }
    fn start(&self, timeout: Duration) -> impl MaybeFuture<Output = Result<(), TransferError>> {
        self.control_out(
            ControlOut {
                control_type: ControlType::Vendor,
                recipient: Recipient::Device,
                request: START,
                value: 0,
                index: 0,
                data: &[],
            },
            timeout,
        )
    }
}

struct SendInfo {
    interface: Interface,
    timeout: Duration,
    info: AccessoryInfo,
}

macro_rules! send_if_some {
    (await, $self:ident, $( $idx:expr => $field:ident ),+ $(,)?) => {
        $(
            if let Some(value) = $self.info.$field {
                send_info(&$self.interface, $idx, value, $self.timeout).await?;
            }
        )+
    };
    (wait, $self:ident, $( $idx:expr => $field:ident ),+ $(,)?) => {
        $(
            if let Some(value) = $self.info.$field {
                send_info(&$self.interface, $idx, value, $self.timeout).wait()?
            }
        )+
    };
}

impl IntoFuture for SendInfo {
    type Output = Result<(), TransferError>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send + 'static>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            send_if_some!(await, self,
                0 => manufacturer,
                1 => model,
                2 => description,
                3 => version,
                4 => uri,
                5 => serial_number,
            );
            Ok(())
        })
    }
}

impl MaybeFuture for SendInfo {
    fn wait(self) -> Self::Output {
        send_if_some!(wait, self,
            0 => manufacturer,
            1 => model,
            2 => description,
            3 => version,
            4 => uri,
            5 => serial_number,
        );
        Ok(())
    }
}
