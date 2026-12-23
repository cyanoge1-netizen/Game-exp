#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D u_src;
uniform vec2 u_dir;
out vec4 o;
void main() {
    vec3 c = texture(u_src, vUv).rgb * 0.2270270270;
    c += texture(u_src, vUv + u_dir * 1.3846153846).rgb * 0.3162162162;
    c += texture(u_src, vUv - u_dir * 1.3846153846).rgb * 0.3162162162;
    c += texture(u_src, vUv + u_dir * 3.2307692308).rgb * 0.0702702703;
    c += texture(u_src, vUv - u_dir * 3.2307692308).rgb * 0.0702702703;
    o = vec4(c, 1.0);
}
