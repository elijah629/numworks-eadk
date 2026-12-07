# Maintaining numworks-eadk

- Use small Conventional Commits. Keep the public API grouped by peripheral.
- Follow the official public EADK header, not private SVCs or assumptions about firmware memory.
- Keep raw FFI private and allocation-free. Check display buffers before dispatch; retain unknown event codes.
- Run the host tests, ARM smoke build, and ABI symbol audit. Do not claim hardware verification or timings from mock tests.
- Original source is MIT OR Apache-2.0. Preserve required notices for any upstream material.
