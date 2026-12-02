# clip.py DIR T0 T1 OUT [W] [crop=w:h:x:y] : frames in [T0,T1] at 15 fps real time
import sys,os,re,subprocess,tempfile
d,t0,t1,out=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),sys.argv[4]
w=int(sys.argv[5]) if len(sys.argv)>5 else 960
crop=sys.argv[6] if len(sys.argv)>6 else None
fr=[]
for f in os.listdir(d):
    if not f.endswith('-near.png'): continue
    m=re.search(r'-(\d+)(ms|s)-near',f); t=int(m[1])/(1000 if m[2]=='ms' else 1)
    if t0-1e-3<=t<=t1+1e-3: fr.append((t,f))
fr.sort()
lst=tempfile.NamedTemporaryFile('w',suffix='.txt',delete=False)
for t,f in fr: lst.write(f"file 'file:{os.path.abspath(os.path.join(d,f))}'\nduration {1/15}\n")
lst.close()
vf=(f"crop={crop}," if crop else "")+f"scale={w}:-2:flags=lanczos"
subprocess.run(['ffmpeg','-nostdin','-loglevel','error','-y','-f','concat','-safe','0','-i',lst.name,'-vf',vf,'-r','15','-c:v','libx264','-preset','slow','-crf',os.environ.get('CRF','27'),'-pix_fmt','yuv420p','-movflags','+faststart','-an',out],check=True)
print(out,len(fr),'frames',os.path.getsize(out)//1024,'KB')
