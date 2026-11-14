import math, random, wave, array
random.seed(101)
rate=48000
for name in ['crash','plop','sleep','score','rewind']:
    snd=[0.]*(rate*(12 if name=='score' else 2))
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
