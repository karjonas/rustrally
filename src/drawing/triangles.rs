//! The triangles of the scenery, the shadows and the headlights.

use super::View;
use super::frame::{Frame, VIEW_HEIGHT};
use crate::numbers::to_int;

/// From the top left corner of the part of the view that shows the track.
#[derive(Clone, Copy, Debug, Default)]
pub struct Corner {
    pub x: i32,
    pub y: i32,
}

pub enum Paint<'a> {
    Plain(u8),
    Shaded([i32; 3]),     // the colour changes evenly between the corners
    Table(&'a [u8; 256]), // each point becomes another one
}

impl View {
    /// Whether some corner is inside the part of the view that shows the track.
    pub fn shows(&self, corners: &[Corner; 3]) -> bool {
        corners.iter().any(|corner| (corner.x - self.half_width).abs() < self.half_width)
            && corners.iter().any(|corner| (corner.y - self.half_height).abs() < self.half_height)
    }
}

#[derive(Clone, Copy, Default)]
struct Side {
    x: f32,
    colour: f32,
}

impl Side {
    fn step_to(self, to: Side, rows: i32) -> Side {
        let step = |from: f32, to: f32| ((to as f64 - from as f64) / rows as f64) as f32;
        Side { x: step(self.x, to.x), colour: step(self.colour, to.colour) }
    }

    fn go_down(&mut self, step: Side) {
        self.x += step.x;
        self.colour += step.colour;
    }
}

impl Frame {
    fn paint_row(&mut self, y: i32, left: Side, right: Side, paint: &Paint) {
        let from = to_int((left.x as f64 + 0.4).floor());
        let to = to_int((right.x as f64 + 0.6).floor());
        let start = from.max(0);
        let end = to.min(self.pitch());
        if start >= end {
            return;
        }
        let row = self.row_mut(start, y, end - start);
        match paint {
            Paint::Plain(colour) => row.fill(*colour),
            Paint::Table(table) => row.iter_mut().for_each(|point| *point = table[*point as usize]),
            Paint::Shaded(_) if left.x == right.x => (),
            Paint::Shaded(_) => {
                let step = ((right.colour as f64 - left.colour as f64) / (to - from) as f64) as f32;
                let mut colour = left.colour as f64;
                for point in row {
                    *point = to_int(colour) as u8;
                    colour += step as f64;
                }
            }
        }
    }

    /// Goes down from the highest corner, between the side to the lowest one and the two sides over
    /// the corner in the middle. `left` is where the track begins.
    pub fn paint_triangle(&mut self, left: i32, corners: &[Corner; 3], paint: &Paint) {
        let [a, b, c] = corners.map(|corner| corner.y);
        let top = match (a >= b, b >= c) {
            (true, true) => 2,
            (true, false) => 1,
            _ if a < c => 0,
            _ => 2,
        };
        let bottom = match (a <= b, b <= c) {
            (true, true) => 2,
            (true, false) => 1,
            _ if a > c => 0,
            _ => 2,
        };
        let (top_y, bottom_y) = (corners[top].y, corners[bottom].y);
        if top_y == bottom_y {
            return;
        }
        let middle = 3 - top - bottom;
        let middle_y = corners[middle].y;
        let side_at = |corner: usize| Side {
            x: (left + corners[corner].x) as f32,
            colour: if let Paint::Shaded(colours) = paint { colours[corner] as f32 } else { 0.0 },
        };
        let (start, turn, end) = (side_at(top), side_at(middle), side_at(bottom));
        let (mut long_side, long_step) = (start, start.step_to(end, bottom_y - top_y));
        let mut short_side = if middle_y == top_y { turn } else { start };
        let mut short_step = if middle_y > top_y { start.step_to(turn, middle_y - top_y) } else { Side::default() };
        for y in top_y..bottom_y {
            if y == middle_y {
                short_step = turn.step_to(end, bottom_y - middle_y);
            }
            if (self.first_line_of_triangles..VIEW_HEIGHT).contains(&y) {
                if short_side.x > long_side.x {
                    self.paint_row(y, long_side, short_side, paint);
                } else {
                    self.paint_row(y, short_side, long_side, paint);
                }
            }
            short_side.go_down(short_step);
            long_side.go_down(long_step);
        }
    }
}
