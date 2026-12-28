#version 450

// CRT look for Omni Terminal
// Keeps the name of newpixie CRT by Mattias Gustavsson, the filter it replaced

// Shrinks the screen to a quarter of its size and converts it to linear light,
// so the glow adds up the way light does and stays cheap to blur

#pragma format R16G16B16A16_SFLOAT

layout(push_constant) uniform Push
{
    vec4 SourceSize;
} params;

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

vec3 light(vec2 offset)
{
    vec3 color = texture(Source, vTexCoord + offset * params.SourceSize.zw).rgb;
    return pow(color, vec3(2.2));
}

void main()
{
    // Four bilinear taps cover all sixteen pixels, so thin strokes never drop out
    vec3 sum = light(vec2(-1.0, -1.0)) + light(vec2(1.0, -1.0))
        + light(vec2(-1.0, 1.0)) + light(vec2(1.0, 1.0));
    FragColor = vec4(sum * 0.25, 1.0);
}
