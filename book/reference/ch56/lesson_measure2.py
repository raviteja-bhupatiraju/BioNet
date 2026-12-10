import sys; sys.path.insert(0,'.')
from gen56 import *
dt=0.025
# big compartment, dt 0.025, 8 ms
for Lbig in (200.0, 40.0):
    Lb=[40.0]*24+[Lbig]+[40.0]*75; nb=len(Lb)
    mb=Model(Lb,[1.0]*nb,chain(nb),100.0,gna=[120]*nb,gk=[36]*nb,gl=[0.3]*nb,bcs=[(0,3,0.0),(nb-1,3,0.0)],V0=[-65.0]*nb,active=True)
    t,tb=run_passive(mb,0.5,dt,320)
    print("big",Lbig,"peak24",tb[:,24].max(),"peak73",tb[:,73].max(),"tc24",crossing(t,tb[:,24],0),"tc73",crossing(t,tb[:,73],0), "maxdiff", np.abs(tb[:,24]-tb[:,73]).max())
# myelin with dead node (node index k)
Ls,kinds=myelin_layout(); n=len(Ls)
sc=lambda k,u,m_,nd:{"u":u,"m":m_,"n":nd}[k]
nodes=[i for i,k in enumerate(kinds) if k=="n"]
for dead in (None, 2, "cm"):
    gna=[120*sc(k,2,0,10) for k in kinds]; gk=[36*sc(k,2,0,10) for k in kinds]; cm=[sc(k,1,0.005,1) for k in kinds]; gl=[0.3*sc(k,2,0.005,10) for k in kinds]
    if dead==2: gna[nodes[2]]=0; gk[nodes[2]]=0
    if dead=="cm":
        for j in range(nodes[2]+1,nodes[3]): cm[j]=1.0; gl[j]=0.3
    m=Model(Ls,[2.0]*n,chain(n),100.0,cm=cm,gna=gna,gk=gk,gl=gl,bcs=[(0,3,0.0)],V0=[-65.0]*n,active=True)
    t,tr=run_passive(m,0.5,dt,320)
    pos=np.cumsum(Ls)-np.array(Ls)/2
    tc=[crossing(t,tr[:,j],0) for j in range(n)]
    print("myelin",dead,"end count",ncross(tr[1:,n-1],0),"t last node",tc[nodes[-1]],"t node0",tc[nodes[0]], "vel", (pos[nodes[-1]]-pos[nodes[0]])/1000/(tc[nodes[-1]]-tc[nodes[0]]), "vun",(pos[30]-pos[10])/1000/(tc[30]-tc[10]))
# tree inj move
for site in (60,140):
    m=tree_model(1); t,tr=run_passive(m,0.5,dt,400,lambda tt: tree_I(tt,site))
    print("tree site",site,"max20",tr[:,20].max(),"max60",tr[:,60].max(),"max140",tr[:,140].max(), "v39/v80 at 10", tr[400,39]/tr[400,80])
# neuron: soma 0, dendA 1..40, dendB 41..80, axon 81..180
nd,na=40,100; N=1+2*nd+na
nb=[[] for _ in range(N)]
def lk(a,b): nb[a].append(b); nb[b].append(a)
for s0 in (1,41):
    lk(0,s0)
    for i in range(nd-1): lk(s0+i,s0+i+1)
lk(0,81)
for i in range(na-1): lk(81+i,82+i)
L=[20.0]+[25.0]*80+[40.0]*100; A=[10.0]+[1.0]*180
gna=[120]+[0]*80+[120]*100; gk=[36]+[0]*80+[36]*100
for amp in (2000,1000,500,300,200,100):
    m=Model(L,A,nb,100.0,gna=gna,gk=gk,gl=[0.3]*N,V0=[-65.0]*N,active=True)
    I=lambda tt:(np.where(np.arange(N)==0, amp if 1.0<=tt<3.0 else 0.0,0.0))
    t,tr=run_passive(m,0.5,dt,600,I)
    print("neuron amp",amp,"soma",ncross(tr[1:,0],0),"term",ncross(tr[1:,180],0),"tsoma",crossing(t,tr[:,0],0),"tterm",crossing(t,tr[:,180],0),"tipmax",tr[:,40].max(), "vel",2.0/(crossing(t,tr[:,81+75],0)-crossing(t,tr[:,81+25],0)))
