import sys
src=open('/home/claude/Slime-Mold/src/world/view.wgsl').read()
def rep(s,a,b):
    assert s.count(a)==1,(a[:60],s.count(a)); return s.replace(a,b)
def common(s, lean, shine, sky0, hue):
    s=rep(s,"""    var hc = 2.0 * r;
    if (form == 1u) { hc = 2.3 * r; }
    if (form == 4u) { hc = 1.7 * r; }""","""    var hc = 1.15 * r;
    if (form == 1u) { hc = 1.45 * r; }
    if (form == 4u) { hc = 1.0 * r; }""")
    s=rep(s,"""    let c = tr;
    let cols = tree_cols(form);""",f"""    let c = tr + {lean} * r * vec2<f32>(hash2(vec2<f32>(v * 3.0, 1.0)) - 0.5, hash2(vec2<f32>(v * 3.0, 2.0)) - 0.5);
    let cols = tree_cols(form);""")
    s=rep(s,"""                    col = mix(col, cols[1] * vec3<f32>(1.25, 1.2, 1.05), 0.6 * smoothstep(0.8, 0.97, lit) * sky);""",
      f"""                    col = mix(col, cols[1] * vec3<f32>(1.25, 1.2, 1.05), {shine} * smoothstep(0.8, 0.97, lit) * sky);
                    col *= mix(vec3<f32>(1.0), mix(vec3<f32>(1.14, 1.06, 0.78), vec3<f32>(0.84, 0.98, 1.14), hash2(vec2<f32>(v * 7.0 + tr.x, 5.0 + tr.y))), {hue});""")
    s=rep(s,"col = mix(cols[0], cols[1], k) * (0.7 + 0.3 * sky) * tone;", f"col = mix(cols[0], cols[1], k) * ({sky0} + {1-sky0:.2f} * sky) * tone;")
    s=rep(s,"tree_sh = tp.sh * gv * (1.0 - 0.75 * tp.cover);","tree_sh = tp.sh * gv * (1.0 - 0.45 * tp.cover);")
    return s
# A: matte woodland
a=common(src,0.35,0.0,0.45,0.7)
a=rep(a,"cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * (0.85 + 0.3 * h1);","cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * (0.6 + 0.8 * h1);")
a=rep(a,"cr = rr * sub * (0.85 + 0.3 * hash2(vec2<f32>(f32(k), v * 9.0)));","cr = rr * sub * (0.6 + 0.8 * hash2(vec2<f32>(f32(k), v * 9.0)));")
open('/tmp/claude-0/t2/wgsl/a.wgsl','w').write(a)
# B: painted bands with an outline
b=common(src,0.3,0.0,0.6,0.6)
b=rep(b,"cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * (0.85 + 0.3 * h1);","cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * (0.6 + 0.8 * h1);")
b=rep(b,"cr = rr * sub * (0.85 + 0.3 * hash2(vec2<f32>(f32(k), v * 9.0)));","cr = rr * sub * (0.6 + 0.8 * hash2(vec2<f32>(f32(k), v * 9.0)));")
b=rep(b,"                var ba = 0.0;\n","                var ba = 0.0;\n                var sdm = 1e9;\n")
b=rep(b,"                    let ka = clamp((er - qd) / aa + 0.5, 0.0, 1.0);\n","                    sdm = min(sdm, qd - er);\n                    let ka = clamp((er - qd) / aa + 0.5, 0.0, 1.0);\n")
b=rep(b,"                    let k = clamp(0.1 + 1.0 * lit * (0.55 + 0.45 * sky), 0.0, 1.0);",
"""                    let k0 = clamp(0.1 + 1.0 * lit * (0.55 + 0.45 * sky), 0.0, 1.0);
                    let kq = floor(k0 * 3.0);
                    let k = (kq + smoothstep(0.42, 0.58, fract(k0 * 3.0))) / 3.0;""")
b=rep(b,"""                    if (form == 2u) {
                        // A willow's""","""                    col *= 1.0 - 0.7 * (1.0 - smoothstep(0.6 * aa, 2.2 * aa + 0.04 * r, -sdm));
                    if (form == 2u) {
                        // A willow's""")
# also kill fine leaf noise normal for flat painted look
b=rep(b,"nrm = normalize(nrm + vec3<f32>(-gx, -gy, 0.0) * 1.1 * zfade);","nrm = normalize(nrm + vec3<f32>(-gx, -gy, 0.0) * 0.35 * zfade);")
open('/tmp/claude-0/t2/wgsl/b.wgsl','w').write(b)
# C: airy leaf clumps, ground through the gaps
c=common(src,0.25,0.0,0.5,0.7)
c=rep(c,"""                var n = 7u;
                var spread = 0.5; var sub = 0.52; var flat = 0.75;""","""                var n = 14u;
                var spread = 0.78; var sub = 0.3; var flat = 0.75;""")
c=rep(c,"if (form == 4u) { n = 5u; spread = 0.5; sub = 0.55; flat = 0.3; }","if (form == 4u) { n = 9u; spread = 0.8; sub = 0.34; flat = 0.3; }")
c=rep(c,"if (form == 2u) { n = 7u; spread = 0.46; sub = 0.56; }","if (form == 2u) { n = 14u; spread = 0.7; sub = 0.32; }")
c=rep(c,"if (form == 3u) { n = 8u; spread = 0.5; sub = 0.52; }","if (form == 3u) { n = 16u; spread = 0.8; sub = 0.28; }")
c=rep(c,"let ang = 6.2831853 * (f32(k) + 0.35 * h1) / f32(n) + v * 6.0;","let ang = 2.39996 * f32(k) + 6.2831853 * 0.4 * h1 + v * 6.0;")
c=rep(c,"cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * (0.85 + 0.3 * h1);","cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * sqrt((f32(k) - 0.5 + 0.6 * h1) / f32(n));")
c=rep(c,"cr = rr * sub * (0.85 + 0.3 * hash2(vec2<f32>(f32(k), v * 9.0)));","cr = rr * sub * (0.7 + 0.6 * hash2(vec2<f32>(f32(k), v * 9.0)));")
c=rep(c,"var cc = c; var cr = rr * 0.66; var cz = hc + 0.22 * r;","var cc = c; var cr = rr * 0.42; var cz = hc + 0.22 * r;")
open('/tmp/claude-0/t2/wgsl/c.wgsl','w').write(c)
