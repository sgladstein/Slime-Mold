import sys
opt=sys.argv[1]; s=open('/tmp/claude-0/c/trail/base.wgsl').read()
def rep(a,b):
    global s
    assert s.count(a)==1, a[:70]; s=s.replace(a,b)
# common: level and starving colour come in with the walkers (near or body count)
rep("    mk_near = near;\n","    mk_near = max(near, wide);\n    let cut_v = cut_share * smoothstep(0.02, 0.5, max(near, wide));\n")
rep("var m1 = cell_mat(ix, iy, tm, cut_share, mat_dense);","var m1 = cell_mat(ix, iy, tm, cut_v, mat_dense);")
rep("let mq = cell_mat_c(cx, cy, tm, cut_share, mat_dense, cs);","let mq = cell_mat_c(cx, cy, tm, cut_v, mat_dense, cs);")
# starving goo dries: matt and paler
rep("m.gloss = mix((0.45 + 0.35 * sqrt(th)) * (1.0 - 0.6 * cut), 0.95, dshare * (1.0 - cut));",
    "m.gloss = mix((0.45 + 0.35 * sqrt(th)) * (1.0 - 0.85 * cut), 0.95, dshare * (1.0 - cut));")
k={'a':0.0,'b':0.0,'c':0.4,'d':0.0,'e':0.0}[opt]
rep("if (P.slime_look == 2u) { th0 = max(th0, SHEET_VEIL * sheet); }", f"if (P.slime_look == 2u) {{ th0 = max(th0, {k} * SHEET_VEIL * sheet * trail); }}")
rep("th0 = max(th0, THREAD_VEIL * trail * wv * wv); }", f"th0 = max(th0, {k} * THREAD_VEIL * trail * trail * wv * wv); }}")
rep("if (P.slime_look == 3u) { th0 = max(th0, CORD_VEIL * cord); }", f"if (P.slime_look == 3u) {{ th0 = max(th0, {k} * CORD_VEIL * cord * trail); }}")
rep("if (P.slime_look == 3u) { th_h = max(th_h, CORD_RISE * trail * cord); }", f"if (P.slime_look == 3u) {{ th_h = max(th_h, {k} * CORD_RISE * trail * cord); }}")
rep("if (P.slime_look == 2u) { th_h = th_h + SHEET_RISE * sheet * sheet; }", f"if (P.slime_look == 2u) {{ th_h = th_h + {k} * SHEET_RISE * sheet * sheet; }}")
if opt=='a':
    rep("""    // Planets 4 to 8's traits (Look C, 11-24): each biome shows the slime's""","""    if (under * m.vis > 0.01) {
        let tr = trail_lin(x, y);
        if (tr > DUST_TRAIL.x) {
            let k = smoothstep(DUST_TRAIL.x, 0.6, tr) * under * m.vis;
            let q = vec2<f32>(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y);
            let glint = smoothstep(0.82, 0.95, vnoise(q * 3.7 + 51.0)) * smoothstep(4.0, 8.0, P.look_zoom);
            m.albedo = m.albedo * (1.0 - 0.6 * k) + (vec3<f32>(120.0, 66.0, 8.0) + vec3<f32>(150.0, 120.0, 70.0) * glint) * k;
        }
    }
    // Planets 4 to 8's traits (Look C, 11-24): each biome shows the slime's""")
exec(open('/tmp/claude-0/c/trail/extra.py').read())
open(f'/tmp/claude-0/c/trail/{opt}.wgsl','w').write(s)
