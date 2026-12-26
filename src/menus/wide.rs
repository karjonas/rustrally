//! In a wide window the background of the menus goes on beside them, as far as the window is wide:
//! desktop/palette.wgsl continues its rays from where they meet and the band of the title as it is at its
//! ends, from the points at the edges of the picture of the original. Here is what it needs of them, and
//! how much the sides are seen.

use crate::computer::{MENU_HEIGHT, MENU_WIDTH};

use std::ops::Range;

const SHADES: u8 = 192; // 32 colours from black to that of the background, which changes
const TITLE: Range<u8> = 96..128; // the colours of the title, from dark red to white
pub const EDGES_WIDTH: usize = 3;

/// For each line of the background: the colour at its left end, the colour at its right end, and 1 if it is
/// a line across the whole picture, else 0. At the right end the picture fades the lowest lines of the title
/// into the background already; beside it they go on in the last colour of the title that they have.
pub fn edges(background: &[u8]) -> Vec<u8> {
    let is_title = |colour: &&u8| TITLE.contains(colour);
    let ends = |line: &[u8]| {
        if line.contains(&SHADES) {
            return [line[0], line[MENU_WIDTH - 1], 0];
        }
        let left = line.iter().find(is_title).unwrap_or(&line[0]);
        let right = line.iter().rfind(is_title).unwrap_or(&line[MENU_WIDTH - 1]);
        [*left, *right, 1]
    };
    background.chunks_exact(MENU_WIDTH).flat_map(ends).collect()
}

const TITLE_LINES: usize = 69; // the band at the top of the background
const RAYS_MEET: (f32, f32) = (534.0, 356.0); // where the rays of the background come from
const STREAK_LENGTH: f32 = 90.0; // how far the streaks of the title go on
const FADING_LENGTH: f32 = 240.0; // how far the rays get darker, to
const DARKEST: f32 = 0.55; // this share of their brightness

/// The same colour of the background or the title, as bright as `factor` says.
fn darker(colour: u8, factor: f32) -> u8 {
    let start = match colour {
        _ if TITLE.contains(&colour) => TITLE.start,
        SHADES..224 => SHADES,
        _ => return colour,
    };
    let level = ((colour - start) as f32 * factor + 0.5).floor() as u8;
    if level == 0 { SHADES } else { start + level }
}

/// How bright a colour of the background is, from 0 to 31. Others count as black.
fn brightness(colour: u8) -> f32 {
    (colour.max(SHADES) - SHADES).min(31) as f32
}

/// The colour of a point beside the background, left of its first column or right of its last one, from its
/// `edges`. The same as `beside` in desktop/palette.wgsl, for the launcher, which is drawn without it.
pub fn beside(edges: &[u8], x: isize, y: usize) -> u8 {
    let edge = |line: usize, column: usize| edges[line * EDGES_WIDTH + column];
    let is_left = x < 0;
    let edge_x = if is_left { 0 } else { MENU_WIDTH as isize - 1 };
    let column = usize::from(!is_left);
    let distance = (x - edge_x).abs() as f32;
    if y < TITLE_LINES {
        let colour = edge(y, column);
        let is_across = edge(y, 2) != 0;
        return if is_across { colour } else { darker(colour, (1.0 - distance / STREAK_LENGTH).max(0.0)) };
    }
    // The colour where the line from the point to the middle of the rays leaves the picture.
    let last_line = edges.len() / EDGES_WIDTH - 1;
    let crossing = RAYS_MEET.1 + (y as f32 - RAYS_MEET.1) * (edge_x as f32 - RAYS_MEET.0) / (x as f32 - RAYS_MEET.0);
    let between = crossing.clamp(TITLE_LINES as f32, last_line as f32);
    let above = between as usize;
    let below = (above + 1).min(last_line);
    let (top, bottom) = (brightness(edge(above, column)), brightness(edge(below, column)));
    let level = top + (bottom - top) * (between - above as f32);
    let fading = 1.0 - (1.0 - DARKEST) * (distance / FADING_LENGTH).min(1.0).powf(1.5);
    SHADES + (level * fading + 0.5).floor() as u8
}

