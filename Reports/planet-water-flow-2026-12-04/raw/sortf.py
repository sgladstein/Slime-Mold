import sys,re,os,glob
d=sys.argv[1]
def t(f):
    m=re.search(r'-(\d+)(ms|s)-near\.png$',f); v=int(m.group(1)); return v if m.group(2)=='ms' else v*1000
fs=sorted(glob.glob(d+'/*-near.png'),key=t)
for f in glob.glob(d+'/f*.png'): os.remove(f)
for i,f in enumerate(fs): os.symlink(os.path.abspath(f),'%s/f%04d.png'%(d,i))
