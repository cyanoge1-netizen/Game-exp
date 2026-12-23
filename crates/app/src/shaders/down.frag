#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D u_src;
uniform vec2 u_px;
out vec4 o;
void main() {
    vec3 c = texture(u_src, vUv + vec2(-u_px.x, -u_px.y)).rgb
           + texture(u_src, vUv + vec2( u_px.x, -u_px.y)).rgb
           + texture(u_src, vUv + vec2(-u_px.x,  u_px.y)).rgb
           + texture(u_src, vUv + vec2( u_px.x,  u_px.y)).rgb;
    o = vec4(c * 0.25, 1.0);
}
