#version 450

// Side by side views of the terminal on a gently curved screen, one per eye
// With lens at 0 each half holds the whole screen squeezed to fit, the layout
// headsets and 3D displays stretch back out themselves
// With lens at 1 it is also bent and colour shifted to cancel out the simple
// lenses of a viewer that holds a phone or display

layout(push_constant) uniform Push
{
    vec4 OutputSize;
    vec4 SourceSize;
    float lens;
} params;

#pragma parameter lens "Lens Correction" 0.0 0.0 1.0 1.0

layout(std140, set = 0, binding = 0) uniform UBO
{
    mat4 MVP;
} global;

#pragma stage vertex
layout(location = 0) in vec4 Position;
layout(location = 1) in vec2 TexCoord;
layout(location = 0) out vec2 vTexCoord;

void main()
{
    gl_Position = global.MVP * Position;
    vTexCoord = TexCoord;
}

#pragma stage fragment
layout(location = 0) in vec2 vTexCoord;
layout(location = 0) out vec4 FragColor;
layout(set = 0, binding = 2) uniform sampler2D Source;

// Clicks follow the same maths, see eye_scene_position in filters/mod.rs
const float MARGIN = 1.025;
const float DEPTH = 0.006;
const float BOW = 0.012;
const vec2 BEND = vec2(0.28, 0.10);
const float REACH = 1.22;

// How much further out red and blue are read than green
const float FRINGE = 0.008;

// Where on the terminal, from -1 to 1, this point of the output looks
vec2 look(vec2 uv, float fringe)
{
    float eye = uv.x < 0.5 ? 1.0 : -1.0;
    vec2 pos = vec2(fract(uv.x * 2.0), uv.y) * 2.0 - 1.0;
    if (params.lens > 0.5)
    {
        vec2 half_size = vec2(params.OutputSize.x * 0.5, params.OutputSize.y);
        vec2 round_pos = pos * half_size / min(half_size.x, half_size.y);
        float r2 = dot(round_pos, round_pos);
        round_pos *= (1.0 + BEND.x * r2 + BEND.y * r2 * r2) * (1.0 + fringe * r2);
        pos = round_pos / REACH;
        pos.y *= params.OutputSize.x / params.OutputSize.y;
    }

    // The sides come closer than the middle, like a curved monitor, and the
    // margin keeps both edges in view of both eyes
    pos.x = pos.x * MARGIN - eye * (DEPTH + BOW * pos.x * pos.x);
    return pos;
}

// Averages everything one output pixel covers, in linear light, so thin
// strokes survive being shrunk
vec3 screen(float fringe)
{
    // Stays inside one eye, so the two views never bleed into each other
    vec2 pixel = params.OutputSize.zw;
    vec3 sum = vec3(0.0);
    for (int y = 0; y < 3; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            vec2 offset = (vec2(x, y) + 0.5) / vec2(4.0, 3.0) - 0.5;
            vec2 pos = look(vTexCoord + offset * pixel * 0.98, fringe);
            vec2 inside = step(abs(pos), vec2(1.0));
            vec3 color = textureLod(Source, pos * 0.5 + 0.5, 0.0).rgb;
            sum += pow(color, vec3(2.2)) * inside.x * inside.y;
        }
    }
    return sum / 12.0;
}

void main()
{
    vec3 color = screen(0.0);
    if (params.lens > 0.5)
    {
        color.r = screen(-FRINGE).r;
        color.b = screen(FRINGE).b;
    }
    FragColor = vec4(pow(color, vec3(1.0 / 2.2)), 1.0);
}
