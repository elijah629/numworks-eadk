//! Key and lifecycle events without assuming all firmware values are known.
use core::time::Duration;

/// Physical keys defined by the public EADK header.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Left = 0,
    Up = 1,
    Down = 2,
    Right = 3,
    Ok = 4,
    Back = 5,
    Home = 6,
    OnOff = 8,
    Shift = 12,
    Alpha = 13,
    Xnt = 14,
    Var = 15,
    Toolbox = 16,
    Backspace = 17,
    Exp = 18,
    Ln = 19,
    Log = 20,
    Imaginary = 21,
    Comma = 22,
    Power = 23,
    Sine = 24,
    Cosine = 25,
    Tangent = 26,
    Pi = 27,
    Sqrt = 28,
    Square = 29,
    Seven = 30,
    Eight = 31,
    Nine = 32,
    LeftParenthesis = 33,
    RightParenthesis = 34,
    Four = 36,
    Five = 37,
    Six = 38,
    Multiplication = 39,
    Division = 40,
    One = 42,
    Two = 43,
    Three = 44,
    Plus = 45,
    Minus = 46,
    Zero = 48,
    Dot = 49,
    Ee = 50,
    Ans = 51,
    Exe = 52,
}

/// Raw keyboard bitmap, independent of shifted key and text events.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyboardState(u64);
impl KeyboardState {
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }
    pub const fn bits(self) -> u64 {
        self.0
    }
    pub const fn is_pressed(self, key: Key) -> bool {
        self.0 & (1u64 << key as u8) != 0
    }
    pub const fn pressed_since(self, older: Self) -> Self {
        Self(self.0 & !older.0)
    }
    pub const fn released_since(self, older: Self) -> Self {
        Self(older.0 & !self.0)
    }
}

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
pub(crate) fn rounded_ms(duration: Duration, max: u32) -> u32 {
    let seconds = duration.as_secs();
    if seconds > u64::from(max / 1_000) {
        return max;
    }
    // Once bounded, all remaining arithmetic fits in u32; no u128 on ARM.
    let ms = (seconds as u32) * 1_000;
    let subms = duration.subsec_nanos().div_ceil(1_000_000);
    ms.saturating_add(subms).min(max)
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
        assert_eq!(rounded_ms(Duration::MAX, i32::MAX as u32), i32::MAX as u32);
        assert_eq!(rounded_ms(Duration::from_nanos(1), 100), 1);
        assert_eq!(rounded_ms(Duration::from_millis(1), 100), 1);
        assert_eq!(rounded_ms(Duration::ZERO, 100), 0);
    }
}
