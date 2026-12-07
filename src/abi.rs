//! Raw ARM declarations for Epsilon's public external-app boundary.
use crate::screen::{Point, Rect};
use core::ffi::c_char;

extern "C" {
    pub(crate) fn eadk_keyboard_scan() -> u64;
    pub(crate) fn eadk_event_get(timeout: *mut i32) -> u16;
    pub(crate) fn eadk_backlight_set_brightness(value: u8);
    pub(crate) fn eadk_backlight_brightness() -> u8;
    pub(crate) fn eadk_battery_is_charging() -> bool;
    pub(crate) fn eadk_battery_level() -> u8;
    pub(crate) fn eadk_battery_voltage() -> f32;
    pub(crate) fn eadk_display_push_rect(rect: Rect, pixels: *const u16);
    pub(crate) fn eadk_display_push_rect_uniform(rect: Rect, color: u16);
    pub(crate) fn eadk_display_pull_rect(rect: Rect, pixels: *mut u16);
    pub(crate) fn eadk_display_wait_for_vblank() -> bool;
    pub(crate) fn eadk_display_draw_string(
        text: *const c_char,
        at: Point,
        large: bool,
        fg: u16,
        bg: u16,
    );
    pub(crate) fn eadk_timing_usleep(us: u32);
    pub(crate) fn eadk_timing_msleep(ms: u32);
    pub(crate) fn eadk_timing_millis() -> u64;
    pub(crate) static eadk_external_data: *const c_char;
    pub(crate) static eadk_external_data_size: usize;
    pub(crate) fn eadk_usb_is_plugged() -> bool;
    pub(crate) fn eadk_random() -> u32;
}
