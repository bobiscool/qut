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
