#version 450

// CRT look for Omni Terminal
// Keeps the name of newpixie CRT by Mattias Gustavsson, the filter it replaced

// Bends the picture, then adds colour fringing, glow, scanlines, phosphor
// stripes, and the faint grey of lit glass
// Nothing here depends on time: the terminal only redraws when something
// changes, so animated effects would jump and faded trails would stick

layout(push_constant) uniform Push
{
    vec4 OutputSize;
    float omni_display_scale;
} params;

#pragma parameter omni_display_scale "Display Scale" 1.0 0.5 8.0 0.25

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
layout(set = 0, binding = 3) uniform sampler2D Original;
layout(set = 0, binding = 4) uniform sampler2D GlowSmall;

const float TAU = 6.2831853;
const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);
// Clicks follow the same bend, see crt_scene_position in filters/mod.rs
const vec2 CURVE = vec2(0.030, 0.050);
const float OVERSCAN = 1.008;
const vec3 GLASS = vec3(0.0055, 0.0085, 0.0105);

vec3 screen(vec2 uv, float fringe)
{
    vec2 shift = vec2(fringe * params.OutputSize.z, 0.0);
    vec3 color = vec3(
        textureLod(Original, uv - shift, 0.0).r,
        textureLod(Original, uv, 0.0).g,
        textureLod(Original, uv + shift, 0.0).b
    );
    return pow(color, vec3(2.2));
}

void main()
{
    vec2 size = params.OutputSize.xy;
    float scale = max(params.omni_display_scale, 0.5);

    // The corners pull in and the edges keep a sliver of margin, so the bend
    // never pushes text off the screen
    vec2 flat_pos = vTexCoord * 2.0 - 1.0;
    vec2 pos = flat_pos * (OVERSCAN + CURVE * flat_pos.yx * flat_pos.yx);
    vec2 uv = pos * 0.5 + 0.5;
    float edge = dot(flat_pos, flat_pos) * 0.5;

    vec3 color = screen(uv, scale * (0.55 + 0.9 * edge));
    color = max(mix(vec3(dot(color, LUMA)), color, 1.2), 0.0);

    // Wide halo plus a tight one hugging each stroke
    // Fades as its surroundings get brighter, so dark text on a light
    // background keeps its contrast
    vec3 glow = textureLod(Source, uv, 0.0).rgb * 0.95
        + textureLod(GlowSmall, uv, 0.0).rgb * 0.45;
    glow *= 1.0 / (1.0 + 11.0 * dot(glow, LUMA));
    color = color * 1.12 + glow;

    // Glass, brighter toward the middle
    color += GLASS * (1.25 - 0.75 * edge);

    // Scanlines, thinner on bright pixels like a real beam, with the average
    // brightness kept the same
    float pitch = max(3.0, floor(4.0 * scale + 0.5));
    float beam = 0.5 + 0.5 * cos(TAU * uv.y * size.y / pitch);
    float peak = clamp(max(color.r, max(color.g, color.b)), 0.0, 1.0);
    float depth = mix(0.80, 0.50, sqrt(peak));
    color *= (1.0 - depth * (1.0 - beam)) / (1.0 - 0.5 * depth);

    // Red, green, and blue phosphor stripes
    float stripe = floor(vTexCoord.x * size.x / max(1.0, floor(scale + 0.5)));
    vec3 mask = vec3(equal(ivec3(int(stripe) % 3), ivec3(0, 1, 2)));
    color *= 1.0 + 0.16 * (3.0 * mask - 1.0) * 0.5;

    // Darken toward the corners, then cut to the rounded edge of the tube
    color *= 1.0 - 0.38 * edge * edge;
    float radius = 16.0 * scale;
    vec2 corner = abs(pos) * size * 0.5 - (size * 0.5 - radius);
    float outside = length(max(corner, 0.0)) + min(max(corner.x, corner.y), 0.0) - radius;
    color *= 1.0 - smoothstep(-1.0, 1.0, outside);

    FragColor = vec4(pow(clamp(color, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
}
