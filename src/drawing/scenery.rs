//! The buildings, trees etc. along the track: bodies of coloured triangles and flat pictures on some
//! of them, of the file TRx-SCE.BPK.

use super::View;
use super::frame::Frame;
use super::triangles::{Corner, Paint};
use crate::files::{Files, numbers};
use crate::numbers::to_int;
use crate::race::track::{Track, track_file};

const UNIT: i32 = 256; // lengths with 8 bits of fraction

// Instead of a colour.
const SHADED_BY_POSITION: u8 = 0x80;
const SHADED_BY_LIGHT: u8 = 0x8A;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub x: i32, // from the centre of the object, in units
    pub y: i32,
    pub depth: i32, // distance to the eye in units; the ground is at 256
    pub light: i32, // from 0 to 8
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Triangle {
    pub corners: [usize; 3],
    pub colour: u8,
    pub picture: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Object {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<Triangle>,
    pub left: i32, // the space it takes, in units
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
    pub x: i32, // on the track
    pub y: i32,
    pub view_x: i32, // from the middle of the view
    pub view_y: i32,
    pub is_out_of_view: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub offset: i32, // of its points
    pub x: i32,      // these in units
    pub y: i32,
    pub depth: i32,
    pub object: i32, // what it is painted on
    pub triangle: i32,
}

#[derive(Default)]
pub struct Scenery {
    pub objects: Vec<Object>,
    pub pictures: Vec<Picture>,
    pub points: Vec<u8>, // of the pictures
}

//--- Loading ----------------------------------------------------------------

/// How the file stores an object: always with room for the most vertices and triangles.
mod stored {
    pub const VERTICES: usize = 75;
    pub const TRIANGLES: usize = 100;
    pub const X: usize = 2;
    pub const Y: usize = X + VERTICES;
    pub const DEPTH: usize = Y + VERTICES;
    pub const SPACE: usize = DEPTH + VERTICES;
    pub const CORNERS: usize = SPACE + 4;
    pub const COLOURS: usize = CORNERS + 3 * TRIANGLES;
    pub const PLACE: usize = COLOURS + TRIANGLES;
    pub const OBJECT: usize = PLACE + 2 + 2 + 2 * VERTICES + 1 + 2; // what else there is has no use
    pub const PICTURE: usize = 11;
}

impl Object {
    fn from_file(values: &[i32]) -> Object {
        use stored::*;
        let vertices = (0..(values[0] as usize).min(VERTICES))
            .map(|i| Vertex { x: values[X + i], y: values[Y + i], depth: values[DEPTH + i], light: 0 })
            .collect::<Vec<_>>();
        let triangles = (0..(values[1] as usize).min(TRIANGLES)).map(|i| Triangle {
            corners: std::array::from_fn(|corner| (values[CORNERS + TRIANGLES * corner + i] as usize).min(VERTICES)),
            colour: values[COLOURS + i] as u8,
            picture: None,
        });
        Object {
            triangles: triangles.filter(|triangle| triangle.corners.iter().all(|corner| *corner < vertices.len())).collect(),
            vertices,
            left: values[SPACE],
            right: values[SPACE + 1],
            top: values[SPACE + 2],
            bottom: values[SPACE + 3],
            x: values[PLACE],
            y: values[PLACE + 1],
            ..Object::default()
        }
    }
}

impl Picture {
    fn from_file(values: &[i32]) -> Picture {
        Picture {
            width: values[0],
            height: values[1],
            offset: values[2],
            x: values[3],
            y: values[4],
            depth: values[5],
            object: values[9],
            triangle: values[10],
        }
    }

    fn size(&self) -> usize {
        (self.width * self.height) as usize
    }
}

impl Scenery {
    pub fn load(files: &mut dyn Files, track_name: &str) -> Scenery {
        let packed = track_file(files, track_name, "SCE.BPK");
        // How many objects and pictures there are takes one byte each.
        let objects = files.unpacked(&packed, 0, 1)[0] as usize;
        let size = 4 * stored::OBJECT * objects;
        let stored_objects = numbers(&files.unpacked(&packed, 1, size));
        let pictures = files.unpacked(&packed, 1 + size, 1)[0] as usize;
        let picture_size = 4 * stored::PICTURE * pictures;
        let stored_pictures = numbers(&files.unpacked(&packed, 2 + size, picture_size));
        let points = if matches!(track_name, "TR1" | "TR2") { 390000 } else { 300000 };
        Scenery {
            objects: stored_objects.chunks_exact(stored::OBJECT).map(Object::from_file).collect(),
            pictures: stored_pictures.chunks_exact(stored::PICTURE).map(Picture::from_file).collect(),
            points: files.unpacked(&packed, 2 + size + picture_size, points),
        }
    }

    /// For a track that is driven backwards.
    pub fn reverse(&mut self, track: &Track) {
        for object in &mut self.objects {
            for vertex in &mut object.vertices {
                (vertex.x, vertex.y) = (-vertex.x, -vertex.y);
            }
            (object.left, object.right) = (-object.right, -object.left);
            (object.top, object.bottom) = (-object.bottom, -object.top);
            object.x = track.width - object.x - 1;
            object.y = track.height - object.y - 1;
        }
        for picture in &mut self.pictures {
            picture.x = UNIT * (track.width - 1) - picture.x - picture.depth * picture.width;
            picture.y = UNIT * (track.height - 1) - picture.y - picture.depth * picture.height;
            let start = picture.offset as usize;
            self.points[start..start + picture.size()].reverse();
        }
    }
}

//--- Light ------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct Vector {
    x: f32,
    y: f32,
    z: f32,
}

