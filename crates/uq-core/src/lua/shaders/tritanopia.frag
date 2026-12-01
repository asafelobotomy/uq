#version 300 es
// uQ colour filter (Settings › Accessibility). Hyprland runs this over the whole screen.
precision highp float;
in vec2 v_texcoord;
uniform sampler2D tex;
out vec4 fragColor;

// Daltonisation: work out what a person with tritanopia cannot tell apart, and move that
// difference into the colours they see well.
const mat3 RGB_TO_LMS = mat3(
    17.8824, 3.45565, 0.0299566,
    43.5161, 27.1554, 0.184309,
    4.11935, 3.86714, 1.46709);
const mat3 LMS_TO_RGB = mat3(
    0.0809444479, -0.0102485335, -0.000365296938,
    -0.130504409, 0.0540193266, -0.00412161469,
    0.116721066, -0.113614708, 0.693511405);

void main() {
    vec4 c = texture(tex, v_texcoord);
    vec3 lms = RGB_TO_LMS * c.rgb;
    lms.z = -0.395913 * lms.x + 0.801109 * lms.y;
    vec3 e = c.rgb - LMS_TO_RGB * lms;
    vec3 shift = vec3(e.r + 0.7 * e.b, e.g + 0.7 * e.b, 0.0);
    fragColor = vec4(clamp(c.rgb + shift, 0.0, 1.0), c.a);
}
