// The picture of the game on the whole viewport. Its points are numbers of colours, as in the original,
// and the colours are found here. Beside the menus in a wide window, the background goes on: see
// menus/wide.rs. In the wide picture of a race, the scenery above the car of the player is partly seen
// through: see `look_under` in drawing/modern.rs.

struct Shown {
    size: vec2f,   // of the part that is shown, in points of the picture
    factor: vec2f, // how many points of the window one of them covers. 0: smooth
    start: vec2f,  // where that part begins in the picture: left of it, with sides
    width: f32,    // of the picture
    seen: f32,     // how bright the sides are, from 0 to 1
}

@group(0) @binding(0) var picture: texture_2d<u32>;
@group(0) @binding(1) var<uniform> shown: Shown;
@group(0) @binding(2) var<uniform> palette: array<vec4f, 256>;
@group(0) @binding(3) var edges: texture_2d<u32>; // of the background of the menus, see `edges` in menus/wide.rs
// For each point the colour below the scenery and how much of it is seen, from 0 to 255. One point that shows none
// of it for the other pictures.
@group(0) @binding(4) var layer: texture_2d<u32>;

const TITLE_LINES: i32 = 69; // the band at the top of the background
const RAYS_MEET = vec2f(534, 356); // where the rays of the background come from
const SHADES: u32 = 192; // 32 colours from black to that of the background, which changes
const FIRE: u32 = 96; // 32 colours of the title, from dark red to white
const STREAK_LENGTH: f32 = 90; // how far the streaks of the title go on
const FADING_LENGTH: f32 = 240; // how far the rays get darker, to
const DARKEST: f32 = 0.55; // this share of their brightness

struct Corner {
    @builtin(position) place: vec4f,
    @location(0) point: vec2f, // from 0 to 1
}

// A triangle around all of it.
@vertex
fn corner(@builtin(vertex_index) number: u32) -> Corner {
    let point = vec2f(f32(number << 1 & 2), f32(number & 2));
    return Corner(vec4f(point.x * 2 - 1, 1 - point.y * 2, 0, 1), point);
}

fn rounded(value: f32) -> u32 {
    return u32(floor(value + 0.5));
}

// The same colour of the background or the title, as bright as `factor` says.
fn darker(colour: u32, factor: f32) -> u32 {
    var start = SHADES;
    if colour >= FIRE && colour < FIRE + 32 {
        start = FIRE;
    } else if colour < SHADES || colour >= SHADES + 32 {
        return colour;
    }
    let level = rounded(f32(colour - start) * factor);
    return select(start + level, SHADES, level == 0);
}

// How bright a colour of the background is, from 0 to 31. Others count as black.
fn brightness(colour: u32) -> f32 {
    return f32(min(max(colour, SHADES) - SHADES, 31u));
}

fn edge(line: i32, column: i32) -> u32 {
    return textureLoad(edges, vec2i(column, line), 0).r;
}

// The colour of a point beside the background, left of its first column or right of its last one.
fn beside(x: i32, y: i32) -> u32 {
    let is_left = x < 0;
    let last = i32(shown.width) - 1;
    let edge_x = select(last, 0, is_left);
    let column = select(1, 0, is_left);
    let distance = f32(abs(x - edge_x));
    if y < TITLE_LINES {
        let colour = edge(y, column);
        let is_across = edge(y, 2) != 0;
        return select(darker(colour, max(1 - distance / STREAK_LENGTH, 0)), colour, is_across);
    }
    // The colour where the line from the point to the middle of the rays leaves the picture.
    let last_line = i32(textureDimensions(edges).y) - 1;
    let crossing = RAYS_MEET.y + (f32(y) - RAYS_MEET.y) * (f32(edge_x) - RAYS_MEET.x) / (f32(x) - RAYS_MEET.x);
    let between = clamp(crossing, f32(TITLE_LINES), f32(last_line));
    let above = i32(between);
    let below = min(above + 1, last_line);
    let level = mix(brightness(edge(above, column)), brightness(edge(below, column)), between - f32(above));
    let fading = 1 - (1 - DARKEST) * pow(min(distance / FADING_LENGTH, 1), 1.5);
    return SHADES + rounded(level * fading);
}

// The colour of a point of the shown part. Beyond its borders the nearest point counts.
fn colour_of(point: vec2i) -> vec4f {
    let inside = clamp(point, vec2i(0), vec2i(shown.size) - 1) + vec2i(shown.start);
    if inside.x < 0 || inside.x >= i32(shown.width) {
        let colour = palette[beside(inside.x, inside.y)];
        return vec4f(colour.rgb * shown.seen, colour.a);
    }
    let below = textureLoad(layer, min(inside, vec2i(textureDimensions(layer)) - 1), 0);
    return mix(palette[textureLoad(picture, inside, 0).r], palette[below.r], f32(below.g) / 255);
}

// Where a point of the window lies on the border between two points of the picture it gets a mixture of
// both, so that all of them look equally large. All others have exactly the colour of the picture.
@fragment
fn colour(corner: Corner) -> @location(0) vec4f {
    let place = corner.point * shown.size;
    let border = floor(place + 0.5);
    let sharp = border + clamp((place - border) * shown.factor, vec2f(-0.5), vec2f(0.5));
    let mixed = select(sharp, place, shown.factor == vec2f(0)) - 0.5; // from the middles of the points
    let first = vec2i(floor(mixed));
    let part = mixed - floor(mixed);
    let top = mix(colour_of(first), colour_of(first + vec2i(1, 0)), part.x);
    let bottom = mix(colour_of(first + vec2i(0, 1)), colour_of(first + vec2i(1, 1)), part.x);
    return mix(top, bottom, part.y);
}
