from pathlib import Path
import sys,struct
root=Path(sys.argv[1])
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def shard(name,func,data):
    print(f'pub fn test_space_{name}() -> u32:\n\tfacets no_gc\n\treturn game_space_{func}(data: {literal(data)})')
if sys.argv[2]=="graph":
    shard("overlap","check_graph",(root/"capture-graph").read_bytes())
    sys.exit()
if sys.argv[2]=='boxes':
    data=next(root.glob('bounds-*')).read_bytes()+next(root.glob('answers-a_box*')).read_bytes()
    assert len(data)==6000*140
    for i in range(0,6000,250):
        shard('box_'+str(i),'placements',data[140*i:140*(i+250)])
    sys.exit()
for prefix,n in [('answers-every',10000),('candidates-candidates',1440),('candidates-a_caller',200),('batch',1200),('layers-a_refresh',3),('layers-each',20),('edges-nearest_zero_maximum',48),('edges-nearest_zero_k',48),('edges-nearest_replacements',8),('extremes-every',3616)]:
    data=next(root.glob(prefix+'*')).read_bytes()
    at=total=world=0
    while at<len(data):
        start=at
        tag,rows=struct.unpack_from('<II',data,at)
        assert tag==0xffffffff
        at+=8+36*rows
        header=data[start:at]
        parts=[]
        while at<len(data):
            kind=struct.unpack_from('<I',data,at)[0]
            if kind==0xffffffff:break
            count=struct.unpack_from('<I',data,at+52)[0]
            begin=at
            at+=56+count*[8,8,12,36,36,8,8][kind]
            parts.append(data[begin:at])
            total+=1
        size='2.0'
        if prefix.startswith('edges'): size='1.0' if world<2 else '1.0e-30'
        if prefix.startswith('extremes'): size=['1.0e-30','2.0','1.0e20'][(world//4 if world<4 else (1 if world<6 else 2)) if world<8 else (world-8)//4]
        name=prefix.replace('-','_')+str(world)
        width=50 if prefix=='candidates-a_caller' else 300
        for j in range(0,len(parts),width):
            payload=header+b''.join(parts[j:j+width])
            label=name if j==0 else name+'_'+str(j)
            print(f'pub fn test_space_{label}() -> u32:\n\tfacets no_gc\n\treturn game_space_replay(data: {literal(payload)}, size: {size})')
        world+=1
    assert total==n and at==len(data)
