"""Command traces for typed loans, cancellation, retry and malformed replies."""
import struct

def traces():
    def start(mode=1,n=2,k=2,prev=0,credit=128,mark=1,lo=0,hi=1,contained=1,eq=1,axis=0,serial=1,cp=1):
        slots=[v for i in range(k) for v in (11*i,10 if eq or i==0 else 8)]
        return [mode,n,axis,k,1,0,0,0,1,serial,prev,prev,contained,cp,mark,lo,hi,credit,
                1,1,7,1,8,0,0,21,15,eq,*slots]
    def pick(lane=0,depth=0,outer=9,dirty=0,credit=128,tag=0,line=0):
        return [tag,line,0,0,lane,1,depth,outer,11*lane,depth,dirty,1,1,credit]
    def child(x=0,y=0,h=9,contained=1,proof=1):
        return [h,x,y,y,contained,proof,h,1,7,1,8,0,0,10,h]
    cold=[(0,start(),2,{29:10,40:2}),(2,[],9,{31:0}),(9,[],10),(10,pick(),11,{32:0,33:1,34:0}),
          (11,child(),12,{8:1,9:1,14:1,15:1,17:7,19:8,39:22,48:9}),(12,[],10,{4:1}),(10,pick(),11,{32:1,34:0}),
          (11,child(11,0,8,0,2),12,{14:0,15:0,22:21,23:9,48:9,49:8,8:0,9:3}),(12,[],14)]
    tail=[2,0,3,9,8]
    append=[(0,start(2,3,prev=2,lo=2,hi=3),2,{29:7,40:1}),(2,[],4),(4,[],5),(5,tail,10,{4:2}),
            (10,pick(),11,{32:1,34:9}),(11,child(11,9,7,0)[:13]+[4,7],12,{14:0,17:7,19:17,22:21,23:16,49:16}),(12,[],14)]
    patch=[(0,start(3,prev=2),2),(2,[],4),(4,[],6),(6,[0,0,0,0,0],9),(9,[],10),(10,pick(),11),
           (11,child(h=14),12,{28:1,39:15,48:14}),(12,[],10),(10,pick(lane=0),12,{32:1,37:11,39:3}),
           (12,[],13),(13,[3,12,1,6,1,9],14,{19:12,29:5,40:1})]
    restart=[(0,start(3,prev=2,lo=1,hi=2),2),(2,[],4),(4,[],6),(6,[0,0,0,0,0],7),
             (7,[0,1,0,9,1,0],10,{8:0,9:1,48:9}),(10,pick(lane=1),11),(11,child(11,0,12,0),15)]
    scan=[(0,start(3,prev=2,mark=0),3),(3,[0,1,1],3),(3,[0,1,1],2,{5:2,29:2}),(2,[],4),(4,[],5),(5,tail,14)]
    equal=[(0,start(3,33,prev=33,lo=31,hi=32,cp=2),2),(2,[],4),(4,[],6),(6,[0,0,3,9,8],7)]
    # 31 unchanged explicit items bring us to the final dirty item.
    equal+=[(7,[0,1,0,9,1,0],7)]*30+[(7,[0,1,0,9,1,0],10),(10,pick(),11,{32:1,34:9}),
        (11,child(11,9,4),12),(12,[],8,{31:1})]
    retry=[(0,start(1,0),2),(2,[],14,{29:4})]
    sequences=[
        cold,append,patch,restart+retry,scan,
        equal+[(8,[32,0,3,9,13],16),(16,[33,1,3,16,13],14,{8:1,48:16,19:8,29:5})],
        equal+[(8,[32,0,3,9,14],9)],equal+[(8,[32,1,3,9,13],9)],
        equal+[(8,[32,0,1,9,13],9)],
        [(0,start(3,prev=2,eq=0),2)]+patch[1:8]+[(10,pick(lane=0),11)],
        patch[:5]+[(10,pick(credit=3),1)]+retry,
        [(0,start(2,3,prev=2,mark=0),3),(3,[1,1,1],0)]+retry,
        [(0,start(3,prev=2,mark=0),3),(3,[0,0,1],3),(3,[0,1,0],2,{5:0,6:2})],
        [(0,start(1,credit=9),1)]+retry,
        [(0,start(3,prev=2,credit=6),1)],[(0,start(3,prev=2,contained=0),0)],
        [(0,start(3,prev=2,cp=0),0)],[(0,start(3,prev=2,serial=0),0)],
        [(0,start(2,35,prev=2,lo=2),0)],[(0,start(2,3,prev=2,lo=1),0)],
        [(0,start(1,1,axis=1),2),(2,[],10),(10,pick(),11),(11,child(),12,{14:0,39:20}),(12,[],14)],
        [(0,start(1,1,64),2),(2,[],9),(9,[],10),(10,pick(tag=1,line=64),11,{32:63}),
         (11,child(),12,{9:-(1<<63),111:9}),(12,[],14)],
        [(0,start(1,1),2),(11,child(),0)]+retry,
        [(0,start(1,1),2),(2,[],9),(9,[],10),(10,[0],0)],
        [(0,start(2,3,prev=2,lo=2),2),(2,[],4),(4,[],5),(5,[0],0)],
        [(0,start(3,prev=2),2),(2,[],4),(4,[],6),(6,[1,0,0,0,0],0)],
        restart[:4]+[(7,[0,0,0,9,1,0],0)],restart[:4]+[(7,[0,1,0,9,0,0],10,{8:1})],
        patch[:5]+[(10,pick(lane=2),0)],patch[:5]+[(10,pick(),11),(11,[],0)],
        cold[:6]+[(10,pick(tag=1,line=1),11,{32:0,34:10})],
    ]
    for case in sequences:
        words=[]
        for op,reply,expected,*checks in case:
            checks=checks[0] if checks else {}
            words.extend([op,len(reply),expected,len(checks),*reply])
            for index,value in checks.items(): words.extend([index,value])
        yield b''.join(struct.pack('<Q',n%(1<<64)) for n in words).hex()
