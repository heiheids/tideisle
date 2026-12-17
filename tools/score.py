"""潮生岛原创配乐。python + numpy + soundfile，运行后重建九首 Ogg 及曲长表。"""
from pathlib import Path
import sys
import numpy as np
import soundfile as sf
rate=44100
out=Path(__file__).resolve().parents[1]/'assets'/'score'
out.mkdir(exist_ok=True)
# 曲名、速度、主音、八小节和声级数、主旋律音阶级数（负数表示休止）
songs=[
 ('潮痕',78,60,[0,4,5,2,3,0,1,4],[2,4,7,-1,6,4,2,1,0,-1,2,4,5,4,-1,2]),
 # 与《潮痕》共用钟琴、柔弦及中段的簧管。8 小节的呼应乐句，-1 留出呼吸。
 ('浅湾拾贝',82,62,[0,2,3,4,5,2,3,0],[
     4,-1,5,7,7,-1,4,-1, 2,-1,4,-1,6,4,-1,2,
     3,-1,5,7,8,-1,7,5, 6,-1,4,-1,1,-1,-1,-1,
     2,4,5,-1,7,-1,5,-1, 4,-1,2,-1,6,4,2,-1,
     3,-1,5,-1,7,5,3,-1, 2,-1,1,2,0,-1,-1,-1]),
 ('晚帆',74,57,[5,3,0,4,1,3,4,0],[
     7,-1,-1,5,4,-1,2,-1, 3,-1,5,-1,7,8,7,-1,
     4,-1,2,-1,0,-1,2,4, 1,-1,-1,4,6,-1,4,-1,
     5,-1,3,-1,1,3,5,-1, 7,-1,8,7,5,-1,3,-1,
     4,-1,6,-1,8,6,4,1, 2,-1,4,-1,0,-1,-1,-1]),
 ('逐浪',121,62,[0,0,5,6,0,2,3,4],[0,4,0,7,6,-1,4,3,2,3,4,0,5,4,3,-1]),
 ('林中追猎',134,57,[0,3,6,2,5,3,4,4],[4,2,0,2,4,7,6,4,3,-1,0,3,2,1,-1,4]),
 ('急流',116,64,[0,6,5,4,3,5,6,0],[7,4,-1,3,2,4,5,6,7,9,7,6,4,-1,1,2]),
 ('石庭震颤',144,60,[0,1,0,5,3,1,4,0],[0,0,1,0,4,3,1,-1,7,7,8,7,5,4,3,1]),
 ('焚星',156,59,[0,5,3,1,0,6,4,4],[4,7,8,7,4,5,4,1,0,3,4,5,8,7,4,3]),
 ('永夜之冠',128,62,[0,3,1,0,5,1,6,0],[7,-1,4,7,8,10,8,7,6,4,3,1,0,1,4,7])]
lengths=[]
for k,(name,bpm,key,roots,motif) in enumerate(songs):
    mood=k//3
    # --leisure 只重建新曲，其余文件和实际时长保持原样。
    if '--leisure' in sys.argv and k not in (1,2):
        lengths.append(round(sf.info(out/f'{k}.ogg').duration,3))
        continue
    rng=np.random.default_rng(410+k)
    beat=60/bpm
    bars=24 if not mood else 32
    scale=([0,2,4,5,7,9,11],[0,2,3,5,7,8,10],[0,1,3,5,7,8,10])[mood]
    mix=np.zeros(round(rate*(bars*4*beat+1.7)))
    def note(at,deg,beats,gain,voice):
        start=round(at*beat*rate)
        t=np.arange(min(int(rate*beats*beat),len(mix)-start))/rate
        f=440*2**((key+scale[deg%7]+12*(deg//7)-69)/12)
        x=2*np.pi*f*t
        a=t/(beats*beat)
        if voice=='pad':
            v=(np.sin(x)+np.sin(x*1.003)+.28*np.sin(2*x))*.48*np.sin(a*np.pi)**1.3
        elif voice=='kick':
            v=np.sin(2*np.pi*(53*t+2.3*(1-np.exp(-45*t))))*np.exp(-12*t)
        elif voice=='drum':
            v=(rng.normal(size=t.size)*.38+np.sin(2*np.pi*187*t)*.65)*np.exp(-23*t)
        elif voice=='hat':
            v=np.diff(rng.normal(size=t.size+1))*.35*np.exp(-58*t)
        elif voice=='horn':
            v=(np.sin(x)+.44*np.sin(2*x)+.23*np.sin(3*x)+.13*np.sin(4*x))*np.sin(np.pi*a)**.45
        elif voice=='reed':
            v=(np.sin(x+.12*np.sin(33*t))+.19*np.sin(x*3))*np.sin(np.pi*a)**.55
        else:
            v=(np.sin(x)+.31*np.sin(2.003*x)+.12*np.sin(3*x))*np.exp(-4*a)
        mix[start:start+len(t)]+=v*gain*np.minimum(1,t*200)*np.minimum(1,(1-a)*30)
    for bar in range(bars):
        root=roots[bar%8]
        part=bar//8
        at=4*bar
        for third in (0,2,4):
            note(at,root+third-7,4.25,.115,'pad')
        for i in range(8):
            pos=at+i/2
            if i%4==0 or (mood and i in (3,5,7)):
                note(pos,root-14+(4 if i==5 else 0),1.8 if not mood else .85,.24,'bass')
            if part!=1 or i%2==0:
                note(pos,root+([0,4,2,4,7,4,2,4][i])-7,1.6,.095,'bell')
            degree=motif[(bar*8+i+4*(part%2))%16]
            if k in (1,2):
                # 中段从低声部应答，末段高八度再现，最后一小节落回主音。
                degree=motif[(bar%8)*8+i]
                if degree>=0 and (part!=1 or i%2==0):
                    pitch=degree+(-2 if part==1 else 7 if part==2 and bar<23 else 0)
                    note(pos,pitch,1.6 if i%2==0 else .86,.144 if i%2==0 else .093,'reed' if part==1 else 'bell')
            elif degree>=0 and (i%2==0 or mood or bar%4==3):
                pitch=degree+(2 if bar%8 in (2,3) else 0)+(7 if part==2 else 0)
                note(pos,pitch,1.6 if not mood else .78,.144,('bell','reed','horn')[mood] if part!=1 else 'reed')
            if mood:
                if i in (0,4,6) or (mood==2 and i in (3,7)):note(pos,0,.85,.42,'kick')
                if i in (2,6) or bar%8==7 and i>3:note(pos,0,.55,.23,'drum')
                note(pos,0,.24,.046 if i%2 else .027,'hat')
                if mood==2 and i%4==0:note(pos,root-7,1.6,.17,'horn')

    dry=mix.copy()
    for dt,amp in ((.157,.13),(.277,.085),(.414,.056)):
        n=int(dt*rate)
        mix[n:]+=amp*dry[:-n]
    mix[-rate*2:]*=np.linspace(1,0,rate*2)
    mix=.79*np.tanh(mix*1.35)
    target=out/f'{k}.ogg'
    with sf.SoundFile(target,'w',rate,1,format='OGG',subtype='VORBIS') as file:
        for start in range(0,len(mix),4096):file.write(mix[start:start+4096])
    audio,sr=sf.read(target)
    assert sr==rate and np.max(np.abs(audio))<1 and np.std(audio)>.05
    lengths.append(round(len(audio)/rate,3))
    print(k,name,lengths[-1],round(np.std(audio),3),flush=True)
(out/'lengths.in').write_text(str(lengths))