impl Vector {
    fn add(&mut self, other: Vector) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }

    fn squared_length(self) -> f64 {
        let (x, y, z) = (self.x as f64, self.y as f64, self.z as f64);
        x * x + y * y + z * z
    }

    fn times(self, factor: f64) -> Vector {
        let times = |value: f32| (value as f64 * factor) as f32;
        Vector { x: times(self.x), y: times(self.y), z: times(self.z) }
    }
}

impl Object {
    /// A vector of length 100 that stands on the triangle.
    fn normal(&self, triangle: &Triangle) -> Vector {
        let [a, b, c] = triangle.corners.map(|corner| self.vertices[corner]);
        let from_a = |to: Vertex| ((to.x - a.x) as f64 / 256.0, (to.y - a.y) as f64 / 256.0, (to.depth - a.depth) as f64);
        let ((ab_x, ab_y, ab_z), (ac_x, ac_y, ac_z)) = (from_a(b), from_a(c));
        let (x, y, z) = (ab_y * ac_z - ac_y * ab_z, ac_x * ab_z - ab_x * ac_z, ab_x * ac_y - ac_x * ab_y);
        let squared = x * x + y * y + z * z;
        if squared <= 1.0 {
            return Vector { x: 100.0, y: 100.0, z: 100.0 };
        }
        let factor = (10000.0 / squared).sqrt();
        Vector { x: (x * factor) as f32, y: (y * factor) as f32, z: (z * factor) as f32 }
    }

    /// How much light each corner gets: the average of the triangles around it.
    fn light(&mut self) {
        let mut normals = vec![(Vector::default(), 0); self.vertices.len()];
        for triangle in &self.triangles {
            for corner in triangle.corners {
                normals[corner].0.add(self.normal(triangle));
                normals[corner].1 += 1;
            }
        }
        for (vertex, (sum, triangles)) in self.vertices.iter_mut().zip(normals) {
            let mut normal = if triangles > 0 { sum.times(1.0 / triangles as f64) } else { sum };
            normal = normal.times((10000.0 / normal.squared_length().max(1.0)).sqrt());
            if normal.squared_length() < 1.0 {
                normal.x += 1.0;
            }
            let towards = normal.x as f64 * -10.0 + normal.y as f64 * -10.0 + normal.z as f64 * -15.0;
            let light = towards / normal.squared_length().sqrt();
            vertex.light =
                to_int(if light > 0.0 { light / 350.0_f64.sqrt() * 5.0 + 3.0 } else { (light / 425.0_f64.sqrt() + 1.0) * 3.0 });
        }
    }
}

impl Scenery {
    /// Once per race, before it is reversed: the light turns with it.
    pub fn prepare(&mut self) {
        for object in &mut self.objects {
            object.light();
        }
        for (i, picture) in self.pictures.iter().enumerate() {
            let object = usize::try_from(picture.object).ok().and_then(|object| self.objects.get_mut(object));
            let triangles = object.map(|object| &mut object.triangles);
            let triangle = triangles.and_then(|triangles| triangles.get_mut(usize::try_from(picture.triangle).ok()?));
            if let Some(triangle) = triangle {
                triangle.picture = Some(i);
            }
        }
    }
}

//--- Drawing ----------------------------------------------------------------

