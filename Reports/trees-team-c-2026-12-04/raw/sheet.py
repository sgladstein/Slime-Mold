import sys
from PIL import Image, ImageDraw
# sheet.py OUT.png cols img1 img2 ... (each scaled to 640 wide, HUD cropped)
out, cols, files = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
ims=[]
for f in files:
    im=Image.open(f).convert('RGB').crop((0,40,1280,710))
    im=im.resize((640,335)); d=ImageDraw.Draw(im); d.text((6,4),'/'.join(f.split('/')[-2:]),fill=(255,255,255)); ims.append(im)
rows=(len(ims)+cols-1)//cols
W=Image.new('RGB',(640*cols,335*rows))
for i,im in enumerate(ims): W.paste(im,((i%cols)*640,(i//cols)*335))
W.save(out)
