import json, html
I = json.load(open('/tmp/claude-0/hud/icons.json'))
def conv(paths):
    out=[]
    for d in paths:
        fill=d.startswith('F'); d=d[1:] if fill else d
        st='fill="currentColor" stroke="none"' if fill else 'fill="none" stroke="currentColor"'
        if d.startswith('O'):
            x,y,r=d[1:].split(); out.append(f'<circle cx="{x}" cy="{y}" r="{r}" {st}/>')
        elif d.startswith('R'):
            x,y,w,h=d[1:].split(); out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1.2" {st}/>')
        else: out.append(f'<path d="{d}" {st}/>')
    return ''.join(out)
NEW = {
 'Harden': ["M2.5 12 L21.5 12 L21.5 21.5 L2.5 21.5 Z","M2.5 16.75 L21.5 16.75","M9 12 L9 16.75","M15 12 L15 16.75","M5.8 16.75 L5.8 21.5","M12 16.75 L12 21.5","M18.2 16.75 L18.2 21.5","M7 7.5 L12 2.5 L17 7.5"],
 'Repair': ["M14.6 3.4 C12.2 3.4 10.4 5.6 11 8 L3.9 15.1 C3.1 15.9 3.1 17.2 3.9 18 L6 20.1 C6.8 20.9 8.1 20.9 8.9 20.1 L16 13 C18.4 13.6 20.6 11.8 20.6 9.4 L17.8 12.2 L14.6 11.4 L13.8 8.2 L16.6 5.4 C16 3.8 15.3 3.4 14.6 3.4 Z"],
 'Render': ["M12 2.5 L20 7.2 L20 16.8 L12 21.5 L4 16.8 L4 7.2 Z","M12 8 L12 16","M8 12 L16 12"],
 'Loadout': ["R4 7.5 10.5 13.5","M8 7.5 L8 3.5 L19 3.5 L19 17 L14.5 17"],
 'EditLoadout': ["R3.5 7 9.5 13.5","M7 7 L7 3.5 L16 3.5 L16 6.5","M13.5 20.5 L14.3 16.8 L19.8 11.3 L22 13.5 L16.5 19 Z"],
 'Demolish': ["M3 21 L3 11 L9 11 L11 14 L13.5 12.5 L15.5 16 L21 16 L21 21 Z","M3 16 L15.5 16","M8 11 L8 16","M12 16 L12 21","M6 16 L6 21","M18 16 L18 21","FM14 4.5 L17 3.5 L17.6 6.5 L14.6 7.5 Z","FM18.5 8 L21 7.6 L21 10.2 L18.6 10.6 Z"],
 'CallOff': ["O12 12 9","M8.8 8.8 L15.2 15.2","M15.2 8.8 L8.8 15.2"],
 'Back': ["M9.5 6 L4 11.5 L9.5 17","M4 11.5 L14 11.5 C17.5 11.5 20 14 20 17.5 L20 19"],
 'Pump': ["M12 3 L6.5 20.5","M12 3 L17.5 20.5","M8.6 14 L15.4 14","M10 9 L14 9","M3.5 20.5 L20.5 20.5","FO12 17.6 1.5"],
 'Siren': ["M3.5 9 L7.5 9 L12.5 4.5 L12.5 19.5 L7.5 15 L3.5 15 Z","M16 8.8 C17.4 10.4 17.4 13.6 16 15.2","M19 6 C21.6 9 21.6 15 19 18"],
 'Outpost': ["M3.5 11 L12 4 L20.5 11","M6 9.3 L6 20.5 L18 20.5 L18 9.3","M10 20.5 L10 15 L14 15 L14 20.5"],
 'Rally': ["M6 21 L6 3","M6 4 L18.5 4 L15.5 8 L18.5 12 L6 12","M3 21 L10 21"],
 'Road': ["M8.5 3 L5 21","M15.5 3 L19 21","M12 4 L12 7","M12 10.5 L12 13.5","M12 17 L12 20"],
 'Tools': ["M3 9 L21 9 L21 20 L3 20 Z","M9 9 L9 5.5 L15 5.5 L15 9","M3 13.5 L21 13.5","M10.5 12 L13.5 12 L13.5 15 L10.5 15 Z"],
 'Refit': ["M5 10 C6 6.5 9 4.5 12.5 4.5 C15.5 4.5 18 6 19.5 8.5","M19.5 4 L19.5 8.5 L15 8.5","M19 14 C18 17.5 15 19.5 11.5 19.5 C8.5 19.5 6 18 4.5 15.5","M4.5 20 L4.5 15.5 L9 15.5"],
 'StopRepair': ["M14.6 3.4 C12.2 3.4 10.4 5.6 11 8 L3.9 15.1 C3.1 15.9 3.1 17.2 3.9 18 L6 20.1 C6.8 20.9 8.1 20.9 8.9 20.1 L16 13 C18.4 13.6 20.6 11.8 20.6 9.4 L17.8 12.2 L14.6 11.4 L13.8 8.2 L16.6 5.4 C16 3.8 15.3 3.4 14.6 3.4 Z"],
}
def svg(name, new=False, cls='ic'):
    body = conv(NEW[name]) if new else I[name]
    return f'<svg class="{cls}" viewBox="0 0 24 24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{body}</svg>'
