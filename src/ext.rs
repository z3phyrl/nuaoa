// Copyright (c) 2025 z3phyrl
// Licensed under the MIT License. See LICENSE file for details.

use crate::{AccessoryInfo, protocol::AOAProtocol};
use nusb::io::{EndpointRead, EndpointWrite};
use nusb::transfer::Direction;
use nusb::{
    Interface, MaybeFuture,
    transfer::{Bulk, In, Out},
};
use std::fmt::Display;
use std::{error::Error, pin::Pin, time::Duration};

pub trait AOAProtocolExt: AOAProtocol {
    fn init_accessory_mode(
        &self,
        info: AccessoryInfo,
        timeout: Duration,
    ) -> impl MaybeFuture<Output = Result<u16, Box<dyn Error>>>;

    fn get_io_endpoints(
        &self,
        buffer_size: usize,
    ) -> Result<(EndpointRead<Bulk>, EndpointWrite<Bulk>), GetIOEndpointsError>;
}

impl AOAProtocolExt for Interface {
    fn init_accessory_mode(
        &self,
        info: AccessoryInfo,
        timeout: Duration,
    ) -> impl MaybeFuture<Output = Result<u16, Box<dyn Error>>> {
        InitAccessoryMaybeFuture {
            interface: self.clone(),
            info,
            timeout,
        }
    }
    fn get_io_endpoints(
        &self,
        buffer_size: usize,
    ) -> Result<(EndpointRead<Bulk>, EndpointWrite<Bulk>), GetIOEndpointsError> {
        if let Some(descriptor) = self.descriptor() {
            let mut endpoints = descriptor.endpoints();

            endpoints
                .find(|e| e.direction() == Direction::In)
                .map(|d| {
                    self.endpoint::<Bulk, In>(d.address())
                        .map(|e| e.reader(buffer_size))
                })
                .transpose()
                .map_err(|e| GetIOEndpointsError::NusbError(e))?
                .zip(
                    endpoints
                        .find(|e| e.direction() == Direction::Out)
                        .map(|d| {
                            self.endpoint::<Bulk, Out>(d.address())
                                .map(|e| e.writer(buffer_size))
                        })
                        .transpose()
                        .map_err(|e| GetIOEndpointsError::NusbError(e))?,
                )
                .ok_or(GetIOEndpointsError::IOEndpointsNotFound)
        } else {
            Err(GetIOEndpointsError::CannotGetDiscriptor)
        }
    }
}

struct InitAccessoryMaybeFuture {
    interface: Interface,
    timeout: Duration,
    info: AccessoryInfo,
}

impl IntoFuture for InitAccessoryMaybeFuture {
    type Output = Result<u16, Box<dyn Error>>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send + 'static>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let ver: u16 = self.interface.get_protocol(self.timeout).await?;
            self.interface.send_info(self.info, self.timeout)?.await?;
            self.interface.start(self.timeout).await?;
            Ok(ver)
        })
    }
}

impl MaybeFuture for InitAccessoryMaybeFuture {
    fn wait(self) -> Self::Output {
        let ver: u16 = self.interface.get_protocol(self.timeout).wait()?;
        self.interface.send_info(self.info, self.timeout)?.wait()?;
        self.interface.start(self.timeout).wait()?;
        Ok(ver)
    }
}

#[derive(Debug)]
pub enum GetIOEndpointsError {
    CannotGetDiscriptor,
    IOEndpointsNotFound,
    NusbError(nusb::Error),
}

impl Display for GetIOEndpointsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", &self)
    }
}

impl Error for GetIOEndpointsError {}
