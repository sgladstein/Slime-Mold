import numpy as np, wave, struct, subprocess
SR=48000
def readwav(p):
    # float32 or int16 via ffmpeg to f32
    out=subprocess.run(["ffmpeg","-loglevel","error","-i",p,"-f","f32le","-ac","2","-ar","48000","-"],capture_output=True).stdout
    return np.frombuffer(out,dtype=np.float32).reshape(-1,2).copy()
def writewav(p,x):
    x=np.clip(x,-1,1); d=(x*32767).astype(np.int16)
    w=wave.open(p,'wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes(d.tobytes()); w.close()
def biquad(x,b,a):
    from math import isfinite
    y=np.zeros_like(x); z1=0.0; z2=0.0
    b0,b1,b2=b; a1,a2=a[1],a[2]
    xs=x.tolist(); ys=[0.0]*len(xs)
    for i,v in enumerate(xs):
        o=b0*v+z1; z1=b1*v-a1*o+z2; z2=b2*v-a2*o; ys[i]=o
    return np.array(ys)
KB1=([1.53512485958697,-2.69169618940638,1.19839281085285],[1,-1.69065929318241,0.73248077421585])
KB2=([1.0,-2.0,1.0],[1,-1.99004745483398,0.99007225036621])
def lufs(x):
    m=x.mean(1)  # mono-ish approximation summing channels
    tot=0
    for c in range(2):
        y=biquad(biquad(x[:,c].astype(np.float64),*KB1),*KB2); tot+=np.mean(y*y)
    return -0.691+10*np.log10(tot+1e-12)
def env_db(x,hop=240):
    m=np.abs(x).max(1); n=len(m)//hop
    e=m[:n*hop].reshape(n,hop).max(1); return 20*np.log10(e+1e-9)
def bands(x):
    X=np.abs(np.fft.rfft(x.mean(1)))**2; f=np.fft.rfftfreq(len(x),1/SR); T=X.sum()+1e-12
    return {"lo":X[f<300].sum()/T,"hi":X[f>4000].sum()/T,"cent":(f*X).sum()/T}
