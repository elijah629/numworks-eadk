//! Safe foreground access to the Epsilon external-app ABI.
use crate::{
    abi::*,
    input::{rounded_ms, KeyboardState, Poll},
    screen::{PixelBlock, Point, Rect, RectError},
};
use core::{ffi::CStr, marker::PhantomData, time::Duration};

/// Device entry point. The app still owns startup, metadata, and lifecycle.
/// Peripheral handles are borrowed and intended for the app's foreground thread.
#[derive(Default)]
pub struct Epsilon(PhantomData<*mut ()>);

impl Epsilon {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
    #[inline]
    pub fn display(&mut self) -> Display<'_> {
        Display { _device: self }
    }
    #[inline]
    pub fn input(&mut self) -> Input<'_> {
        Input { _device: self }
    }
    #[inline]
    pub fn clock(&mut self) -> Clock<'_> {
        Clock { _device: self }
    }
    #[inline]
    pub fn power(&mut self) -> Power<'_> {
        Power { _device: self }
    }
    #[inline]
    pub fn system(&mut self) -> System<'_> {
        System { _device: self }
    }
}

pub struct Display<'a> {
    _device: &'a mut Epsilon,
}

impl Display<'_> {
    /// Send a checked RGB565 rectangle in one firmware call. No copy is made in Rust.
    #[inline]
    pub fn write_pixels(&mut self, area: Rect, pixels: &[u16]) -> Result<(), RectError> {
        self.write_block(PixelBlock::new(area, pixels)?);
        Ok(())
    }

    /// Send a previously validated block (e.g. reusable artwork).
    #[inline]
    pub fn write_block(&mut self, block: PixelBlock<'_>) {
        // The block's private constructor proves that its slice covers its entire rect.
        unsafe { eadk_display_push_rect(block.area(), block.pixels().as_ptr()) };
    }

    /// Read directly into caller storage, with the same length check as writes.
    #[inline]
    pub fn read_pixels(&mut self, area: Rect, pixels: &mut [u16]) -> Result<(), RectError> {
        area.check_pixels(pixels)?;
        unsafe { eadk_display_pull_rect(area, pixels.as_mut_ptr()) };
        Ok(())
    }

    #[inline]
    pub fn fill(&mut self, area: Rect, color: u16) {
        unsafe { eadk_display_push_rect_uniform(area, color) };
    }

    #[inline]
    pub fn wait_for_vblank(&mut self) -> bool {
        unsafe { eadk_display_wait_for_vblank() }
    }

    /// Use the firmware's font with a NUL-terminated string and no allocation.
    /// For example, use `c"Ready"` as the text.
    pub fn draw_text(&mut self, at: Point, text: &CStr, font: Font, fg: u16, bg: u16) {
        unsafe { eadk_display_draw_string(text.as_ptr(), at, font == Font::Large, fg, bg) };
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Font {
    Small,
    Large,
}

pub struct Input<'a> {
    _device: &'a mut Epsilon,
}
impl Input<'_> {
    /// Wait for an event. Very large waits saturate to EADK's signed millisecond limit.
    #[inline]
    pub fn poll(&mut self, wait: Duration) -> Poll {
        let requested = rounded_ms(wait, i32::MAX as u32) as i32;
        let mut remaining = requested;
        let code = unsafe { eadk_event_get(&mut remaining) };
        Poll::from_firmware(code, remaining.clamp(0, requested))
    }

    /// Read the instantaneous physical keyboard bitmap.
    #[inline]
    pub fn scan(&mut self) -> KeyboardState {
        KeyboardState::from_bits(unsafe { eadk_keyboard_scan() })
    }
}

pub struct Clock<'a> {
    _device: &'a mut Epsilon,
}
impl Clock<'_> {
    /// Sleep for up to one firmware call's representable range.
    #[inline]
    pub fn sleep(&mut self, time: Duration) {
        let ms = rounded_ms(time, u32::MAX);
        if ms != 0 {
            unsafe { eadk_timing_msleep(ms) };
        }
    }

    /// Precise firmware sleep in microseconds, without millisecond rounding.
    #[inline]
    pub fn sleep_us(&mut self, us: u32) {
        if us != 0 {
            unsafe { eadk_timing_usleep(us) };
        }
    }

    #[inline]
    pub fn uptime(&self) -> Duration {
        Duration::from_millis(unsafe { eadk_timing_millis() })
    }
}

pub struct Power<'a> {
    _device: &'a mut Epsilon,
}
impl Power<'_> {
    pub fn brightness(&self) -> u8 {
        unsafe { eadk_backlight_brightness() }
    }
    pub fn set_brightness(&mut self, level: u8) {
        unsafe { eadk_backlight_set_brightness(level) };
    }
    pub fn is_charging(&self) -> bool {
        unsafe { eadk_battery_is_charging() }
    }
    /// Firmware battery-level code, not a percentage.
    pub fn battery_level_code(&self) -> u8 {
        unsafe { eadk_battery_level() }
    }
    pub fn battery_voltage(&self) -> f32 {
        unsafe { eadk_battery_voltage() }
    }
}

pub struct System<'a> {
    _device: &'a mut Epsilon,
}
impl System<'_> {
    pub fn usb_connected(&self) -> bool {
        unsafe { eadk_usb_is_plugged() }
    }
    pub fn random_u32(&mut self) -> u32 {
        unsafe { eadk_random() }
    }

    /// Immutable bytes supplied by the EADK app loader, borrowed from this handle.
    pub fn external_data(&self) -> &[u8] {
        // The official loader initializes these symbols before main and maps
        // the declared byte region for the duration of the running app.
        let (ptr, len) = unsafe { (eadk_external_data, eadk_external_data_size) };
        if ptr.is_null() || len == 0 || len > isize::MAX as usize {
            return &[];
        }
        unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), len) }
    }
}