HEX = '<svg class="ci" viewBox="0 0 24 24" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">'+I['Crystal']+'</svg>'
def btn(icon, label, key, cost=None, new=False, mode='lab', dim=False, on=False, word=None):
    c = 'btn '+mode+(' dim' if dim else '')+(' on' if on else '')
    ic = svg(icon,new)
    k = f'<span class="kc">{html.escape(key)}</span>' if key else ''
    if mode=='lab':
        sub = f'<span class="cost">{HEX}{cost}</span>' if cost else ''
        return f'<div class="{c}">{ic}<span class="txt"><span class="nm">{html.escape(label)}</span>{sub}</span>{k}</div>'
    if mode=='sq':
        sub = f'<span class="cost sqc">{HEX}{cost}</span>' if cost else ''
        return f'<div class="{c}">{k}{ic}{sub}</div>'
    if mode=='stk':
        sub = f'<span class="cost stc">{HEX}{cost}</span>' if cost else ''
        return f'<div class="{c}">{k}{ic}<span class="wd">{html.escape(word or label)}</span>{sub}</div>'
def empty(mode='lab'): return f'<div class="btn {mode} hole"></div>'
def card(btns, mode='lab', cols=6):
    return f'<div class="card {mode}" style="--cols:{cols}">'+''.join(btns)+'</div>'

# main page (today's names/icons) as data
MAIN = [('Attack','Attack-move','R',None,False,'Attack'),('Shield','Guard','F',None,False,'Guard'),('Crystal','Drain crystal','G',None,False,'Drain'),('Eye','Fire: defend','X',None,False,'Defend'),('HoldFire','Hold fire','Z',None,False,'Hold fire'),('Heart','Heal','L',None,False,'Heal'),
        ('Recruit','Buy soldier','B','400',False,'Soldier'),('Crystal','Pump','U','500',False,'Pump'),('Wall','Wall','V','20',False,'Wall'),('Turret','Build','Q',None,False,'Build'),('Grenade','Tools','E',None,False,'Tools'),('FormBlob1','Blob, tight','T',None,False,'Blob')]
MAIN_NEW = [(a,b,c,d,e,f) for (a,b,c,d,e,f) in MAIN]
MAIN_NEW[7]=('Pump','Pump','U','500',True,'Pump'); MAIN_NEW[10]=('Tools','Tools','E',None,True,'Tools')
MAIN_NEW[6]=('Recruit','Soldier','B','400',False,'Soldier'); MAIN_NEW[0]=('Attack','Attack move','R',None,False,'Attack'); MAIN_NEW[3]=('Eye','Defend','X',None,False,'Defend'); MAIN_NEW[11]=('FormBlob1','Blob tight','T',None,False,'Blob')
def mainrow(mode, data):
    return card([btn(a,b,c,d,e,mode,word=f) for (a,b,c,d,e,f) in data], mode)

