"""Small independent command traces for the same state as the stock cases."""
import struct

def traces():
    def init(n,axis=0,query=0,repeat=0):
        return [axis,query,1,2,0,0,0,0,0,0,0,0,0,0,2147483647,0,0,0,0,0,0,0,repeat,n]
    def item(node,order=0,pos=0,display=2,span=1):
        return [node,display,pos,order,2,span,0,0]
    def reply(h,proof=1,empty=1):
        return [0,0,10,h,10,h,0,0,0,0,0,0,0,0,0,0,-1,proof,empty]
    two=[21,1,0,1,1,0,0,0,0,10,11,10]
    walk=[1]+item(1)+item(2)+item(3)
    start=[(0,[],1),(1,init(2),0),(0,[],3),(3,walk,9),(11,two,256)]
    waterfall=start+[
        (0,[],261,[1,0,10,0,1,0]),(12,[],256,[0,0,2,0,0,0,10,0,11,10]),
        (5,reply(9),256,[0,0,0,1,0,9]),(0,[],261,[2,11,10,0,0,1]),
        (5,reply(8),256,[0,0,1,1,0,8]),(0,[],261,[3,11,10,10,0,2]),
        (5,reply(7),256,[0,10,1,1,10,7]),(0,[],256),
        (0,[],264,[21,17,0,0,21,17,1,1,9,17,1,1,1,2,0,0]),
        (12,[],256,[0,3,2,0,9,0,10,17,11,10])]
    unproved=start+[(0,[],261),(5,reply(9,2,0),0),(0,[],5),(5,reply(6),0),
        (0,[],5),(5,reply(2),0),(0,[],0),(0,[],8,[21,10,0,0,21,10,2,1,9,10])]
    # Two tracks. Min 8 with gap 1 gives 4+3. Max 13 adds 3+2.
    sizing=[(0,[],1),(1,init(2,query=1,repeat=1),0),(0,[],2),(2,[-1],0),(0,[],2),(2,[2],0),
        (0,[],3),(3,[0]+item(8,4,display=1)+item(7,1),0),(0,[],3),(3,[1]+item(5,-1,span=2),9),
        (9,[],0),(0,[],4,[5]),(4,[6,11,0,1,0,1],0),(0,[],4,[7]),(4,[0,0,0,0,0,0],0),
        (0,[],10,[2,1]),(10,[1,0,0,0,3,0,0,0],0,[4,1,7,3,1,5]),(11,[13,*two[1:]],0),(0,[],7,[8,13])]
    absolute=[(0,[],1),(1,init(2,axis=1),0),(0,[],3),(3,[1]+item(11,pos=2)+item(12),9),
        (11,two,0),(0,[],5,[12,0,10,0,0,0]),(5,reply(9),0,[0,0,0,1,0,10]),(0,[],0),
        (0,[],6,[11,10,21]),(6,[0,0,6,7,8,9],0,[8,9]),(0,[],0),(0,[],8,[10,21,0,0,14,21])]
    bad=[(0,[],1),(1,init(4097),13)]
    stale=[(0,[],1),(1,init(1),0),(0,[],3),(3,[1]+item(4),9),(9,[],0),(0,[],4),(0,[],14)]
    for seq in [waterfall,unproved,sizing,absolute,bad,stale]:
        words=[]
        for op,v,expected,*out in seq:
            answer=out[0] if out else []
            words.extend([op,len(v),expected,len(answer),*v,*answer])
        yield b''.join(struct.pack('<Q',n%(1<<64)) for n in words).hex()
