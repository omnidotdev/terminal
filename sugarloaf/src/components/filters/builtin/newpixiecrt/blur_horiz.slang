#version 450

// CRT look for Omni Terminal
// Keeps the name of newpixie CRT by Mattias Gustavsson, the filter it replaced

// Horizontal half of the glow blur

#pragma format R16G16B16A16_SFLOAT

layout(push_constant) uniform Push
{
    vec4 SourceSize;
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

const int RADIUS = 14;
// Glow spread in quarter-size pixels at 100% display scale
const float SPREAD = 2.4;

void main()
{
    float sigma = clamp(SPREAD * params.omni_display_scale, 1.0, float(RADIUS) * 0.5);
    vec3 sum = vec3(0.0);
    float total = 0.0;
    for (int i = -RADIUS; i <= RADIUS; i++)
    {
        float weight = exp(-0.5 * float(i * i) / (sigma * sigma));
        vec2 offset = vec2(float(i), 0.0) * params.SourceSize.zw;
        sum += textureLod(Source, vTexCoord + offset, 0.0).rgb * weight;
        total += weight;
    }
    FragColor = vec4(sum / total, 1.0);
}
