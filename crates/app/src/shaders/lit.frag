#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 v_wp;
in vec3 v_n;
in vec3 v_col;
in float v_heat;
in vec4 v_sc;
in float v_bchar;
uniform vec3 u_cam;
uniform vec3 u_sunDir;
uniform vec3 u_sunCol;
uniform vec3 u_skyCol;
uniform vec3 u_gndCol;
uniform vec3 u_fogCol;
uniform float u_fogD;
uniform float u_thermal;
uniform float u_heatAdd;
uniform float u_heatMul;
uniform float u_char;
uniform float u_detailAmt;
uniform float u_texel;
uniform float u_wet;
uniform float u_tag;
uniform float u_shadowOn;
uniform sampler2D u_detail;
uniform sampler2DShadow u_shadow;
uniform vec4 u_lp[6];
uniform vec3 u_lc[6];
uniform int u_nl;
out vec4 o;

float shadowAt() {
    if (u_shadowOn < 0.5) return 1.0;
    vec3 sc = v_sc.xyz / v_sc.w * 0.5 + 0.5;
    if (sc.x < 0.001 || sc.x > 0.999 || sc.y < 0.001 || sc.y > 0.999 || sc.z > 1.0) return 1.0;
    float s = 0.0;
    float t = u_texel;
    s += texture(u_shadow, vec3(sc.xy + vec2(-t, -t) * 0.7, sc.z - 0.0004));
    s += texture(u_shadow, vec3(sc.xy + vec2( t, -t) * 0.7, sc.z - 0.0004));
    s += texture(u_shadow, vec3(sc.xy + vec2(-t,  t) * 0.7, sc.z - 0.0004));
    s += texture(u_shadow, vec3(sc.xy + vec2( t,  t) * 0.7, sc.z - 0.0004));
    return s * 0.25;
}

void main() {
    vec3 n = normalize(v_n);
    if (!gl_FrontFacing) n = -n;
    vec3 an = abs(n);
    vec3 w = an / (an.x + an.y + an.z + 1e-4);
    vec4 d = texture(u_detail, v_wp.zy * 0.42) * w.x
           + texture(u_detail, v_wp.xz * 0.42) * w.y
           + texture(u_detail, v_wp.xy * 0.42) * w.z;
    vec4 dm = texture(u_detail, v_wp.zy * 0.07) * w.x
            + texture(u_detail, v_wp.xz * 0.05) * w.y
            + texture(u_detail, v_wp.xy * 0.07) * w.z;
    float dl = texture(u_detail, v_wp.xz * 0.0061).g;
    float streak = texture(u_detail, vec2((v_wp.x + v_wp.z) * 0.35, v_wp.y * 0.02)).b;
    float detail = (d.r - 0.5) * 0.5 + (dm.g - 0.5) * 0.55
                 + (dl - 0.5) * 0.35 * w.y - (streak - 0.5) * 0.35 * (1.0 - w.y);
    float dist = length(v_wp - u_cam);
    float fog = 1.0 - exp(-pow(dist * u_fogD, 2.0));
    float sh = shadowAt();
    float ndl = max(dot(n, u_sunDir), 0.0);
    vec3 pl = vec3(0.0);
    float ph = 0.0;
    for (int i = 0; i < 6; i++) {
        if (i >= u_nl) break;
        vec3 L = u_lp[i].xyz - v_wp;
        float dd = length(L);
        float att = max(0.0, 1.0 - dd / u_lp[i].w);
        att *= att;
        float nd = max(dot(n, L / max(dd, 0.01)), 0.0) * 0.75 + 0.25;
        pl += u_lc[i] * att * nd;
        ph += att * dot(u_lc[i], vec3(0.33)) * 0.1;
    }
    vec3 c;
    if (u_thermal > 0.5) {
        float h = v_heat * u_heatMul + u_heatAdd;
        h += detail * 0.07 * u_detailAmt;
        h += ndl * sh * 0.09 * (1.0 - smoothstep(0.45, 0.8, v_heat));
        h -= (1.0 - sh) * 0.03 * (1.0 - smoothstep(0.45, 0.8, v_heat));
        h += min(ph, 0.55) + v_bchar * 0.1 * (0.6 + 0.4 * detail);
        c = vec3(clamp(h, 0.0, 1.25));
        if (u_tag > 0.5) c.b = 0.0;
        c = mix(c, u_fogCol, fog);
    } else {
        vec3 alb = v_col * v_col;
        alb *= clamp(1.0 + detail * u_detailAmt, 0.3, 1.8);
        alb *= 1.0 - max(u_char, v_bchar) * 0.9;
        vec3 hemi = mix(u_gndCol, u_skyCol, n.y * 0.5 + 0.5);
        c = alb * (u_sunCol * ndl * sh + hemi) + alb * pl * 1.4;
        c += vec3(1.0, 0.38, 0.08) * max(u_heatAdd - 0.4, 0.0) * u_char * 2.2
           * smoothstep(0.62, 0.85, d.r) * smoothstep(0.45, 0.7, dm.g);
        float spec = pow(max(dot(reflect(-u_sunDir, n), normalize(u_cam - v_wp)), 0.0), 24.0) * u_wet;
        c += u_sunCol * spec * sh * 0.5;
        c = mix(c, u_fogCol, fog);
    }
    o = vec4(c, 1.0);
}
