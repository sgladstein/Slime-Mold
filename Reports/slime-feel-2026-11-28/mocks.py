base0=open('/home/claude/Slime-Mold/src/world/view.wgsl').read()
a5=open('/tmp/claude-0/c/organic/c/a5.wgsl').read()
def rep(s,a,b,n=1):
    assert s.count(a)==n,(a[:70],s.count(a)); return s.replace(a,b)
def make(mock):
    s = a5 if mock==1 else base0
    s=rep(s,"struct Mat { albedo","var<private> mk_near: f32;\nvar<private> mk_wide: f32;\nvar<private> mk_trail: f32;\nconst MOCK: u32 = %du;\nstruct Mat { albedo"%mock)
    s=rep(s,"    let tm = max(th, 0.4 * near);\n","    let tm = max(th, 0.4 * near);\n    mk_near = near; mk_wide = wide; mk_trail = trail;\n")
    if mock!=1:
        s=rep(s,"THREAD_VEIL * trail * smoothstep(0.02, 0.12, wide)","THREAD_VEIL * trail * min(wide / 0.5, 1.0) * min(wide / 0.5, 1.0)")
    # level colour fades in with the walkers' own count: no hard disc where level meets the trail's gold
    s=rep(s,"    if (lvl > 0.0) { vivid = mix(vivid, mix(level_rgb(lvl), ASH_RGB, 0.75 * cut), smoothstep(0.0, 1.0, lvl)); }",
            "    if (lvl > 0.0) { vivid = mix(vivid, mix(level_rgb(lvl), ASH_RGB, 0.75 * cut), smoothstep(0.0, 1.0, lvl) * smoothstep(0.02, 0.5, mk_near)); }")
    block={1:"""
    if (MOCK == 1u) {
        // Living goo: light through the slime (Beer-Lambert), its colour what passes.
        let t = th * 4.0;
        let deep = vivid * (1.0 - 0.25 * smoothstep(0.5, 1.0, th));
        let sig = -log(clamp(deep / 255.0, vec3<f32>(0.05), vec3<f32>(1.0)));
        let a = 1.0 - exp(-0.8 * t);
        m.albedo = soil * exp(-sig * t) * (1.0 - a) + deep * a;
        m.vis = exp(-5.0 * th);
        m.gloss = (0.45 + 0.35 * sqrt(th)) * (1.0 - 0.6 * cut);
        // light through the thin edge
        m.glow = vivid * 0.28 * smoothstep(0.01, 0.1, th) * (1.0 - smoothstep(0.2, 0.6, th));
    }
""",2:"""
    if (MOCK == 2u) {
        // Physarum: a matte see-through sheet; `shaded` lights its ridges as veins.
        let lite = mix(vivid, vec3<f32>(255.0, 225.0, 90.0), 0.45);
        let a = 0.75 * (1.0 - exp(-5.0 * th));
        m.albedo = mix(soil, mix(soil, lite, 0.55), a);
        let tt = pow(clamp(mk_trail * (1.0 - smoothstep(0.25, 0.55, mk_wide)), 0.0, 1.0), 2.5);
        m.albedo = mix(m.albedo, mix(soil, lite, 0.4), 0.6 * tt * (1.0 - a));
        m.vis = 1.0 - smoothstep(0.1, 0.9, a + 0.3 * tt);
        m.gloss = 0.1;
        m.glow = lite;
    }
""",3:"""
    if (MOCK == 3u) {
        // Glowing filaments: a dark see-through body; `shaded` lights its ridges.
        let a = 1.0 - exp(-4.0 * th);
        m.albedo = mix(soil, soil * 0.25 + vivid * 0.06, a);
        let tt = pow(clamp(mk_trail * (1.0 - smoothstep(0.25, 0.55, mk_wide)), 0.0, 1.0), 2.5);
        m.glow = vivid * (0.1 * a + 0.2 * tt);
        m.vis = 1.0 - smoothstep(0.05, 0.6, a);
        m.gloss = 0.12;
    }
"""}[mock]
    s=rep(s,"    m.body = 0.0;\n    m.gem = 0.0;\n",block+"    m.body = 0.0;\n    m.gem = 0.0;\n")
    relief={1:0.55,2:0.35,3:0.3}[mock]; specm={1:0.9,2:0.15,3:0.25}[mock]
    s=rep(s,"    var shade = 1.0 + 1.25 * (dot(n, l) - l.z);\n","    var shade = 1.0 + %.2f * (dot(n, l) - l.z);\n"%relief)
    if mock==1:
        s=rep(s,"    let dx = cells_height(x + e, y) - hc0;\n    let dy = cells_height(x, y + e) - hc0;\n","    let dx = (cells_height(x + 2.5 * e, y) - cells_height(x - 2.5 * e, y)) * 0.2;\n    let dy = (cells_height(x, y + 2.5 * e) - cells_height(x, y - 2.5 * e)) * 0.2;\n")
        # broad soft jelly highlight
        s=rep(s,"    let so = clamp(6.0 / P.zoom, 0.4, 1.5);\n","    let so = clamp(12.0 / P.zoom, 0.8, 2.5);\n")
    s=rep(s,"    var spec = pow(max(dot(ns, half_v), 0.0), 22.0 + 46.0 * m.gloss) * m.gloss * (0.6 + 0.9 * m.gloss);\n","    var spec = %.2f * pow(max(dot(ns, half_v), 0.0), 22.0 + 46.0 * m.gloss) * m.gloss * (0.6 + 0.9 * m.gloss);\n"%specm)
    # veins from the height field's ridges (the walkers' own crowding), per pixel
    post={1:"",2:"""
    if (MOCK == 2u) { c -= m.glow; }
    if (MOCK == 2u && th_here > 0.02) {
        let e2 = 0.9;
        let lap = cells_height(x + e2, y) + cells_height(x - e2, y) + cells_height(x, y + e2) + cells_height(x, y - e2) - 4.0 * hc0;
        let crest = (1.0 - smoothstep(0.04, 0.22, gl)) * smoothstep(0.02, 0.2, -lap);
        let ridge = crest * smoothstep(0.1, 0.5, th_here);
        c = mix(c, m.glow * 1.1, 0.95 * ridge);
    }
""",3:"""
    if (MOCK == 3u && th_here > 0.02) {
        let e2 = 0.9;
        let lap = cells_height(x + e2, y) + cells_height(x - e2, y) + cells_height(x, y + e2) + cells_height(x, y - e2) - 4.0 * hc0;
        let crest = (1.0 - smoothstep(0.04, 0.22, gl)) * smoothstep(0.02, 0.2, -lap);
        let ridge = crest * smoothstep(0.1, 0.5, th_here);
        c += m.glow * 7.0 * ridge;
    }
"""}[mock]
    anchor="    // The fire's body, at this pixel (`flame_body` of the B-spline heat):\n"
    s=rep(s,anchor,post+anchor)
    s=s.replace("VRK","%.3f"%VRK)
    open(f'/tmp/claude-0/c/organic/m/m{mock}.wgsl','w').write(s)
import sys
VRK=float(sys.argv[1]) if len(sys.argv)>1 else 0.25
for k in (1,2,3): make(k)
print('ok')