# wall card
wall_today = card([btn('Close','Demolish','Del',None,dim=True), btn('Upgrade','Harden','U','240'), empty(), btn('Upgrade','Repair','R','120'), empty(), empty()]+[empty()]*6)
wall_new = card([btn('Repair','Repair','R','120',True), btn('Harden','Harden','U','240',True), empty(), empty(), empty(), btn('Demolish','Demolish','Del',None,True,dim=True)]+[empty()]*6)
tur_today = card([btn('Close','Demolish','Del','+175'), btn('Upgrade','Render','U','600'), btn('Upgrade','Loadout 2','L'), btn('Upgrade','Repair','R',dim=True), empty(), empty()]+[empty()]*6)
tur_new = card([btn('Repair','Repair','R',None,True,dim=True), btn('Render','Render','U','600',True), btn('Loadout','Loadout 2','L',None,True), btn('EditLoadout','Edit loadout','H',None,True), btn('Refit','Refit','F',None,True,dim=True), btn('Demolish','Demolish','Del','+175',True)]+[empty()]*6)

ICONROWS = [
 ('Harden (wall)','Upgrade','Harden','Bricks under a chevron: the same wall, a level stronger. Not the pump’s level-up.'),
 ('Repair','Upgrade','Repair','A wrench. Mending, not improving. Press again to stop shows it lit, as Hold fire does.'),
 ('Render (turret)','Upgrade','Render','A food hex with a plus: kills near it pay food.'),
 ('Loadout N (turret)','Upgrade','Loadout','Two cards, one behind the other: the next loadout.'),
 ('Edit loadout','Upgrade','EditLoadout','A card and a pencil.'),
 ('Refit','Turret','Refit','Two turning arrows: swap this one building to another design.'),
 ('Demolish','Close','Demolish','A wall broken down, chunks falling. The X stays for Back and Call it off only.'),
 ('Call it off (ghost)','Close','CallOff','An X in a ring: cancel, money back.'),
 ('Back (every page)','Close','Back','A return arrow, the same at the far right of every page.'),
 ('Pump','Crystal','Pump','A pump rig over a drip. Today it is the exact glyph of Drain crystal beside it, and of the food price.'),
 ('Tools page','Grenade','Tools','A kit box. The grenade stays on Blast, the first tool inside.'),
 ('Siren','Alert','Siren','A speaker calling. The warning triangle stays on Provoke and on alerts.'),
 ('Outpost','Hold','Outpost','A hut: a second drop-off. The shield-with-bar stays on Still.'),
 ('Rally point','Move','Rally','A flag where the squad gathers.'),
 ('Lay a road','Move','Road','A road with its centre line.'),
]
def iconrow(r):
    name, old, new, why = r
    return f'<tr><td class="bn">{name}</td><td><div class="sw old">{svg(old)}</div></td><td><div class="sw nw">{svg(new,True)}</div></td><td class="why">{why}</td></tr>'

SHOTS = [
 ('main-100.jpg','Main page at your screen (3840 x 2004, 250%), UI size 100%','The command card is labelled: icon, name, key, price. Pump and Drain crystal wear the same hexagon, and the price is a third.'),
 ('main-125.jpg','The same at UI size about 125%','The card drops every label for 42-unit squares, while the gun panel to the left holds an empty “No gun cards yet” box and the squad panel is two thirds empty glass.'),
 ('main-150.jpg','The same at UI size about 150%','The same squares, bigger. Twelve icons and a letter each; the name only on hover.'),
 ('build-100.jpg','Build page','Sentry, Quick build 2 and Quick build 3 share one turret glyph, and so does the Build button that opened the page. Lure and “Lures on/off” share the lure. Holes in the grid.'),
 ('tools-100.jpg','Tools page (planet 1, nothing owned)','Five locked tiles; Back alone at the far right of row 2. Det cord wears the Burn flame.'),
 ('wall-100.jpg','A wall, picked and worn to 50%','Harden and Repair: the same double chevron, one slot apart. Demolish is greyed with an X. The orange line under the health bar is cut off (“Click open gr…”).'),
 ('turret-100.jpg','A turret, picked','Render, Loadout 2 and Repair: three buttons, one icon. Demolish first in the row, under the hand that reaches for Repair.'),
]
def shot(s):
    f,t,c=s
    return f'<figure class="shot"><img src="{f}" alt="{html.escape(t)}" loading="lazy"><figcaption><b>{t}.</b> {c}</figcaption></figure>'

