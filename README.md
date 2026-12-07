# numworks-eadk

A small, dependency-free Rust adapter for the **public Epsilon external-app
ABI**. It does not define an allocator, entry point, panic handler or display
buffer. The `device` feature enables ARM firmware calls; event and rectangle
types also work in host tests.

```rust,ignore
let mut hw = numworks_eadk::Epsilon::new();
let area = numworks_eadk::screen::Rect::new(0, 0, 16, 8)?;
hw.write_pixels(area, &pixels)?;
let input = hw.poll(core::time::Duration::from_millis(250));
match input.event {
    numworks_eadk::input::Event::Power => repaint(),
    numworks_eadk::input::Event::Timeout => {},
    event => on_key(event),
}
```

`Rect` validates bounds on construction. The read and write calls validate
slice length before touching firmware. `Poll` preserves the remaining wait
and unknown numeric codes along with the typed event. VBlank reports the
firmware result instead of discarding it.

This is intentionally not a complete SDK or an official NumWorks project.
See the [public EADK header](https://github.com/numworks/epsilon/blob/master/epsilon/eadk/include/eadk/eadk.h)
and [official Rust example](https://github.com/numworks/epsilon/tree/master/epsilon/external_apps/sample_rust).
Host tests do not emulate the hardware or prove N0120 startup behavior.

```sh
cargo test --locked
cargo rustc --release --features device --target thumbv7em-none-eabihf --example smoke -- \
  -C link-arg=--relocatable -C link-arg=--gc-sections -C link-arg=--entry=main
```

MIT OR Apache-2.0.
