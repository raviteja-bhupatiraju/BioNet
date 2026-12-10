import sys; sys.path.insert(0,'.')
from gen56 import *
# lesson 14: dendrite 401 comps, inj 100 pA center, CN dt 0.025, 150 ms
for a in (2.0, 4.0):
    n=401; m=line(n,25.0,a,bcs=[(0,1,0.0),(n-1,1,0.0)]); Iv=np.zeros(n); Iv[200]=100.0
    t,tr=run_passive(m,0.5,0.025,6000,lambda t: Iv, record=[200,240])
    print("dend a",a,"V0",tr[-1,0],"ratio1mm",tr[-1,1]/tr[-1,0], "at 100ms", tr[4000,1]/tr[4000,0])
# axon radius 2: speed
for a in (1.0, 2.0, 1.5):
    n=101; m=Model([40.0]*n,[a]*n,chain(n),100.0,gna=[120]*n,gk=[36]*n,gl=[0.3]*n,bcs=[(0,3,0.0),(n-1,3,0.0)],V0=[-65.0]*n,active=True)
    t,tr=run_passive(m,0.5,0.02,400)
    print("axon a",a,"vel",1/(crossing(t,tr[:,37],0)-crossing(t,tr[:,12],0)),"count50",ncross(tr[1:,50],0))
