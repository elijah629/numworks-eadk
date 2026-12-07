//! Independent Rust declarations for the small subset of EADK used here.
use crate::{
    input::{rounded_ms, Poll},
    screen::{Rect, RectError},
};
use core::time::Duration;

extern "C" {
    fn eadk_event_get(timeout: *mut i32) -> u16;
    fn eadk_display_push_rect(rect: Rect, pixels: *const u16);
    fn eadk_display_push_rect_uniform(rect: Rect, color: u16);
    fn eadk_display_pull_rect(rect: Rect, pixels: *mut u16);
    fn eadk_display_wait_for_vblank() -> bool;
    fn eadk_timing_msleep(ms: u32);
    fn eadk_timing_millis() -> u64;
    fn eadk_random() -> u32;
    fn eadk_usb_is_plugged() -> bool;
}

/// Foreground Epsilon device adapter. The executable owns startup and app metadata.
pub struct Epsilon;
impl Epsilon {
    pub const fn new() -> Self {
        Self
    }

    pub fn poll(&mut self, wait: Duration) -> Poll {
        let mut remaining = rounded_ms(wait, i32::MAX as u64) as i32;
        // The firmware is allowed to update the timeout. Decode its integer return afterward.
        let code = unsafe { eadk_event_get(&mut remaining) };
        Poll::from_firmware(code, remaining)
    }

    pub fn write_pixels(&mut self, rect: Rect, rgb565: &[u16]) -> Result<(), RectError> {
        rect.check_pixels(rgb565)?;
        // EADK copies during the call; the checked slice spans the entire rectangle.
        unsafe { eadk_display_push_rect(rect, rgb565.as_ptr()) };
        Ok(())
    }

    pub fn read_pixels(&mut self, rect: Rect, rgb565: &mut [u16]) -> Result<(), RectError> {
        rect.check_pixels(rgb565)?;
        unsafe { eadk_display_pull_rect(rect, rgb565.as_mut_ptr()) };
        Ok(())
    }

    pub fn fill(&mut self, rect: Rect, color: u16) {
        unsafe { eadk_display_push_rect_uniform(rect, color) };
    }

    /// Firmware reports whether vertical blank was observed.
    pub fn wait_for_vblank(&mut self) -> bool {
        unsafe { eadk_display_wait_for_vblank() }
    }

    pub fn sleep(&mut self, time: Duration) {
        let ms = rounded_ms(time, u32::MAX as u64) as u32;
        if ms != 0 {
            unsafe { eadk_timing_msleep(ms) };
        }
    }

    pub fn uptime(&self) -> Duration {
        Duration::from_millis(unsafe { eadk_timing_millis() })
    }
    pub fn random_u32(&mut self) -> u32 {
        unsafe { eadk_random() }
    }
    pub fn usb_connected(&self) -> bool {
        unsafe { eadk_usb_is_plugged() }
    }
}

impl Default for Epsilon {
    fn default() -> Self {
        Self::new()
    }
}
