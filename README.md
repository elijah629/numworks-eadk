# numworks-eadk

A small `no_std` Rust interface to Epsilon's public external-app ABI. It has no
dependencies, allocator, entry point, or display buffer. Select the `device`
feature for ARM firmware calls; event and geometry types also work on the host.

```rust,ignore
use core::time::Duration;
use numworks_eadk::{input::Event, screen::Rect, Epsilon};

let mut hw = Epsilon::new();
let tile = Rect::new(0, 0, 16, 8)?;
hw.display().write_pixels(tile, &pixels)?;
let press = hw.input().poll(Duration::from_millis(250));
if press.event == Event::Power {
    repaint();
}
```

## API

| Handle | Public EADK coverage |
| --- | --- |
| `display()` | RGB565 rectangle write/read/fill, firmware fonts, VBlank |
| `input()` | Physical keyboard bitmap, timed events and remaining timeout |
| `clock()` | Millisecond and microsecond waits, monotonic firmware timer |
| `power()` | Backlight read/set, battery voltage, level code, charging |
| `system()` | USB presence, random values, borrowed app data |

Pixels stay in the caller's buffer. For a repeatedly used image, `PixelBlock`
validates the rectangle and buffer once; each `write_block` makes one native
call. Unknown key codes remain available rather than being coerced into an enum.
Large waits saturate to the ABI's integer limit; the firmware's battery-level
code is returned as-is, not presented as a percentage.

The ARM smoke app covers all 17 native function symbols and two loader data
symbols in the [public EADK header][header]. The inline key helper is available
as `KeyboardState::is_pressed`. Emscripten shims and firmware-internal calls
outside that header aren't exposed. Native APIs are intended for the Epsilon
foreground app thread; the executable owns metadata and startup.

## Checks

```sh
cargo test --locked --all-features
cargo rustc --release --features device --target thumbv7em-none-eabihf --example smoke -- \
  -C link-arg=--relocatable -C link-arg=--gc-sections -C link-arg=--entry=main
python3 tools/check-abi.py /path/to/eadk.h target/thumbv7em-none-eabihf/release/examples/smoke
```

The host test supplies mock firmware symbols to check marshalling and buffer
validation across the ABI. It does not measure LCD timing or certify startup
behavior on specific hardware. For installation and app setup, refer to the
[official Epsilon Rust sample][sample].

## License

MIT OR Apache-2.0. This project is independent and is not an official NumWorks SDK.

[header]: https://github.com/numworks/epsilon/blob/ea4d93bac83ccdf2ab7bc562e994408f3be11d60/epsilon/eadk/include/eadk/eadk.h
[sample]: https://github.com/numworks/epsilon/tree/master/epsilon/external_apps/sample_rust
