#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! A checked, allocation-free subset of the Epsilon external-app ABI.
//! Hardware bindings are gated to physical ARM builds; protocol types are
//! available on the host for previews and tests.

pub mod input;
pub mod screen;

#[cfg(all(feature = "device", target_arch = "arm", target_os = "none"))]
mod device;
#[cfg(all(feature = "device", target_arch = "arm", target_os = "none"))]
pub use device::Epsilon;
