#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RectI {
    pub fn from_xywh(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(width.min(i32::MAX as u32) as i32),
            bottom: y.saturating_add(height.min(i32::MAX as u32) as i32),
        }
    }

    pub fn width(self) -> u32 {
        self.right.saturating_sub(self.left).max(0) as u32
    }

    pub fn height(self) -> u32 {
        self.bottom.saturating_sub(self.top).max(0) as u32
    }

    pub fn is_valid(self) -> bool {
        self.right > self.left && self.bottom > self.top
    }

    pub fn contains_rect(self, other: Self) -> bool {
        other.is_valid()
            && other.left >= self.left
            && other.top >= self.top
            && other.right <= self.right
            && other.bottom <= self.bottom
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SnapResult {
    pub x: i32,
    pub y: i32,
    pub snapped_x: bool,
    pub snapped_y: bool,
}

pub fn snap_point(x: i32, y: i32, targets: &[RectI], distance: i32) -> SnapResult {
    let mut result = SnapResult {
        x,
        y,
        snapped_x: false,
        snapped_y: false,
    };
    let mut best_x = distance.saturating_add(1);
    let mut best_y = distance.saturating_add(1);

    for target in targets.iter().copied().filter(|rect| rect.is_valid()) {
        let vertical_overlap = y >= target.top - distance && y <= target.bottom + distance;
        let horizontal_overlap = x >= target.left - distance && x <= target.right + distance;

        if vertical_overlap {
            for edge in [target.left, target.right] {
                let delta = (x - edge).abs();
                if delta < best_x {
                    best_x = delta;
                    result.x = edge;
                    result.snapped_x = true;
                }
            }
        }

        if horizontal_overlap {
            for edge in [target.top, target.bottom] {
                let delta = (y - edge).abs();
                if delta < best_y {
                    best_y = delta;
                    result.y = edge;
                    result.snapped_y = true;
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::{RectI, snap_point};

    #[test]
    fn snap_point_uses_nearest_window_edges() {
        let targets = [RectI::from_xywh(100, 100, 400, 300)];
        let result = snap_point(105, 250, &targets, 10);

        assert_eq!(result.x, 100);
        assert!(result.snapped_x);
        assert!(!result.snapped_y);
    }

    #[test]
    fn containment_rejects_a_region_crossing_a_monitor_edge() {
        let monitor = RectI::from_xywh(0, 0, 1920, 1080);
        let inside = RectI::from_xywh(100, 100, 800, 600);
        let outside = RectI::from_xywh(1800, 100, 300, 300);

        assert!(monitor.contains_rect(inside));
        assert!(!monitor.contains_rect(outside));
    }
}
