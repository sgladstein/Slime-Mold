import sys, numpy as np, wave
from scipy.signal import lfilter, bilinear, stft
def load(p):
    w=wave.open(p); sr=w.getframerate(); ch=w.getnchannels(); sw=w.getsampwidth(); n=w.getnframes()
    b=w.readframes(n)
    if sw==2: x=np.frombuffer(b,np.int16).astype(np.float32)/32768
    elif sw==4:
        try: x=np.frombuffer(b,np.float32).copy()
        except: x=np.frombuffer(b,np.int32).astype(np.float32)/2**31
    x=x.reshape(-1,ch); return x,sr
def kw(x,sr):
    # BS.1770 K-weighting at 48k coefficients generalized
    import math
    f0=1681.974450955533;G=3.999843853973347;Q=0.7071752369554196
    K=math.tan(math.pi*f0/sr);Vh=10**(G/20);Vb=Vh**0.4996667741545416
    a0=1+K/Q+K*K;b=[(Vh+Vb*K/Q+K*K)/a0,2*(K*K-Vh)/a0,(Vh-Vb*K/Q+K*K)/a0];a=[1,2*(K*K-1)/a0,(1-K/Q+K*K)/a0]
    y=lfilter(b,a,x,axis=0)
    f0=38.13547087602444;Q=0.5003270373238773;K=math.tan(math.pi*f0/sr)
    a=[1,2*(K*K-1)/(1+K/Q+K*K),(1-K/Q+K*K)/(1+K/Q+K*K)];b=[1,-2,1]
    return lfilter(b,a,y,axis=0)
def lufs_blocks(x,sr,win=0.4,hop=0.1):
    y=kw(x,sr); N=int(win*sr); H=int(hop*sr); out=[]
    for i in range(0,len(y)-N,H):
        ms=(y[i:i+N]**2).mean(axis=0).sum(); out.append(-0.691+10*np.log10(ms+1e-12))
    return np.array(out)
def integrated(bl):
    b=bl[bl>-70]; 
    if len(b)==0: return -99
    m=-0.691+10*np.log10(np.mean(10**((b+0.691)/10)))
    b=b[b>m-10]; return -0.691+10*np.log10(np.mean(10**((b+0.691)/10)))
x,sr=load(sys.argv[1]); t0=float(sys.argv[2]) if len(sys.argv)>2 else 0
x=x[int(t0*sr):]
m=x.mean(axis=1)
pk=np.abs(x).max(); rms=np.sqrt((x**2).mean())
bl=lufs_blocks(x,sr); I=integrated(bl)
st=lufs_blocks(x,sr,3.0,1.0); stv=st[st>-70]
lra=(np.percentile(stv,95)-np.percentile(stv,10)) if len(stv)>3 else 0
f,t,Z=stft(m,sr,nperseg=2048,noverlap=1024); P=np.abs(Z)**2; tot=P.sum()
def band(a,b): return P[(f>=a)&(f<b)].sum()/tot*100
cent=(f[:,None]*P).sum(0)/(P.sum(0)+1e-12)
hot=(np.abs(x)>0.9).mean()*100; over6=(np.abs(x)>0.6).mean()*100
# limiter-knee windows: fraction of 100ms windows whose peak > 0.6
W=int(0.1*sr); nwin=len(x)//W; pw=np.abs(x[:nwin*W]).reshape(nwin,W,-1).max(axis=(1,2))
# onsets: spectral flux peaks
flux=np.maximum(np.diff(np.log(P+1e-10),axis=1),0).sum(0); thr=np.median(flux)+2*flux.std()
ons=((flux[1:-1]>thr)&(flux[1:-1]>flux[:-2])&(flux[1:-1]>=flux[2:])).sum()
dur=len(x)/sr
corr=np.corrcoef(x[:,0],x[:,1])[0,1] if x.shape[1]>1 else 1
print(f"dur={dur:.0f}s LUFS_I={I:.1f} LRA={lra:.1f} peak={20*np.log10(pk+1e-9):.1f}dBFS rms={20*np.log10(rms+1e-9):.1f} crest={20*np.log10(pk/rms):.1f}dB")
print(f"  >0.6(knee)={over6:.2f}% samples, windows100ms_in_knee={(pw>0.6).mean()*100:.0f}% >0.9={hot:.3f}%")
print(f"  bands%: <60 {band(0,60):.0f} | 60-250 {band(60,250):.0f} | 250-1k {band(250,1000):.0f} | 1-4k {band(1000,4000):.0f} | 4-8k {band(4000,8000):.1f} | >8k {band(8000,1e6):.1f}  centroid_med={np.median(cent):.0f}Hz")
print(f"  onsets/s={ons/dur:.1f} LR_corr={corr:.2f}  shortterm LUFS p10/p50/p95={np.percentile(stv,10):.1f}/{np.percentile(stv,50):.1f}/{np.percentile(stv,95):.1f}")
