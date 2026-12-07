#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(not(all(feature = "device", target_arch = "arm", target_os = "none")))]
fn main() {}

#[cfg(all(feature = "device", target_arch = "arm", target_os = "none"))]
mod calculator {
    use core::time::Duration;
    use numworks_eadk::{input::Event, screen::Rect, Epsilon};

    #[used]
    #[link_section = ".rodata.eadk_app_name"]
    static NAME: [u8; 10] = *b"EADK Demo\0";
    #[used]
    #[link_section = ".rodata.eadk_api_level"]
    static API: u32 = 0;
    #[used]
    #[link_section = ".rodata.eadk_app_icon"]
    static ICON: [u8; include_bytes!("assets/demo.nwi").len()] = *include_bytes!("assets/demo.nwi");

    #[no_mangle]
    pub extern "C" fn main() {
        let mut device = Epsilon::new();
        let rect = Rect::new(152, 112, 16, 16).unwrap();
        device.fill(Rect::FULL, 0x18e3);
        let mut work = [0u16; 256];
        if device.read_pixels(rect, &mut work).is_err() {
            return;
        }
        let _ = device.wait_for_vblank();
        loop {
            match device.poll(Duration::from_secs(30)).event {
                Event::Back | Event::Home | Event::Terminate => break,
                Event::Power => device.fill(Rect::FULL, 0x18e3),
                Event::Ok => {
                    let color = device.random_u32() as u16;
                    work.fill(color);
                    let _ = device.write_pixels(rect, &work);
                }
                _ => {}
            }
        }
    }

    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
        let mut device = Epsilon::new();
        loop {
            device.sleep(Duration::from_millis(50));
        }
    }
}
