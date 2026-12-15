//! Screen geometry: rectangles, displays and resolution-independent placement.
//!
//! Window bounds are saved *normalized* (as fractions of a display's work area)
//! so a layout saved on one monitor setup can be restored on another (KF-005).

use serde::{Deserialize, Serialize};

/// A rectangle in physical screen pixels. `x`/`y` may be negative on
/// multi-monitor setups where a display sits left of or above the primary one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Exclusive right edge, computed without overflow.
    pub fn right(&self) -> i64 {
        i64::from(self.x) + i64::from(self.width)
    }

    /// Exclusive bottom edge, computed without overflow.
    pub fn bottom(&self) -> i64 {
        i64::from(self.y) + i64::from(self.height)
    }

    /// Area shared with `other`, in square pixels (0 when they do not overlap).
    pub fn intersection_area(&self, other: &Rect) -> u64 {
        let left = i64::from(self.x).max(i64::from(other.x));
        let top = i64::from(self.y).max(i64::from(other.y));
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right <= left || bottom <= top {
            0
        } else {
            // Both factors are positive and fit in u32 range, so the product fits in u64.
            ((right - left) as u64) * ((bottom - top) as u64)
        }
    }

    /// `true` when the rectangle has no area.
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// A monitor as reported by the platform adapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Display {
    /// Stable identifier from the platform (for example a device path).
    pub id: String,
    /// Usable area, excluding the taskbar and other reserved space.
    pub work_area: Rect,
    /// `true` for the operating system's primary display.
    #[serde(default)]
    pub primary: bool,
}

/// Window bounds expressed as fractions of a display's work area.
///
/// `x = 0.5, width = 0.5` means "right half of the display".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NormalizedRect {
    pub display_id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl NormalizedRect {
    /// Rejects NaN/infinite values and sizes that are not positive. Positions
    /// may be slightly outside `0..=1` because windows can hang off-screen;
    /// [`clamp_to`] fixes that at restore time.
    pub fn is_valid(&self) -> bool {
        let finite = [self.x, self.y, self.width, self.height]
            .iter()
            .all(|v| v.is_finite());
        finite
            && self.width > 0.0
            && self.height > 0.0
            && self.width <= 4.0
            && self.height <= 4.0
            && (-4.0..=4.0).contains(&self.x)
            && (-4.0..=4.0).contains(&self.y)
    }
}

/// Converts absolute bounds to fractions of `display`'s work area.
pub fn normalize(rect: &Rect, display: &Display) -> NormalizedRect {
    let area = &display.work_area;
    let w = f64::from(area.width.max(1));
    let h = f64::from(area.height.max(1));
    NormalizedRect {
        display_id: display.id.clone(),
        x: (f64::from(rect.x) - f64::from(area.x)) / w,
        y: (f64::from(rect.y) - f64::from(area.y)) / h,
        width: f64::from(rect.width) / w,
        height: f64::from(rect.height) / h,
    }
}

/// Converts normalized bounds back to absolute pixels on `display`.
/// The result is not clamped; call [`clamp_to`] afterwards.
pub fn denormalize(n: &NormalizedRect, display: &Display) -> Rect {
    let area = &display.work_area;
    let w = f64::from(area.width);
    let h = f64::from(area.height);
    let to_i32 = |v: f64| v.round().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
    let to_u32 = |v: f64| v.round().clamp(1.0, f64::from(u32::MAX)) as u32;
    Rect {
        x: to_i32(f64::from(area.x) + n.x * w),
        y: to_i32(f64::from(area.y) + n.y * h),
        width: to_u32(n.width * w),
        height: to_u32(n.height * h),
    }
}

/// Shrinks `rect` to fit inside `area` and then moves it so it is fully visible.
pub fn clamp_to(rect: &Rect, area: &Rect) -> Rect {
    let width = rect.width.min(area.width).max(1);
    let height = rect.height.min(area.height).max(1);
    let max_x = area.right() - i64::from(width);
    let max_y = area.bottom() - i64::from(height);
    let x = i64::from(rect.x).clamp(i64::from(area.x), max_x.max(i64::from(area.x)));
    let y = i64::from(rect.y).clamp(i64::from(area.y), max_y.max(i64::from(area.y)));
    Rect {
        // The clamps above keep x/y inside the area's i32 range.
        x: x as i32,
        y: y as i32,
        width,
        height,
    }
}

