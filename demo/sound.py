import math, random, wave, array
random.seed(101)
rate=48000
for name in ['crash','plop','sleep','score','rewind','city','pulse']:
    snd=[0.]*(rate*(12 if name=='score' else 7 if name in ('city','pulse') else 2))
    def note(at,f,d,vol,sweep=0,noise=0):
        for i in range(round(rate*d)):
            t=i/rate
            v=math.sin(math.tau*(f*t+sweep*t*t/2)) + noise*random.uniform(-1,1)
            idx=i+round(rate*at)
            if idx<len(snd):snd[idx]+=v*vol*min(1,i/80)*math.exp(-t/d*5)*min(1,(rate*d-i)/60)
    if name=='crash':
        note(.01,150,.26,.43,-270,.6)
        for i in range(36):
            note(random.expovariate(6),random.choice([620,1040,2034,2882,3560,4255])+random.random()*40,.48,.102,35,.03)
    if name=='plop':note(.012,747,.33,.4,-1760)
    if name=='sleep':
        note(.015,299,.61,.22,-178,.1)
        note(.55,590,.48,.13,370)
    if name=='rewind':note(.01,1360,.8,.15,-1640,.15)
    if name=='score':
        for i,n in enumerate([0,7,12,15,10,7,3,10,14,17,15,12,7,3,-2,5,0,7,12,15,19,22,19,17,15,14,12,10,7,5,0]):
            f=196*2**(n/12)
            note(i*.31,f,.63,.22);note(i*.31,2*f,.19,.045)
            if i%2==0:note(i*.31,98 if i%8<4 else 116.54,.65,.28)
    if name=='city':
        # A filtered wash of street noise with three passing cars.
        slow=fast=0.
        for i in range(len(snd)):
            t=i/rate
            white=random.uniform(-1,1)
            slow+=.008*(white-slow)
            fast+=.14*(white-fast)
            envelope=.055+sum(.19*math.exp(-((t-at)/.48)**2) for at in (1.2,3.3,5.9))
            snd[i]=(fast-slow)*envelope
    if name=='pulse':
        for i in range(12):
            beat=.22+i*.62
            note(beat,104,.46,.26,-112,.04)
            note(beat+.155,190,.13,.065,-160,.23)
            if i%2:note(beat+.31,148,.23,.14,-143,.08)
    with wave.open(name+'.wav','wb') as w:
        w.setparams((1,2,rate,0,'NONE','NONE'))
        w.writeframes(array.array('h',(round(30000*max(-1,min(1,v))) for v in snd)))
