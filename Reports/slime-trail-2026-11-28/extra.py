if opt=='d':
    rep("    if (streak) { lay_streak(w, cnt, kf, select(0u, dcnt, lv_streak)); }\n", """    if (streak) { lay_streak(w, cnt, kf, select(0u, dcnt, lv_streak)); }
    if (!streak && !member && w.w == 0.0 && (cnt & 0xFFFFu) > 0u) {
        let wdir = vec2<f32>(cos(w.z), sin(w.z));
        let wm = clamp(i32(round(2.5 * kf)), 2, 8);
        for (var j = 1; j <= wm; j++) {
            let tt = f32(j) / f32(wm + 1);
            let p = w.xy - wdir * (f32(j) / kf);
            let qx = i32(floor((p.x - f32(P.ox)) * kf));
            let qy = i32(floor((p.y - f32(P.oy)) * kf));
            if (qx < 0 || qy < 0 || qx >= i32(P.rw) || qy >= i32(P.rh)) { continue; }
            let wf = 0.55 * 2.0 * (1.0 - tt) / f32(wm);
            let hash = fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
            let wa = u32(floor(15.0 * wf + hash));
            if (wa > 0u) { atomicAdd(&fgrid[u32(qy) * P.rw + u32(qx)], wa); }
            if (P.dense_at > 0u && P.ripe_at == 0u && cond == 0u) {
                let la = u32(floor(f32(dcnt) * wf + hash));
                if (la > 0u) { atomicAdd(&fgrid[P.fhalf + u32(qy) * P.rw + u32(qx)], la); }
            }
        }
    }
""")
if opt=='e':
    rep("    // Planets 4 to 8's traits (Look C, 11-24): each biome shows the slime's", """    if (under * m.vis > 0.01) {
        let tr = trail_lin(x, y);
        if (tr > DUST_TRAIL.x) {
            let k = smoothstep(DUST_TRAIL.x, 0.4, tr) * under * m.vis;
            let p = vec2<f32>(x, y);
            let n1 = vnoise(p * 1.3 + 13.0);
            let n2 = vnoise(p * 2.9 + 71.0);
            let crack = (1.0 - smoothstep(0.0, 0.035, abs(n1 - 0.5))) + 0.6 * (1.0 - smoothstep(0.0, 0.03, abs(n2 - 0.5)));
            let crust = vec3<f32>(190.0, 166.0, 112.0) * (0.88 + 0.24 * vnoise(p * 6.0 + 5.0)) * (1.0 - 0.5 * min(crack, 1.0));
            m.albedo = mix(m.albedo, crust, 0.8 * k);
        }
    }
    // Planets 4 to 8's traits (Look C, 11-24): each biome shows the slime's""")
if len(sys.argv) > 2 and sys.argv[2] == 'soft':
    rep("    let off = 1.0 - smoothstep(0.25, 0.55, wide);\n", """    let off = 1.0 - smoothstep(0.25, 0.55, wide);
    if (P.slime_look != 8u && P.slime_look != 9u) { th0 = max(th0, SOFT_TH * smoothstep(0.01, 0.5, wide)); }
""")
    rep("const CORD_VEIL: f32 = 0.3;", "const CORD_VEIL: f32 = 0.3;\nconst SOFT_TH: f32 = 0.14;")
    rep("    var th_h = mix(th, th0 * (1.0 + 0.6 * dense_share), dense_share) * smoothstep(0.05, 0.45, wide);", "    var th_h = mix(th, th0 * (1.0 + 0.6 * dense_share), dense_share) * smoothstep(0.15, 0.6, wide);")
    opt = opt + 's'
if len(sys.argv) > 3 and sys.argv[3] == 'edge':
    rep("smoothstep(0.0, 1.0, lvl) * smoothstep(0.02, 0.5, mk_near)", "smoothstep(0.0, 1.0, lvl) * smoothstep(0.0, 0.12, mk_near)")
    rep("m.glow = vivid * 0.2 * smoothstep(0.01, 0.1, th)", "m.glow = vivid * 0.06 * smoothstep(0.01, 0.1, th)")
    rep("shade *= 1.0 - 0.35 * clamp((toward - h - 0.3) * 0.5, 0.0, 1.0);", "shade *= 1.0 - mix(0.35, 0.15, goo) * clamp((toward - h - 0.3) * 0.5, 0.0, 1.0);")
    rep("let cut_v = cut_share * smoothstep(0.02, 0.5, max(near, wide));", "let cut_v = cut_share * smoothstep(0.0, 0.12, max(near, wide));")
    opt = opt + 'e'
