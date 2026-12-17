Look lane, 12-17: what in #1362 (mountains) and the wood floor costs base. Each is view.wgsl at main de935f7cb with one thing off; swap with LARDER_VIEW_WGSL=PATH (no rebuild) on a de935f7cb build. g3 setup: P8, 4K, detail 40, larder 667,295, zoom 6; two runs each alternating with v-today.
- v-today: unchanged copy.
- v-nolap: rock's crest/gully light (five rock_rise + land_at samples a pixel) off.
- v-nochute: the steep slopes' chutes and buttresses (16 ridged noises a pixel) off.
- v-nofine: only the fine half of the chutes (8 of the 16 ridged) off.
- v-noscree: scree_at/scree_over off.
- v-noedge: the rock's ragged foot at its edge off.
- v-nofloor: the wood floor and wildflowers off.
Scratch branch: not for merging; delete after the run.
