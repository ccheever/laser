from pathlib import Path
import sys,struct
root=Path(sys.argv[1])
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def shard(name,func,data):
    print(f'pub fn test_space_{name}() -> u32:\n\tfacets no_gc\n\treturn game_space_{func}(data: {literal(data)})')
if sys.argv[2]=='boxes':
    data=next(root.glob('bounds-*')).read_bytes()
    assert len(data)==4000*140
    for i in range(0,4000,250):
        shard('box_'+str(i),'placements',data[140*i:140*(i+250)])
    sys.exit()
for prefix,n in [('answers',10000),('candidates',1440)]:
    data=next(root.glob(prefix+'-*')).read_bytes()
    at=total=world=0
    while at<len(data):
        start=at
        tag,rows=struct.unpack_from('<II',data,at)
        assert tag==0xffffffff
        at+=8+36*rows
        while at<len(data):
            kind=struct.unpack_from('<I',data,at)[0]
            if kind==0xffffffff:break
            count=struct.unpack_from('<I',data,at+52)[0]
            at+=56+count*[8,8,12,36,36,8,8][kind]
            total+=1
        shard(prefix+str(world),'replay',data[start:at])
        world+=1
    assert total==n and at==len(data)
