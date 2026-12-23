#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D u_scene;
uniform sampler2D u_blurA;
uniform sampler2D u_blurB;
uniform sampler2D u_grain;
uniform float u_mode;
uniform float u_time;
uniform float u_flash;
uniform float u_hit;
uniform float u_static;
uniform float u_grainAmt;
uniform float u_pal;
uniform float u_bloomMode;
uniform vec4 u_foe;
uniform vec2 u_res;
uniform vec4 u_shock[3];
out vec4 o;

vec3 aces(vec3 x) {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}

vec3 thermPal(float v, float p) {
    v = clamp(v, 0.0, 1.0);
    if (p < 0.5) return vec3(v) * vec3(0.965, 1.0, 0.975);
    if (p < 1.5) return vec3(0.16, 1.0, 0.32) * v + vec3(0.0, 0.025, 0.0);
    if (p < 2.5) return vec3(1.0, 0.72, 0.3) * v + vec3(0.02, 0.012, 0.0);
    if (p < 3.5) return mix(vec3(0.02, 0.06, 0.17), vec3(0.88, 0.97, 1.0), v);
    if (p < 4.5) return vec3(1.0, 0.86, 0.66) * v + vec3(0.03, 0.02, 0.0);
    if (p < 5.5) {
        vec3 a = vec3(0.0, 0.0, 0.06);
        vec3 b = vec3(0.38, 0.0, 0.56);
        vec3 c = vec3(0.86, 0.13, 0.3);
        vec3 d = vec3(1.0, 0.56, 0.02);
        vec3 e = vec3(1.0, 0.96, 0.66);
        float t = v * 4.0;
        return t < 1.0 ? mix(a, b, t)
             : t < 2.0 ? mix(b, c, t - 1.0)
             : t < 3.0 ? mix(c, d, t - 2.0)
             : mix(d, e, t - 3.0);
    }
    float h = (1.0 - v) * 0.74;
    vec3 k = clamp(abs(fract(h + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
    return k * (0.22 + 0.78 * v);
}

void main() {
    vec2 c = vUv - 0.5;
    vec2 uv = 0.5 + c * (1.0 - 0.018 * dot(c, c));
    float jl = step(0.995, fract(sin(floor(u_time * 24.0) * 91.7) * 431.3));
    uv.x += jl * 0.0015 * sin(uv.y * 40.0 + u_time * 30.0);

    float shockGlow = 0.0;
    for (int i = 0; i < 3; i++) {
        if (u_shock[i].w <= 0.0) continue;
        vec2 p = (uv - u_shock[i].xy) * vec2(u_res.x / u_res.y, 1.0);
        float d = length(p) + 1e-5;
        float w = 0.02 + u_shock[i].z * 0.16;
        float ring = exp(-pow((d - u_shock[i].z) / w, 2.0));
        uv += (p / d) * ring * u_shock[i].w;
        shockGlow += ring * u_shock[i].w * 6.0;
    }

    vec3 sceneRgb = texture(u_scene, uv).rgb;
    vec3 A = u_bloomMode > 0.5 ? texture(u_blurA, uv).rgb : sceneRgb;
    vec3 B = u_bloomMode > 1.5 ? texture(u_blurB, uv).rgb : A;

    vec2 gUv = gl_FragCoord.xy / 256.0 + vec2(fract(u_time * 17.13), fract(u_time * 9.71));
    float g1 = texture(u_grain, gUv).r - 0.5;
    float g2 = texture(u_grain, gUv * 0.5 + 0.37).g - 0.5;

    vec3 col;
    if (u_mode < 1.5) {
        float v = sceneRgb.r;
        if (u_bloomMode > 0.5) {
            v = v + (v - A.r) * 0.55;
            v += max(B.r - 0.62, 0.0) * 1.1 + max(A.r - 0.75, 0.0) * 0.6;
        }
        v = clamp((v - 0.1) * 1.28, 0.0, 1.0);
        v = pow(v, 1.12);
        float row = texture(u_grain, vec2(0.5, gl_FragCoord.y / 256.0 + floor(u_time * 3.0) * 0.13)).b - 0.5;
        v += g1 * 0.075 * u_grainAmt + row * 0.012;
        if (u_mode > 0.5) v = 1.0 - v;
        col = thermPal(v, u_pal);
        if (u_foe.a > 0.5) {
            float m = smoothstep(0.18, 0.42, sceneRgb.r - sceneRgb.b) * 0.38;
            float hv = clamp(sceneRgb.r, 0.0, 1.0);
            vec3 tc = u_foe.rgb;
            if (u_foe.a > 1.5 && u_foe.a < 2.5) m *= 0.75 + 0.25 * sin(u_time * 7.0);
            else if (u_foe.a > 2.5 && u_foe.a < 3.5) {
                tc = clamp(abs(fract(u_time * 0.22 + uv.x * 0.8 + uv.y * 0.4 + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
            } else if (u_foe.a > 3.5) {
                tc = mix(vec3(0.85, 0.07, 0.02), vec3(1.0, 0.93, 0.45), smoothstep(0.55, 1.0, hv));
            }
            float lum = dot(col, vec3(0.299, 0.587, 0.114));
            vec3 tinted = tc * lum / max(dot(tc, vec3(0.299, 0.587, 0.114)), 0.2);
            col = mix(col, clamp(tinted, 0.0, 1.0), m);
        }
    } else {
        float ca = 0.0022;
        col.r = texture(u_scene, uv + c * ca).r;
        col.g = sceneRgb.g;
        col.b = texture(u_scene, uv - c * ca).b;
        if (u_bloomMode > 0.5) {
            float lb = dot(B, vec3(0.3, 0.5, 0.2));
            float la = dot(A, vec3(0.3, 0.5, 0.2));
            col += B * max(lb - 0.62, 0.0) / max(lb, 0.01) * 1.2
                 + A * max(la - 0.8, 0.0) / max(la, 0.01) * 0.8;
        }
        col = aces(col * 0.92);
        col = pow(col, vec3(1.0 / 2.2));
        col = mix(col, col * col * (3.0 - 2.0 * col), 0.45);
        float l = dot(col, vec3(0.299, 0.587, 0.114));
        col = mix(vec3(l), col, 0.8);
        col += (g1 * 0.05 + g2 * 0.03) * u_grainAmt;
    }

    col += shockGlow * (u_mode < 1.5 ? vec3(0.9) : vec3(0.55, 0.5, 0.42));
    col *= 1.0 - dot(c, c) * 0.55;
    col *= 0.985 + 0.015 * sin(gl_FragCoord.y * 1.5708);
    col = mix(col, vec3(1.0), clamp(u_flash, 0.0, 1.0));
    col += vec3(g1 + 0.2) * u_static;
    col = mix(col, col * vec3(1.0, 0.35, 0.3), u_hit * smoothstep(0.1, 0.7, length(c)));
    o = vec4(col, 1.0);
}
