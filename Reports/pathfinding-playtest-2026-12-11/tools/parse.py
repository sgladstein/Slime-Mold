import re,sys,glob,os,math,collections
D="/mnt/user-data/uploads/Slime Mold/play-logs/sent/"
def kv(line):
    return dict(re.findall(r'(\w+)=(\S+)',line))
def load(f):
    near=collections.defaultdict(dict); cmds=[]; head={}
    for l in open(f):
        if l.startswith('near '):
            d=kv(l); t=int(d['t']); q=int(d['q'])
            x,y=map(float,d['at'].split(','))
            sx,sy=map(float,d['steer'].split(','))
            dest=None if d['dest']=='none' else tuple(map(float,d['dest'].split(',')))
            near[q][t]=dict(x=x,y=y,n=int(d['n']),order=d['order'],steer=(sx,sy),dest=dest,hp=float(d['hp']),g=d.get('g'))
        elif l.startswith('cmd '):
            p=l.split(); cmds.append((float(p[1][2:]),p[2],p[3:]))
        elif l.startswith('log '):
            head=kv(l)
        elif l.startswith('map larder'):
            head['size']=kv(l)['size']; head['scale']=kv(l)['scale']
    return head,near,cmds
