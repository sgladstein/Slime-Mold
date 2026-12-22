import sys,wave,numpy as np
from scipy.signal import welch
w=wave.open(sys.argv[1]);sr=w.getframerate();b=w.readframes(w.getnframes())
x=np.frombuffer(b,np.int16 if w.getsampwidth()==2 else np.float32).astype(np.float32).reshape(-1,2).mean(1)
f,P=welch(x,sr,nperseg=8192)
cs=[31.5,63,125,250,500,1000,1600,2000,2500,3150,4000,5000,6300,8000,12500]
out=[]
for c in cs:
    m=(f>=c/2**(1/6))&(f<c*2**(1/6)); out.append(10*np.log10(P[m].sum()+1e-20))
mx=max(out); print(' '.join(f"{c:g}:{o-mx:.0f}" for c,o in zip(cs,out)))
