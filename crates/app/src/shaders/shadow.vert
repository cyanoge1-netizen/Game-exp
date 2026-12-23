#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 4) in float a_bid;
uniform mat4 u_model;
uniform mat4 u_vp;
uniform sampler2D u_bstate;
void main() {
    vec4 wp = u_model * vec4(a_pos, 1.0);
    if (a_bid > 0.5) {
        int id = int(a_bid + 0.5);
        vec4 st = texelFetch(u_bstate, ivec2(id % 128, id / 128), 0);
        if (st.r < 0.999) {
            float cap = st.r * 255.0 * 0.25;
            if (cap < 0.05) {
                wp.y = min(wp.y, -0.2);
            } else if (wp.y > cap) {
                wp.y = cap;
            }
        }
    }
    gl_Position = u_vp * wp;
}
