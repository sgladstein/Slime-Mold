Base-pass cost variants (Look lane, 12-16), all of view.wgsl at main f46cac9d4, swapped in at run time with
LARDER_VIEW_WGSL=PATH (no rebuild). Time each against v-today on the g3 setup (P8, 4K, detail 40, larder 667,295, zoom 6):
- v-today: unchanged copy (the baseline).
- v-base-notrees: base skips reading the trees pass's cache (crowns, shadows, wood floor, flowers). The trees pass still runs.
- v-base-nofloor: base skips only the wood floor and wildflowers.
- v-nosites: no trees anywhere (tree_site 0): the trees pass and base's use both empty.
main at f46cac9d4