/// How much the sides are seen, from 0 to 1: as much as the menus show of the background, wherever it
/// is. Boxes and panels cover a part of it, also at the edges. Other pictures, such as those of the intro,
/// stay with black beside them.
pub fn seen_sides(points: &[u8], background: &[u8]) -> f32 {
    const STEP: usize = 4; // only every fourth point of every fourth line is compared
    const NONE: f32 = 0.1; // of the points that are compared: as few as this show other pictures
    const ALL: f32 = 0.25; // and as many as this the menus, although boxes cover most of them
    let lines = points.chunks_exact(MENU_WIDTH).zip(background.chunks_exact(MENU_WIDTH)).take(MENU_HEIGHT).step_by(STEP);
    let pairs = lines.flat_map(|(line, background)| line.iter().zip(background).step_by(STEP));
    let (mut same, mut compared) = (0, 0);
    for (point, background) in pairs.filter(|(_, background)| **background != SHADES) {
        // black would also be the same as the black of other pictures
        compared += 1;
        same += usize::from(point == background);
    }
    let share = same as f32 / compared.max(1) as f32;
    ((share - NONE) / (ALL - NONE)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shades that change from point to point, and a band at the top with one line across.
    fn background() -> Vec<u8> {
        let mut picture: Vec<u8> = (0..MENU_WIDTH * MENU_HEIGHT).map(|number| SHADES + (number % 31) as u8 + 1).collect();
        picture[..MENU_WIDTH * 10].fill(SHADES);
        picture[MENU_WIDTH * 3..][..MENU_WIDTH].fill(100);
        picture[MENU_WIDTH * 5..][..MENU_WIDTH].fill(101);
        picture[MENU_WIDTH * 6 - 3..][..3].fill(SHADES + 16); // faded into the background at the right end
        picture
    }

    #[test]
    fn edges_of_the_lines() {
        let picture = background();
        let edges = edges(&picture);
        assert_eq!(edges.len(), EDGES_WIDTH * MENU_HEIGHT);
        assert_eq!(edges[..3], [SHADES, SHADES, 0]);
        assert_eq!(edges[3 * 3..][..3], [100, 100, 1]);
        assert_eq!(edges[3 * 5..][..3], [101, 101, 1], "the colour of the title");
        let line = 200 * MENU_WIDTH;
        assert_eq!(edges[3 * 200..][..3], [picture[line], picture[line + MENU_WIDTH - 1], 1]);
    }

    #[test]
    fn the_background_goes_on_beside_it() {
        let mut picture = background();
        picture[MENU_WIDTH * 100..].fill(SHADES + 20); // rays of one brightness
        let edges = edges(&picture);
        // Right beside it, the rays are as bright as at the edge, and further away they are darker.
        assert_eq!(beside(&edges, -1, 300), SHADES + 20);
        assert_eq!(beside(&edges, MENU_WIDTH as isize, 300), SHADES + 20);
        assert_eq!(beside(&edges, -400, 300), SHADES + 11, "{}", 20.0 * DARKEST);
        assert_eq!(beside(&edges, -50, 3), 100, "a line across goes on");
        assert_eq!(beside(&edges, 50 + MENU_WIDTH as isize, 5), 101, "in the last colour of the title");
    }

    #[test]
    fn sides_are_seen_with_the_background_only() {
        let picture = background();
        assert_eq!(seen_sides(&picture, &picture), 1.0);
        assert_eq!(seen_sides(&vec![0; MENU_WIDTH * MENU_HEIGHT], &picture), 0.0);
        assert_eq!(seen_sides(&vec![SHADES; MENU_WIDTH * MENU_HEIGHT], &picture), 0.0, "black is not the background");
        let mut panel = picture.clone(); // as the player panel in the race sign-up, at the right edge
        panel.chunks_exact_mut(MENU_WIDTH).skip(125).take(224).for_each(|line| line[544..].fill(0));
        assert_eq!(seen_sides(&panel, &picture), 1.0);
        let mut boxes = picture.clone(); // most of the menus covered
        boxes.chunks_exact_mut(MENU_WIDTH).for_each(|line| line[..MENU_WIDTH * 7 / 10].fill(0));
        assert_eq!(seen_sides(&boxes, &picture), 1.0);
        let mut corner = picture.clone(); // a wipe that has only just begun
        corner.chunks_exact_mut(MENU_WIDTH).for_each(|line| line[MENU_WIDTH / 20..].fill(0));
        assert_eq!(seen_sides(&corner, &picture), 0.0);
    }
}
