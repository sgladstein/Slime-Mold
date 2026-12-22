import sys,wave,numpy as np
from scipy.signal import butter,sosfilt
w=wave.open(sys.argv[1]);sr=w.getframerate();ch=w.getnchannels();sw=w.getsampwidth();b=w.readframes(w.getnframes())
x=(np.frombuffer(b,np.int16).astype(np.float32)/32768 if sw==2 else np.frombuffer(b,np.float32)).reshape(-1,ch).mean(1)
def lev(lo,hi):
    sos=butter(4,[lo,hi],btype='band',fs=sr,output='sos');y=sosfilt(sos,x);n=len(y)//sr
    return 10*np.log10((y[:n*sr].reshape(n,sr)**2).mean(1)+1e-12)
for lo,hi,name in [(25,150,'low 25-150'),(150,1000,'mid'),(1000,6000,'high')]:
    l=lev(lo,hi); m=np.median(l)
    print(f"{name:10s} median {m:.1f} dB, p10 {np.percentile(l,10):.1f} p90 {np.percentile(l,90):.1f}; within 3dB of median {np.mean(abs(l-m)<3)*100:.0f}% of seconds")
    print('   per 5s:', ' '.join(f"{v:.0f}" for v in l[::5]))
