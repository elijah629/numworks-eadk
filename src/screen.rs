//! RGB565 rectangles at the Epsilon display boundary.

pub const WIDTH: u16 = 320;
pub const HEIGHT: u16 = 240;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RectError {
    Empty,
    OutsideDisplay,
    PixelCount { expected: usize, actual: usize },
}

/// An in-bounds screen origin for the firmware font.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Point {
    x: u16,
    y: u16,
}
impl Point {
    pub const fn new(x: u16, y: u16) -> Result<Self, RectError> {
        if x >= WIDTH || y >= HEIGHT {
            Err(RectError::OutsideDisplay)
        } else {
            Ok(Self { x, y })
        }
    }
}

/// A nonempty, in-bounds rectangle. The memory layout matches EADK.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

impl Rect {
    pub const FULL: Self = Self {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
    };

    #[inline]
    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Result<Self, RectError> {
        if width == 0 || height == 0 {
            return Err(RectError::Empty);
        }
        if x as u32 + width as u32 > WIDTH as u32 || y as u32 + height as u32 > HEIGHT as u32 {
            return Err(RectError::OutsideDisplay);
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }
    pub const fn bounds(self) -> (u16, u16, u16, u16) {
        (self.x, self.y, self.width, self.height)
    }
    pub const fn pixel_count(self) -> usize {
        self.width as usize * self.height as usize
    }
    #[inline]
    pub fn check_pixels(self, pixels: &[u16]) -> Result<(), RectError> {
        let expected = self.pixel_count();
        if pixels.len() != expected {
            return Err(RectError::PixelCount {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(())
    }
}

/// Checked RGB565 rows. It borrows the provided buffer without conversion or allocation.
#[derive(Clone, Copy, Debug)]
pub struct PixelBlock<'a> {
    area: Rect,
    pixels: &'a [u16],
}
impl<'a> PixelBlock<'a> {
    #[inline]
    pub fn new(area: Rect, pixels: &'a [u16]) -> Result<Self, RectError> {
        area.check_pixels(pixels)?;
        Ok(Self { area, pixels })
    }
    #[inline]
    pub const fn area(self) -> Rect {
        self.area
    }
    #[inline]
    pub const fn pixels(self) -> &'a [u16] {
        self.pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_abi_and_checks_geometry() {
        assert_eq!(core::mem::size_of::<Rect>(), 8);
        assert_eq!(core::mem::align_of::<Rect>(), 2);
        assert_eq!(core::mem::offset_of!(Rect, height), 6);
        assert_eq!(Rect::FULL.pixel_count(), 76_800);
        assert_eq!(
            Rect::new(u16::MAX, 0, u16::MAX, 1),
            Err(RectError::OutsideDisplay)
        );
        assert_eq!(Rect::new(0, 0, 0, 1), Err(RectError::Empty));
        let rect = Rect::new(318, 238, 2, 2).unwrap();
        assert_eq!(rect.check_pixels(&[0; 4]), Ok(()));
        assert_eq!(
            rect.check_pixels(&[0; 3]),
            Err(RectError::PixelCount {
                expected: 4,
                actual: 3
            })
        );
    }
}
