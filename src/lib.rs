#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Allocation-free access to the public Epsilon external-app ABI.

pub mod input;
pub mod screen;

#[cfg(any(test, all(feature = "device", target_arch = "arm", target_os = "none")))]
mod abi;
#[cfg(any(test, all(feature = "device", target_arch = "arm", target_os = "none")))]
mod device;
#[cfg(any(test, all(feature = "device", target_arch = "arm", target_os = "none")))]
pub use device::{Clock, Display, Epsilon, Font, Input, Power, System};

#[cfg(test)]
mod firmware_tests;
