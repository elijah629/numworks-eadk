use crate::{
    input::{Event, Key},
    screen::{PixelBlock, Point, Rect, RectError},
    Epsilon, Font,
};
use core::{
    ffi::c_char,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

static WRITES: AtomicU32 = AtomicU32::new(0);
static READS: AtomicU32 = AtomicU32::new(0);
static REQUEST: AtomicU32 = AtomicU32::new(0);
static BRIGHTNESS: AtomicU32 = AtomicU32::new(120);
static MILLI: AtomicU32 = AtomicU32::new(0);
static MICRO: AtomicU32 = AtomicU32::new(0);
static DATA: &[u8] = b"eadk";

#[no_mangle]
static mut eadk_external_data: *const c_char = DATA.as_ptr().cast();
#[no_mangle]
static eadk_external_data_size: usize = 4;
#[no_mangle]
extern "C" fn eadk_event_get(t: *mut i32) -> u16 {
    unsafe {
        REQUEST.store(*t as u32, Ordering::Relaxed);
        *t -= 5;
    }
    0xfffe
}
#[no_mangle]
extern "C" fn eadk_keyboard_scan() -> u64 {
    (1u64 << 52) | (1u64 << 1)
}
#[no_mangle]
extern "C" fn eadk_display_push_rect(r: Rect, p: *const u16) {
    assert_eq!(r.bounds(), (10, 10, 2, 2));
    assert_eq!(unsafe { core::slice::from_raw_parts(p, 4) }, &[1, 2, 3, 4]);
    WRITES.fetch_add(1, Ordering::Relaxed);
}
#[no_mangle]
extern "C" fn eadk_display_pull_rect(r: Rect, p: *mut u16) {
    assert_eq!(r.pixel_count(), 4);
    unsafe {
        core::slice::from_raw_parts_mut(p, 4).fill(7);
    }
    READS.fetch_add(1, Ordering::Relaxed);
}
#[no_mangle]
extern "C" fn eadk_display_push_rect_uniform(r: Rect, c: u16) {
    assert_eq!((r, c), (Rect::FULL, 0x1234));
}
#[no_mangle]
extern "C" fn eadk_display_wait_for_vblank() -> bool {
    false
}
#[no_mangle]
extern "C" fn eadk_display_draw_string(p: *const c_char, at: Point, large: bool, fg: u16, bg: u16) {
    assert_eq!(unsafe { core::ffi::CStr::from_ptr(p) }, c"ready");
    assert_eq!(at, Point::new(4, 5).unwrap());
    assert_eq!((large, fg, bg), (true, 0xffff, 0));
}
#[no_mangle]
extern "C" fn eadk_backlight_set_brightness(value: u8) {
    BRIGHTNESS.store(value.into(), Ordering::Relaxed);
}
#[no_mangle]
extern "C" fn eadk_backlight_brightness() -> u8 {
    BRIGHTNESS.load(Ordering::Relaxed) as u8
}
#[no_mangle]
extern "C" fn eadk_battery_is_charging() -> bool {
    true
}
#[no_mangle]
extern "C" fn eadk_battery_level() -> u8 {
    3
}
#[no_mangle]
extern "C" fn eadk_battery_voltage() -> f32 {
    3.75
}
#[no_mangle]
extern "C" fn eadk_timing_msleep(ms: u32) {
    MILLI.store(ms, Ordering::Relaxed);
}
#[no_mangle]
extern "C" fn eadk_timing_usleep(us: u32) {
    MICRO.store(us, Ordering::Relaxed);
}
#[no_mangle]
extern "C" fn eadk_timing_millis() -> u64 {
    (1u64 << 42) + 7
}
#[no_mangle]
extern "C" fn eadk_usb_is_plugged() -> bool {
    true
}
#[no_mangle]
extern "C" fn eadk_random() -> u32 {
    0x12345678
}

#[test]
fn crosses_every_native_abi_boundary_and_checks_buffers_before_dispatch() {
    let mut hw = Epsilon::new();
    let rect = Rect::new(10, 10, 2, 2).unwrap();
    let invalid = Err(RectError::PixelCount {
        expected: 4,
        actual: 3,
    });
    assert_eq!(hw.display().write_pixels(rect, &[0; 3]), invalid);
    assert_eq!(hw.display().read_pixels(rect, &mut [0; 3]), invalid);
    assert_eq!(WRITES.load(Ordering::Relaxed), 0);
    assert_eq!(READS.load(Ordering::Relaxed), 0);
    hw.display().write_pixels(rect, &[1, 2, 3, 4]).unwrap();
    hw.display()
        .write_block(PixelBlock::new(rect, &[1, 2, 3, 4]).unwrap());
    assert_eq!(WRITES.load(Ordering::Relaxed), 2);
    let mut out = [0; 4];
    hw.display().read_pixels(rect, &mut out).unwrap();
    assert_eq!(out, [7; 4]);
    hw.display().fill(Rect::FULL, 0x1234);
    assert!(!hw.display().wait_for_vblank());
    hw.display()
        .draw_text(Point::new(4, 5).unwrap(), c"ready", Font::Large, 0xffff, 0);
    let event = hw.input().poll(Duration::from_millis(12));
    assert_eq!(REQUEST.load(Ordering::Relaxed), 12);
    assert_eq!(
        (event.event, event.remaining),
        (Event::Other(0xfffe), Duration::from_millis(7))
    );
    let keys = hw.input().scan();
    assert!(keys.is_pressed(Key::Exe) && keys.is_pressed(Key::Up));
    assert!(!keys.is_pressed(Key::OnOff));
    hw.clock().sleep(Duration::from_nanos(1));
    hw.clock().sleep_us(15);
    assert_eq!(
        (MILLI.load(Ordering::Relaxed), MICRO.load(Ordering::Relaxed)),
        (1, 15)
    );
    assert_eq!(hw.clock().uptime(), Duration::from_millis((1u64 << 42) + 7));
    hw.power().set_brightness(25);
    assert_eq!(hw.power().brightness(), 25);
    assert_eq!(
        (
            hw.power().is_charging(),
            hw.power().battery_level_code(),
            hw.power().battery_voltage()
        ),
        (true, 3, 3.75)
    );
    assert!(hw.system().usb_connected());
    assert_eq!(hw.system().random_u32(), 0x12345678);
    assert_eq!(hw.system().external_data(), b"eadk");
}