/// The middle of the view is right below the eye.
fn project(position: i32, depth: i32, middle: i32) -> i32 {
    middle + ((position * UNIT / depth + UNIT / 2) >> 8)
}

/// Those that look away from the eye are not painted.
fn is_front(corners: &[Corner; 3]) -> bool {
    let [a, b, c] = corners;
    (b.x - a.x) * (c.y - a.y) <= (c.x - a.x) * (b.y - a.y)
}

/// As in the original. It probably meant 75 * y / 256 + 54 * (100 - x) / 256 and forgot that + goes
/// before >>.
fn shade_of_position(x: i32, y: i32) -> i32 {
    ((75 * y) >> ((8 + 54 * ((100 - x) >> 8)) & 31)).abs() & 7
}

/// Quicksort. Which one comes first of two at the same distance depends on it.
fn sort_by_distance(nearest: &mut [(i32, usize)], mut first: isize, last: isize) {
    while first < last {
        let distance = nearest[((first + last) / 2) as usize].0;
        let (mut i, mut j) = (first, last);
        loop {
            while nearest[i as usize].0 < distance {
                i += 1;
            }
            while nearest[j as usize].0 > distance {
                j -= 1;
            }
            if i > j {
                break;
            }
            nearest.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
            if i >= j {
                break;
            }
        }
        sort_by_distance(nearest, first, j);
        first = i;
    }
}

impl Scenery {
    /// The arena shows them all.
    pub fn update_positions(&mut self, view: &View, is_arena: bool) {
        for object in &mut self.objects {
            object.view_x = object.x - view.half_width - view.x;
            object.view_y = object.y - view.half_height - view.y;
            object.is_out_of_view = !is_arena
                && (UNIT * (object.view_x - view.half_width) > object.right
                    || UNIT * (object.view_x + view.half_width) < object.left
                    || UNIT * (object.view_y - view.half_height) > object.bottom
                    || UNIT * (object.view_y + view.half_height) < object.top);
        }
    }

    /// The furthest from the middle of the view come first.
    pub fn draw(&self, frame: &mut Frame, view: &View, shows_pictures: bool) {
        let distance = |object: &Object| object.view_x * object.view_x + object.view_y * object.view_y;
        let mut nearest: Vec<_> = self.objects.iter().map(distance).zip(0..).collect();
        let last = nearest.len() as isize - 1;
        sort_by_distance(&mut nearest, 0, last);
        for (_, number) in nearest.iter().rev() {
            if !self.objects[*number].is_out_of_view {
                self.draw_object(&self.objects[*number], frame, view, shows_pictures);
            }
        }
    }

    /// The colour of each corner, if they are not the same.
    fn shades(&self, object: &Object, triangle: &Triangle) -> Option<[i32; 3]> {
        let vertices = triangle.corners.map(|corner| object.vertices[corner]);
        match triangle.colour {
            SHADED_BY_LIGHT => Some(vertices.map(|vertex| 108 + vertex.light)),
            SHADED_BY_POSITION => Some(vertices.map(|vertex| 109 + shade_of_position(vertex.x, vertex.y))),
            _ => None,
        }
    }

    fn draw_object(&self, object: &Object, frame: &mut Frame, view: &View, shows_pictures: bool) {
        let place = |vertex: &Vertex| Corner {
            x: project(vertex.x + UNIT * object.view_x, vertex.depth, view.half_width),
            y: project(vertex.y + UNIT * object.view_y, vertex.depth, view.half_height),
        };
        let places: Vec<_> = object.vertices.iter().map(place).collect();
        for triangle in &object.triangles {
            let corners = triangle.corners.map(|corner| places[corner]);
            if is_front(&corners) && view.shows(&corners) {
                let paint = self.shades(object, triangle).map_or(Paint::Plain(triangle.colour), Paint::Shaded);
                frame.paint_triangle(view.left, &corners, &paint);
            }
            if let (true, Some(picture)) = (shows_pictures, triangle.picture) {
                self.draw_picture(&self.pictures[picture], frame, view);
            }
        }
    }

    fn draw_picture(&self, picture: &Picture, frame: &mut Frame, view: &View) {
        let x = project(picture.x - UNIT * (view.x + view.half_width), picture.depth, view.half_width);
        let y = project(picture.y - UNIT * (view.y + view.half_height), picture.depth, view.half_height);
        if x > -picture.width && x < view.width && y > -picture.height && y < view.height {
            let points = &self.points[picture.offset as usize..][..picture.size()];
            frame.draw(points, picture.width, picture.height, view.left + x, y);
        }
    }
}
