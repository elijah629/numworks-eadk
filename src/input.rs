//! Key and lifecycle events without assuming all firmware values are known.
use core::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Left,
    Up,
    Down,
    Right,
    Ok,
    Back,
    Home,
    Power,
    Toolbox,
    Backspace,
    Execute,
    Clear,
    Digit(u8),
    Timeout,
    Terminate,
    Other(u16),
}

impl Event {
    /// Preserve unrecognized firmware codes instead of interpreting arbitrary
    /// values as Rust enum discriminants.
    pub const fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Left,
            1 => Self::Up,
            2 => Self::Down,
            3 => Self::Right,
            4 => Self::Ok,
            5 => Self::Back,
            6 => Self::Home,
            8 => Self::Power,
            16 => Self::Toolbox,
            17 => Self::Backspace,
            52 => Self::Execute,
            71 => Self::Clear,
            48 => Self::Digit(0),
            42..=44 => Self::Digit((code - 41) as u8),
            36..=38 => Self::Digit((code - 32) as u8),
            30..=32 => Self::Digit((code - 23) as u8),
            217 => Self::Terminate,
            255 => Self::Timeout,
            other => Self::Other(other),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Poll {
    /// Decoded event. Lesser-used numeric codes remain available as Other.
    pub event: Event,
    pub raw_code: u16,
    /// Remaining wait as reported by firmware, not elapsed wall time.
    pub remaining: Duration,
}
impl Poll {
    #[cfg(any(test, all(feature = "device", target_arch = "arm", target_os = "none")))]
    pub(crate) fn from_firmware(code: u16, millis: i32) -> Self {
        Self {
            event: Event::from_code(code),
            raw_code: code,
            remaining: Duration::from_millis(millis.max(0) as u64),
        }
    }
}

/// Convert to representable milliseconds, rounding a nonzero fraction up.
#[cfg(any(test, all(feature = "device", target_arch = "arm", target_os = "none")))]
pub(crate) fn rounded_ms(duration: Duration, max: u64) -> u64 {
    (duration.as_millis() + u128::from(duration.subsec_nanos() % 1_000_000 != 0)).min(max as u128)
        as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_timeout_and_unrecognized_event_codes() {
        let p = Poll::from_firmware(0xfffe, 978);
        assert_eq!(p.event, Event::Other(0xfffe));
        assert_eq!(p.raw_code, 0xfffe);
        assert_eq!(p.remaining, Duration::from_millis(978));
        for (code, event) in [
            (8, Event::Power),
            (52, Event::Execute),
            (217, Event::Terminate),
            (255, Event::Timeout),
            (42, Event::Digit(1)),
        ] {
            assert_eq!(Event::from_code(code), event);
        }
        assert_eq!(Poll::from_firmware(255, -1).remaining, Duration::ZERO);
    }

    #[test]
    fn wait_never_wraps_or_polls_early() {
        assert_eq!(rounded_ms(Duration::MAX, i32::MAX as u64), i32::MAX as u64);
        assert_eq!(rounded_ms(Duration::from_nanos(1), 100), 1);
        assert_eq!(rounded_ms(Duration::from_millis(1), 100), 1);
        assert_eq!(rounded_ms(Duration::ZERO, 100), 0);
    }
}
