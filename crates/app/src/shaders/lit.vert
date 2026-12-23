#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec3 a_col;
layout(location = 3) in float a_heat;
layout(location = 4) in float a_bid;
uniform mat4 u_model;
uniform mat4 u_vp;
uniform mat4 u_svp;
uniform sampler2D u_bstate;
out vec3 v_wp;
out vec3 v_n;
out vec3 v_col;
out float v_heat;
out vec4 v_sc;
out float v_bchar;
void main() {
    vec4 wp = u_model * vec4(a_pos, 1.0);
    v_bchar = 0.0;
    if (a_bid > 0.5) {
        int id = int(a_bid + 0.5);
        vec4 st = texelFetch(u_bstate, ivec2(id % 128, id / 128), 0);
        v_bchar = st.g;
        if (st.r < 0.999) {
            float cap = st.r * 255.0 * 0.25;
            if (cap < 0.05) {
                wp.y = min(wp.y, -0.2);
            } else if (wp.y > cap) {
                wp.y = cap;
            }
        }
    }
    v_wp = wp.xyz;
    v_n = mat3(u_model) * a_nrm;
    v_col = a_col;
    v_heat = a_heat;
    v_sc = u_svp * vec4(wp.xyz + v_n * 0.04, 1.0);
    gl_Position = u_vp * wp;
}
