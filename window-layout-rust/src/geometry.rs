#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
}

pub fn snap(area: Rect, side: Side, limits: Limits) -> Option<Rect> {
    let width = area.right.checked_sub(area.left)?;
    let height = area.bottom.checked_sub(area.top)?;
    if width <= 0
        || height <= 0
        || limits.min_width < 0
        || limits.min_height < 0
        || limits.max_width < 1
        || limits.max_height < 1
        || limits.max_width < limits.min_width
        || limits.max_height < limits.min_height
        || limits.min_width > width
        || limits.min_height > height
    {
        return None;
    }

    let (wanted_width, wanted_height) = match side {
        Side::Left => (width / 2, height),
        Side::Right => (width - width / 2, height),
        Side::Top => (width, height / 2),
        Side::Bottom => (width, height - height / 2),
    };
    let new_width = wanted_width.clamp(limits.min_width.max(1), limits.max_width.min(width));
    let new_height = wanted_height.clamp(limits.min_height.max(1), limits.max_height.min(height));
    let left = match side {
        Side::Right => area.right.checked_sub(new_width)?,
        _ => area.left,
    };
    let top = match side {
        Side::Bottom => area.bottom.checked_sub(new_height)?,
        _ => area.top,
    };
    Some(Rect {
        left,
        top,
        right: left.checked_add(new_width)?,
        bottom: top.checked_add(new_height)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        left: -1001,
        top: 20,
        right: 0,
        bottom: 821,
    };
    const LIMITS: Limits = Limits {
        min_width: 1,
        min_height: 1,
        max_width: 5000,
        max_height: 5000,
    };

    #[test]
    fn snaps_each_side_on_a_negative_origin_and_odd_dimensions() {
        assert_eq!(
            snap(AREA, Side::Left, LIMITS),
            Some(Rect {
                left: -1001,
                top: 20,
                right: -501,
                bottom: 821
            })
        );
        assert_eq!(
            snap(AREA, Side::Right, LIMITS),
            Some(Rect {
                left: -501,
                top: 20,
                right: 0,
                bottom: 821
            })
        );
        assert_eq!(
            snap(AREA, Side::Top, LIMITS),
            Some(Rect {
                left: -1001,
                top: 20,
                right: 0,
                bottom: 420
            })
        );
        assert_eq!(
            snap(AREA, Side::Bottom, LIMITS),
            Some(Rect {
                left: -1001,
                top: 420,
                right: 0,
                bottom: 821
            })
        );
    }

    #[test]
    fn applies_limits_and_keeps_the_requested_edge_anchored() {
        let limits = Limits {
            min_width: 700,
            min_height: 100,
            max_width: 900,
            max_height: 600,
        };
        assert_eq!(
            snap(AREA, Side::Right, limits),
            Some(Rect {
                left: -700,
                top: 20,
                right: 0,
                bottom: 620
            })
        );
        assert_eq!(
            snap(AREA, Side::Bottom, limits),
            Some(Rect {
                left: -1001,
                top: 420,
                right: -101,
                bottom: 821
            })
        );
    }

    #[test]
    fn zero_minimum_means_no_minimum_size_constraint() {
        let limits = Limits {
            min_width: 0,
            min_height: 0,
            ..LIMITS
        };
        assert_eq!(
            snap(AREA, Side::Left, limits),
            snap(AREA, Side::Left, LIMITS)
        );
    }

    #[test]
    fn rejects_invalid_areas_and_limits_that_cannot_fit() {
        assert_eq!(
            snap(
                Rect {
                    right: -1001,
                    ..AREA
                },
                Side::Left,
                LIMITS
            ),
            None
        );
        assert_eq!(
            snap(
                AREA,
                Side::Left,
                Limits {
                    min_width: 1002,
                    ..LIMITS
                }
            ),
            None
        );
        assert_eq!(
            snap(
                AREA,
                Side::Left,
                Limits {
                    min_width: 0,
                    max_width: 0,
                    ..LIMITS
                }
            ),
            None
        );
        assert_eq!(
            snap(
                AREA,
                Side::Left,
                Limits {
                    min_width: -1,
                    ..LIMITS
                }
            ),
            None
        );
        assert_eq!(
            snap(
                AREA,
                Side::Left,
                Limits {
                    max_height: 0,
                    ..LIMITS
                }
            ),
            None
        );
        assert_eq!(
            snap(
                Rect {
                    left: i32::MIN,
                    right: i32::MAX,
                    ..AREA
                },
                Side::Left,
                LIMITS
            ),
            None
        );
    }
}