FINDINGS = [
 ('One icon, six jobs','The double chevron (Icon::Upgrade) is on Harden, Repair, Render, a pump’s Upgrade, Loadout and Edit loadout. On a turret three of them sit side by side. You read the word, never the picture, and when the card goes square there is no word.','Fix in icons'),
 ('More pairs that share a glyph','Pump and Drain crystal (and the food price) share the crystal hex; Sentry, Quick build, Build and Refit share the turret; Siren and Provoke the warning triangle; Outpost and Still the shield; Rally and Road the arrow; Demolish, Call it off and Back the X; the Tools page and Blast the grenade. Fifteen buttons get their own glyph below.','Fix in icons'),
 ('Labels go first when room is short','At about 125% UI size and up the command card turns into bare squares, though the gun panel and squad panel beside it are mostly empty. The allocator (Hud::bar_fit) gives the labels up before it shrinks anything else.','Your call: options A to D'),
 ('The building card wanders','Its buttons sit where each was added: Demolish first, a hole, Repair fourth. Repair, the one you press most, has no fixed home, and Demolish sits where the hand lands first.','Fixed slots, below'),
 ('A cut-off line on every building','“Its actions are on the card. Click open gr…” runs off the panel in orange under every picked building. It is a hint for the first time, shown every time.','Drop it, or once'),
 ('Two-line names that read like code','“Fire: / defend”, “Attack / move”, “Blob, / tight”: a colon or comma wrapped onto two lines. One-word names fit on one line at every size the card is labelled.','Rename'),
 ('An empty gun panel takes a fifth of the bar','On planet 1, “No gun cards yet / the shop sells them” is a 400-pixel box at 4K. It could be one line, and give its room to the card’s labels.','Part of option A'),
 ('Hints sit on the bar’s edge','The coaching line and the “4 idle” pill overlap the top of the bar and each other.','Small, Look lane'),
]
def finding(i,f):
    t,b,tag=f
    return f'<li class="fd"><div class="fh"><span class="n">{i}</span><h3>{t}</h3><span class="tag">{tag}</span></div><p>{b}</p></li>'

OPTS = [
 ('A','Labels win the room','The allocator shrinks the empty gun panel to one line and the squad panel toward its floor before it gives up the card’s labels. Squares only where the window really is too narrow.', mainrow('lab',MAIN_NEW), 'Keeps today’s labelled card at 125% on your screen; about 150% too once the gun panel is empty. Costs nothing on screen height.'),
 ('B','Word under the icon','When the card must be square, each tile keeps one short word under its icon (Attack, Guard, Drain, Defend, Pump…), the key in the corner, the price beside the word. Tiles grow about 12 units taller.', mainrow('stk',MAIN_NEW), 'Readable at any UI size; the bar grows about 10% in height there. Names have to be one word, eight letters at most.'),
 ('C','A and B together','Labelled while there is room (A), word-under-icon when there is not (B). Never a bare square.', '', 'Recommended. The square tile with no word goes away.'),
 ('D','Leave it','Squares above about 125%, the name on hover, as today. Only the icons change.', mainrow('sq',MAIN_NEW), 'Least work; the new icons carry the meaning alone.'),
]
def opt(o):
    k,t,b,mock,note=o
    rec = ' rec' if k=='C' else ''
    return f'<section class="opt{rec}"><div class="oh"><span class="ok">{k}</span><h3>{t}</h3>{"<span class=pill>Recommended</span>" if rec else ""}</div><p>{b}</p>{"<div class=scroll>"+mock+"</div>" if mock else ""}<p class="note">{note}</p></section>'

