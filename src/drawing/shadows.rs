//! The shadows on the track, a mesh of triangles of the file TRx-SHA.BPK.

use super::View;
use super::frame::Frame;
use super::triangles::{Corner, Paint};
use crate::diagnostics::log;
use crate::files::{Files, numbers, table};
use crate::race::track::{Track, track_file};

const MOST: usize = 1024; // vertices, and triangles

#[derive(Default)]
pub struct Shadows {
    pub vertices: Vec<Corner>, // on the track
    pub triangles: Vec<[i32; 3]>,
    pub table: Vec<u8>, // the darker colour of each colour
}

impl Shadows {
    pub fn load(files: &mut dyn Files, track_name: &str) -> Shadows {
        let packed = track_file(files, track_name, "SHA.BPK");
        let header = numbers(&files.unpacked(&packed, 0, 8));
        let (vertices, triangles) = (header[0] as usize, header[1] as usize);
        log(&format!("race shadows: vertices={vertices} triangles={triangles}"));
        let table = files.read("ENGINE.BPA", "VARJO.TAB");
        if vertices > MOST || triangles > MOST {
            log("ERROR race shadow counts are too large");
            return Shadows { table, ..Shadows::default() };
        }
        // X, Y and height (always the ground, not used) of the vertices, then the corners of the triangles.
        let mesh = numbers(&files.unpacked(&packed, 8, 4 * 3 * (vertices + triangles)));
        let (places, corners) = mesh.split_at(3 * vertices);
        Shadows {
            vertices: (0..vertices).map(|i| Corner { x: places[i], y: places[vertices + i] }).collect(),
            triangles: (0..triangles).map(|i| [corners[i], corners[triangles + i], corners[2 * triangles + i]]).collect(),
            table,
        }
    }

    /// For a track that is driven backwards.
    pub fn reverse(&mut self, track: &Track) {
        for vertex in &mut self.vertices {
            vertex.x = track.width - vertex.x - 1;
            vertex.y = track.height - vertex.y - 1;
        }
    }

    pub fn draw(&self, frame: &mut Frame, view: &View) {
        let table = table(&self.table);
        let corner = |number: i32| self.vertices.get(usize::try_from(number).ok()?).copied();
        for [a, b, c] in &self.triangles {
            let (Some(a), Some(b), Some(c)) = (corner(*a), corner(*b), corner(*c)) else { continue };
            let corners = [a, b, c].map(|corner| Corner { x: corner.x - view.x, y: corner.y - view.y });
            if view.shows(&corners) {
                frame.paint_triangle(view.left, &corners, &Paint::Table(&table));
            }
        }
    }
}
