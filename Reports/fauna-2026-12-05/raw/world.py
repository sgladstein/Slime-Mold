import numpy as np, json, struct
def load_world(d):
    b=open(d+'/world.bin','rb').read()
    w,h,site=struct.unpack('<3I',b[:12]); n=w*h; o=12
    flags=np.frombuffer(b,np.uint8,n,o).reshape(h,w); o+=n
    elev=np.frombuffer(b,np.uint16,n,o).reshape(h,w); o+=2*n
    tree=np.frombuffer(b,np.uint32,n,o).reshape(h,w); o+=4*n
    plant=np.frombuffer(b,np.float32,n,o).reshape(h,w)
    trees=[]
    ys,xs=np.nonzero(tree)
    for y,x in zip(ys,xs):
        t=int(tree[y,x]); r8=t&255; ox=(t>>8)&15; oy=(t>>12)&15; burn=(t>>16)&255; form=(t>>24)&15
        if r8==0: continue
        sx=(x//site)*site; sy=(y//site)*site
        trees.append(dict(x=sx+(ox+.5)*site/16, y=sy+(oy+.5)*site/16, r=r8/255*site, form=form, burn=burn))
    return dict(w=w,h=h,site=site,wet=(flags&1)>0,rock=(flags&2)>0,agar=(flags&4)>0,elev=elev,plant=plant,trees=trees)
def load_frame(png):
    j=json.load(open(png+'.json'))
    return j
def load_walk(png,w,h):
    return np.fromfile(png+'.walk',np.uint8).reshape(h,w)
