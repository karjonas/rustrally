// The picture of the game on the whole viewport.

struct Scale {
    size: vec2f, // of the picture, in its points
    factor: vec2f, // how many points of the window one of them covers. 0: smooth
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var between: sampler; // mixes neighbours
@group(0) @binding(2) var<uniform> scale: Scale;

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

// Where a point of the window lies on the border between two points of the picture it gets a mixture of
// both, so that all of them look equally large. All others have exactly the colour of the picture.
@fragment
fn colour(corner: Corner) -> @location(0) vec4f {
    let place = corner.point * scale.size;
    let border = floor(place + 0.5);
    let sharp = border + clamp((place - border) * scale.factor, vec2f(-0.5), vec2f(0.5));
    let is_smooth = scale.factor == vec2f(0);
    return textureSample(picture, between, select(sharp, place, is_smooth) / scale.size);
}