/// The primary display, or the first one if none is flagged primary.
pub fn primary_display(displays: &[Display]) -> Option<&Display> {
    displays
        .iter()
        .find(|d| d.primary)
        .or_else(|| displays.first())
}

/// The display that shows the largest part of `rect`, falling back to the primary display.
pub fn display_for<'a>(rect: &Rect, displays: &'a [Display]) -> Option<&'a Display> {
    let best = displays
        .iter()
        .map(|d| (d.work_area.intersection_area(rect), d))
        .filter(|(area, _)| *area > 0)
        .max_by_key(|(area, _)| *area)
        .map(|(_, d)| d);
    best.or_else(|| primary_display(displays))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(id: &str, x: i32, y: i32, w: u32, h: u32, primary: bool) -> Display {
        Display {
            id: id.into(),
            work_area: Rect::new(x, y, w, h),
            primary,
        }
    }

    #[test]
    fn normalize_round_trips_on_same_display() {
        let d = display("A", 0, 0, 1920, 1040, true);
        let r = Rect::new(960, 0, 960, 1040);
        let n = normalize(&r, &d);
        assert!((n.x - 0.5).abs() < 1e-9);
        assert!((n.width - 0.5).abs() < 1e-9);
        assert_eq!(denormalize(&n, &d), r);
    }

    #[test]
    fn denormalize_scales_to_a_different_resolution() {
        let big = display("A", 0, 0, 2560, 1400, true);
        let n = NormalizedRect {
            display_id: "A".into(),
            x: 0.5,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        };
        assert_eq!(denormalize(&n, &big), Rect::new(1280, 0, 1280, 1400));
    }

    #[test]
    fn clamp_moves_offscreen_window_back_into_view() {
        let area = Rect::new(0, 0, 1920, 1040);
        let r = Rect::new(1800, 900, 400, 300);
        assert_eq!(clamp_to(&r, &area), Rect::new(1520, 740, 400, 300));
    }

    #[test]
    fn clamp_shrinks_window_larger_than_display() {
        let area = Rect::new(-1280, 0, 1280, 1000);
        let r = Rect::new(-2000, -50, 3000, 1200);
        assert_eq!(clamp_to(&r, &area), Rect::new(-1280, 0, 1280, 1000));
    }

    #[test]
    fn clamp_keeps_fully_visible_window_unchanged() {
        let area = Rect::new(0, 0, 1920, 1040);
        let r = Rect::new(100, 100, 800, 600);
        assert_eq!(clamp_to(&r, &area), r);
    }

    #[test]
    fn display_for_picks_largest_overlap() {
        let displays = vec![
            display("left", -1920, 0, 1920, 1080, false),
            display("main", 0, 0, 1920, 1080, true),
        ];
        let mostly_left = Rect::new(-1500, 10, 1600, 500);
        assert_eq!(
            display_for(&mostly_left, &displays).map(|d| d.id.as_str()),
            Some("left")
        );
    }

    #[test]
    fn display_for_falls_back_to_primary_when_offscreen() {
        let displays = vec![
            display("second", 1920, 0, 1920, 1080, false),
            display("main", 0, 0, 1920, 1080, true),
        ];
        let lost = Rect::new(9000, 9000, 100, 100);
        assert_eq!(
            display_for(&lost, &displays).map(|d| d.id.as_str()),
            Some("main")
        );
    }

    #[test]
    fn normalized_rect_rejects_nan_and_non_positive_sizes() {
        let mut n = NormalizedRect {
            display_id: "A".into(),
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 0.5,
        };
        assert!(n.is_valid());
        n.width = f64::NAN;
        assert!(!n.is_valid());
        n.width = 0.0;
        assert!(!n.is_valid());
    }

    #[test]
    fn intersection_handles_extreme_coordinates_without_overflow() {
        let a = Rect::new(i32::MAX - 10, i32::MAX - 10, u32::MAX, u32::MAX);
        let b = Rect::new(i32::MAX - 5, i32::MAX - 5, 10, 10);
        assert_eq!(a.intersection_area(&b), 100);
    }
}
