from PIL import Image, ImageDraw, ImageFont
import glob, os
_open=Image.open
Image.open=lambda f:_open(f).convert('RGB')
OUT="/home/claude/Slime-Mold/Reports/planet-review-2026-12-03"
B=["Meadow","Barrens","Fen","Valley","Jungle","Highlands","Caves"]
def font(sz):
    for f in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"]:
        if os.path.exists(f): return ImageFont.truetype(f,sz)
    return ImageFont.load_default()
F=font(22)
def label(d,x,y,t):
    w=d.textlength(t,font=F)
    d.rectangle([x,y,x+w+14,y+32],fill=(0,0,0))
    d.text((x+7,y+4),t,fill=(255,255,255),font=F)
WORLD=(90,34,1190,714)
# 1 run strip at 12 s
fair=['Meadow','Barrens','Fen','Fen','Valley','Valley','Jungle','Jungle','Highlands','Caves','Caves','Home world']
W,H=550,340
sheet=Image.new("RGB",(W*4+30,H*3+20),(14,19,22)); d=ImageDraw.Draw(sheet)
for i,s in enumerate(range(1,13)):
    f=glob.glob(f"mockfilm/base-s{s}/*-all.png")
    if not f: f=glob.glob(f"run/s{s}/*-all.png")
    im=Image.open(f[0]).crop(WORLD).resize((W,H),Image.LANCZOS)
    x,y=(i%4)*(W+10),(i//4)*(H+10); sheet.paste(im,(x,y)); label(d,x+6,y+6,f"{s}  {fair[i]}")
sheet.save(f"{OUT}/run-strip.jpg",quality=80)
# 2 biome seeds
W,H=400,248
sheet=Image.new("RGB",(W*4+30,H*7+60),(14,19,22)); d=ImageDraw.Draw(sheet)
for di in range(7):
    for s in range(4):
        im=Image.open(glob.glob(f"biomes/d{di+1}s{s+1}/*-all.png")[0]).crop(WORLD).resize((W,H),Image.LANCZOS)
        x,y=s*(W+10),di*(H+10); sheet.paste(im,(x,y))
        if s==0: label(d,x+6,y+6,B[di])
sheet.save(f"{OUT}/biome-seeds.jpg",quality=78)
# 3 near strip (3 s, below the landing card)
W,H=550,240
sheet=Image.new("RGB",(W*4+30,H*3+20),(14,19,22)); d=ImageDraw.Draw(sheet)
for i,s in enumerate(range(1,13)):
    im=Image.open(glob.glob(f"run/s{s}/*-near.png")[0]).crop((0,215,1280,710)).resize((W,int(W*495/1280)),Image.LANCZOS).crop((0,0,W,H))
    x,y=(i%4)*(W+10),(i//4)*(H+10); sheet.paste(im,(x,y)); label(d,x+6,y+6,f"{s}  {fair[i]}")
sheet.save(f"{OUT}/near-strip.jpg",quality=80)
# 4 light pairs at zoom 4
for s in [2,5,9,12]:
    for v,n in [("base","before"),("mock","after")]:
        im=Image.open(glob.glob(f"mockfilm2/{v}-s{s}/*-near.png")[0]).crop((0,40,1280,710)).resize((800,419),Image.LANCZOS)
        im.save(f"{OUT}/light-s{s}-{n}.jpg",quality=82)
# 5 caves
for v,n in [("base","before"),("mock","after")]:
    Image.open(glob.glob(f"mockfilm2/{v}-s10/*-all.png")[0]).crop(WORLD).resize((800,495),Image.LANCZOS).save(f"{OUT}/caves-all-{n}.jpg",quality=82)
    Image.open(glob.glob(f"mockfilm2/{v}-s10/*-near.png")[0]).crop((0,40,1280,710)).resize((800,419),Image.LANCZOS).save(f"{OUT}/caves-near-{n}.jpg",quality=82)
# 6 shapes
for name,src in [("crater","crater-p2s2"),("island","island-p1s3"),("canyon","canyon-p4s1")]:
    Image.open(glob.glob(f"shapes/{src}/*-all.png")[0]).crop(WORLD).resize((800,495),Image.LANCZOS).save(f"{OUT}/shape-{name}.jpg",quality=82)
for f in sorted(glob.glob(f"{OUT}/*.jpg")): print(os.path.basename(f), os.path.getsize(f)//1024,"KB")