CSS = open('/tmp/claude-0/hud/style.css').read()
out = f'''<title>Plasmodia HUD review</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&family=Space+Grotesk:wght@500;600&display=swap">
<style>{CSS}</style>
<main class="wrap">
<header class="top">
<p class="eyebrow">Plasmodia · HUD and buttons · 30 Nov 2026 · main at 3bfa3c8</p>
<h1>HUD and button review</h1>
<p class="lead">Harden and Repair share one icon, and so do four other building actions. Fifteen buttons in all share a glyph with another, and above about 125% UI size the card drops every name. Below: what your screen shows today, eight findings, a new glyph for each shared one, and four ways to keep names on the buttons.</p>
<div class="ask"><b>Your pick:</b> how names stay on the buttons when room is short (A, B, C or D, below). I recommend <b>C</b>. The new icons, the fixed building slots and the renames go ahead with any choice unless you say otherwise.</div>
</header>

<h2>What your screen shows today</h2>
<p class="sec">Filmed from main in the game itself, at 3840 x 2004 like your maximised window, planet 1, squad mode. Halved for the page.</p>
<div class="shots">{''.join(shot(s) for s in SHOTS)}</div>

<h2>Findings, worst first</h2>
<ol class="fds">{''.join(finding(i+1,f) for i,f in enumerate(FINDINGS))}</ol>

<h2>One glyph, one meaning</h2>
<p class="sec">Drawn in the game’s own icon language: a 24-unit box, 2-unit round strokes, the same paths the game rasterises. Left is today, right is proposed.</p>
<div class="scroll"><table class="icons"><thead><tr><th>Button</th><th>Today</th><th>New</th><th>Why</th></tr></thead><tbody>{''.join(iconrow(r) for r in ICONROWS)}</tbody></table></div>

<h2>The building card: fixed slots</h2>
<p class="sec">Repair always first, under R. The building’s own upgrade (Harden, Render, a pump’s Upgrade) second, under U. Loadout, Edit loadout and Refit next. Demolish always last at the far right, away from the hand, as Back is on the pages.</p>
<div class="pair"><div><p class="cap">Wall today</p><div class="scroll">{wall_today}</div></div><div><p class="cap">Wall proposed</p><div class="scroll">{wall_new}</div></div>
<div><p class="cap">Turret today</p><div class="scroll">{tur_today}</div></div><div><p class="cap">Turret proposed</p><div class="scroll">{tur_new}</div></div></div>

<h2>Names on the buttons when room is short</h2>
<p class="sec">Today the card is labelled at UI size 100% on your screen and at 1080p, and turns to bare squares from about 125%. The mock-ups use the main page with the new Pump and Tools glyphs and one-word names.</p>
<div class="opts">{''.join(opt(o) for o in OPTS)}</div>

<h2>Small fixes that go with any pick</h2>
<ul class="small">
<li>One-word names: “Defend” and “Free fire” on the fire button (the eye and crosshair already say which), “Attack move” without the hyphen, “Blob tight” without the comma.</li>
<li>The orange “Its actions are on the card…” line goes; the first-sight hints can carry it once.</li>
<li>Back sits in the same last slot on every page, with the return arrow.</li>
<li>Quick build slots show their design’s firing style (sentry, mortar, sprayer…) instead of three identical turrets.</li>
<li>The coaching line moves clear of the bar and the idle pill.</li>
</ul>

<h2>What is not changing</h2>
<p class="body">The bar’s height and order (gun, squad, card, minimap), the colours of the `theme` set, the keys, the top bar and the slime gauge, and what any button does. The split buttons and the hardened wall look are being built in their own threads; this review leaves them to those threads.</p>
<p class="foot">Stills: <code>larder-world look=… run=1:1 mode=squads hand=idle screen=3840x2004 ui=135%</code> (135% here equals your 250% Windows scale at UI size 100%), with <code>card=build|tools|pick|hurt</code> and <code>ui=170%</code> and <code>ui=200%</code> for the larger UI sizes.</p>
</main>'''
open('/tmp/claude-0/hud/page/index.html','w').write(out)
