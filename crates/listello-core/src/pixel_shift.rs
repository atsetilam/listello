//! Where the picture sits on the panel at a given minute, so that a strip that shows the same
//! thing all day does not wear the same pixels all day.
//!
//! tiny-dfr moved its picture too, with a timer of its own and an animation between positions.
//! Here the whole finished frame moves by whole pixels, one step a minute, on the redraw the
//! clock already causes. Off unless `[general] pixel_shift` turns it on. There is no state to keep: the position follows from the minute.

use listello_protocol::{Touch, TouchPhase};
use listello_surface::Size;

/// How far the picture moves to each side.
const REACH_X: i64 = 8;
/// Up and down there is little room: the strip is 60 pixels tall and buttons use most of it.
const REACH_Y: i64 = 1;

/// `0, 1, .. reach, .. 0, .. -reach, .. -1`, over and over: never more than one pixel a step.
fn swing(step: i64, reach: i64) -> i32 {
    let at = (step + reach).rem_euclid(4 * reach);
    (if at <= 2 * reach {
        at - reach
    } else {
        3 * reach - at
    }) as i32
}

/// The picture's offset, in pixels, right and down. `minute` counts from any fixed point.
pub fn offset(minute: i64) -> (i32, i32) {
    // One vertical step per full horizontal swing, so every combination gets its turn.
    let swings = minute.div_euclid(4 * REACH_X);
    (swing(minute, REACH_X), swing(swings, REACH_Y))
}

/// The touch as the layout understands it, given where the picture was when it was touched.
/// Clamped to the strip, so the outermost pixels still belong to the outermost buttons.
pub fn to_layout(touch: Touch, (dx, dy): (i32, i32), panel: Size) -> Touch {
    if touch.phase == TouchPhase::Up {
        return touch; // carries no position
    }
    let clamp = |v: f64, size: u32| v.clamp(0.0, f64::from(size.saturating_sub(1)));
    Touch {
        x: clamp(touch.x - f64::from(dx), panel.width),
        y: clamp(touch.y - f64::from(dy), panel.height),
        ..touch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn it_moves_one_pixel_at_a_time_and_visits_every_position() {
        let mut seen = HashSet::new();
        for minute in 0..4 * REACH_X * 4 * REACH_Y {
            let (a, b) = (offset(minute), offset(minute + 1));
            assert_eq!((a.0 - b.0).abs(), 1, "minute {minute}");
            assert!((a.1 - b.1).abs() <= 1, "minute {minute}");
            assert!(i64::from(a.0).abs() <= REACH_X && i64::from(a.1).abs() <= REACH_Y);
            seen.insert(a);
        }
        assert_eq!(
            seen.len() as i64,
            (2 * REACH_X + 1) * (2 * REACH_Y + 1),
            "some positions are never used"
        );
    }

    #[test]
    fn touches_follow_the_picture_and_stay_on_the_strip() {
        let panel = Size::new(2008, 60);
        let at = |x, y, phase| Touch {
            slot: 3,
            phase,
            x,
            y,
        };
        let moved = to_layout(at(100.0, 30.0, TouchPhase::Down), (8, -1), panel);
        assert_eq!(moved, at(92.0, 31.0, TouchPhase::Down));
        let left = to_layout(at(2.0, 59.5, TouchPhase::Motion), (8, -1), panel);
        assert_eq!(left, at(0.0, 59.0, TouchPhase::Motion));
        let right = to_layout(at(2007.0, 0.0, TouchPhase::Down), (-8, 1), panel);
        assert_eq!(right, at(2007.0, 0.0, TouchPhase::Down));
        let up = at(0.0, 0.0, TouchPhase::Up);
        assert_eq!(to_layout(up, (8, 1), panel), up);
    }
}
