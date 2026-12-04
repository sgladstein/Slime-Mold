# Mock-ups for slime meeting trees (12-04 20:39Z). Writes a/b/c.wgsl
# from view.wgsl: A shade (crowns stand over the slime and shade it),
# B swallow (thick slime closes over a tree; it shows dim through the
# goo), C eat (thick slime wilts a tree to a bare snag, as if over time).
src=open('/home/claude/Slime-Mold/src/world/view.wgsl').read()
def rep(s,a,b):
    assert s.count(a)==1,(a[:70],s.count(a)); return s.replace(a,b)
def shade(s):
    # Work the shadow out under the slime too, and lay it and the foot's
    # dark on the slime under the crowns' overlay.
    s=rep(s,"""        tree_ground = gv > 0.001;
        let tp = tree_px(x, y);""","""        tree_ground = true;
        let tp = tree_px(x, y);
        crown_sh = tp.sh; crown_ao = tp.ao;""")
    s=rep(s,"""    var crown_glow = vec3<f32>(0.0);
    // Read under""","""    var crown_glow = vec3<f32>(0.0);
    var crown_sh = 0.0; var crown_ao = 0.0;
    // Read under""")
    s=rep(s,"""    let hid = 1.0 - gv;
    if (crown.w > 0.0 && hid > 0.0) {""","""    let hid = 1.0 - gv;
    if (hid > 0.0 && (crown_sh > 0.0 || crown_ao > 0.0)) {
        c *= 1.0 - (1.2 * crown_sh + 0.6 * crown_ao) * hid * (1.0 - crown.w);
    }
    if (crown.w > 0.0 && hid > 0.0) {""")
    s=rep(s,"const SLIME_UNDER_CROWN: f32 = 0.9;","const SLIME_UNDER_CROWN: f32 = 1.0;")
    return s
def thick_at(s):
    s=rep(s,"""    let leaf = select(1.0 - smoothstep(0.0, 0.75, burn), 0.0, form == 5u);""","""    let thick = smoothstep(TH0, TH1, film_th(tr.x, tr.y));
    LEAFLINE""")
    return s
A=shade(src)
open('/tmp/claude-0/t2/sw/a.wgsl','w').write(A)
# B: swallow
B=thick_at(shade(src)).replace("LEAFLINE","let leaf = select(1.0 - smoothstep(0.0, 0.75, burn), 0.0, form == 5u);")
B=rep(B,"""    if (!hit || a <= 0.0) { return; }
    // The higher surface""","""    if (!hit || a <= 0.0) { return; }
    // Swallowed: under thick slime the crown sinks, seen dim through it.
    a *= 1.0 - 0.8 * thick; col *= 1.0 - 0.45 * thick;
    // The higher surface""")
B=rep(B,"""        } else if (leaf > 0.0 && length(p - cs) < 1.15 * r + aa) {""","""        } else if (leaf > 0.0 && thick < 0.9 && length(p - cs) < 1.15 * r + aa) {""")
open('/tmp/claude-0/t2/sw/b.wgsl','w').write(B)
# C: eat
C=thick_at(shade(src)).replace("LEAFLINE","""let wilt = thick;
    let leaf = min(select(1.0 - smoothstep(0.0, 0.75, burn), 0.0, form == 5u), 1.0 - wilt);""")
C=rep(C,"""                        col = mix(col, TREE_CHAR * 1.4, smoothstep(0.0, 0.7, sc));""","""                        col = mix(col, select(TREE_CHAR * 1.4, vec3<f32>(78.0, 62.0, 30.0), wilt > burn), smoothstep(0.0, 0.7, sc));""")
open('/tmp/claude-0/t2/sw/c.wgsl','w').write(C)
