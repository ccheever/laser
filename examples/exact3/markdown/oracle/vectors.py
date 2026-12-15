from check import D, cases
import struct,sys,os
def packed(row):
    data=row[5:]
    return struct.pack('<9I',*row[:4],*map(len,data))+b''.join(data)
def capacity(row):
    return 8192+len(row[5])*128+64*sum(map(len,row[6:9]))
def test(f,n,buf,size):
    lit=''.join('\\x%02x'%x for x in buf)
    f.write(f'\npub fn test_md_vectors_{n}() -> u32:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u32,{size}]=fixed_new()\n\treturn md_replay(data: b"{lit}", edit w: w.as_mut_slice())\n')
if __name__=='__main__':
    count=0
    words=0
    names=set()
    batches=0
    pilot=0
    buf=b''
    size=0
    with open(D/'vectors.bin','wb') as v,open(D/'vectors.lsrk','w') as f:
        for row in cases():
            if len(sys.argv)>1 and str(row[0]) not in sys.argv[1:]:continue
            if os.getenv('NOATOMS') and (row[7] or row[8]): continue
            data=packed(row)
            count+=1
            v.write(data)
            words=max(words,capacity(row))
            if capacity(row)>1048576:continue
            if not os.getenv("FULL_PILOT"):
                key=(row[4],row[0])
                if key in names or row[4]==b'documents' or len(row[5])>350:continue
                names.add(key)
            if buf and len(buf)+len(data)>8192:
                test(f,batches,buf,size)
                batches+=1
                buf=b''
                size=0
            buf+=data
            size=max(size,capacity(row))
            pilot+=1
            if os.environ.get('LIMIT') and pilot>=int(os.environ['LIMIT']):break
        if buf:test(f,batches,buf,size)
    (D/"sizes").write_text(f"{words} {count} {pilot}")
    print(count,'vectors',pilot,'in',batches+bool(buf),'Pilot batches')
