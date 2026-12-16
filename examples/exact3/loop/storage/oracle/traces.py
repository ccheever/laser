"""Effects which the filesystem fixtures cannot force portably."""
import struct

def word(n):
    return struct.pack('<Q',n).decode('latin1')

def traces():
    lock=[(10,0,0,6),11,12]
    yield 'lock',1,'/x',lock,0,1,'/x\n/g\n'
    yield 'root',1,'/y',[(10,0,0,6)],14,0,'/x\n/g\n'
    yield 'busy',1,'/x',lock[:2]+[(12,7),13]*20+[99],13,0,'/x\n/g\n'
    yield 'lock_error',1,'/x',lock[:2]+[(12,6),99],12,0,'/x\n/g\n'
    yield 'target_missing',3,word(10),[(30,1),31,(33,0,5,2),99],0,0,''
    yield 'short',3,word(11),[30,(32,1),(33,0,5,2),99],31,0,''
    yield 'hourly',3,word(11),[30,32,(33,0,6,2),99,99],0,0,''
    yield 'space_error',3,word(0),[30,(32,2),99],30,0,''
    yield 'storage_missing',2,word(0)*3,[40,(41,1),99],0,0,''
    yield 'mount',2,word(0)*3,[40,(41,4),99],41,0,''
    yield 'open',2,word(0)*3,[40,41,42],0,1,''
    yield 'empty',2,word(1)+word(2)+word(0),[],0,0,''
    yield 'scan',2,word(3)+word(0)*2,[44,99],0,0,''
    name='1'*64+'\0'
    walk=word(2)+word(0)*2
    scan=[43,(44,0,0,65),(45,0,1,9)]
    yield 'protect',2,walk+'/p\0',scan+[(60,0,0,2),(61,0,1,2),(61,0,1,9),99],46,0,name+'/p'
    yield 'link',2,walk+'/p\0',scan+[(60,0,0,2),(61,0,1,2),(61,0,2,2),(62,0,0,2),(61,0,1,2),(61,0,1,9),99],46,0,name+'/p/q'
    yield 'resolve_error',2,walk+'/p\0',scan+[(60,0,0,2),(61,6),99],45,0,name+'/p'
    yield 'unlink_error',2,walk,scan+[(50,3),(53,6),99],43,0,name
    yield 'busy_mount',2,walk,scan+[(50,5),55,58,59,99],0,0,name
    yield 'partial',2,walk,scan+[50,(51,0,0,2),(50,4),56,57,58,59,99],0,0,name+'x\0'
    yield 'capture',4,word(0),[70],0,1,''
    yield 'append',4,word(1)+'abc',[(71,0,7),72,(75,0,10)],0,3,''
    yield 'write_error',4,word(1)+'a',[71,(72,6)],72,0,''
    yield 'truncated',4,word(3)+word(20)+word(23),[76,(77,0,0,2)],78,0,''
    yield 'fallback',4,word(2)+'abc',[72],0,0,''
    publish=word(0)+'passed\0failed\0'
    first=[1000,101,102,103,104,107,108,109,110,111,112]
    yield 'publish',5,publish,first+[113,114,99],0,1,''
    yield 'subset',5,word(1)+'timed-out\0',first+[99],0,1,''
    yield 'persist',5,publish,first[:7]+[(109,6),99,99],109,0,''
    yield 'record_error',5,publish,first[:10]+[(112,6),99],112,0,''
    yield 'published',5,publish,first+[(113,6),99],113,1,''
    yield 'not_owned',5,publish,[1000,101,102,(103,9),(105,0,1),(106,1),99],103,0,''
    yield 'absent',6,word(0),[(120,1)],0,0,''
    owned=[(120,0,1),(121,0,1)]
    listing='.exact-hourly-logs\0a.log\0'
    yield 'owned',6,word(0),owned+[(122,0,0,len(listing)),(123,0,1),124,125,126],0,0,listing
    yield 'read_error',6,word(0),owned+[(122,0,0,7),(123,0,1),124],122,0,'a.log\0\0'
    yield 'keep',6,word(0)+'a.log\0',owned+[(122,0,0,len(listing)),(123,0,1)],0,0,listing
    yield 'foreign',6,word(0),owned+[(122,0,0,5)],0,0,'.log\0'
    records=''.join(str(i)*40+'.json\0' for i in range(9))
    yield 'retire',6,word(1)+records[:45],[(127,0,0,len(records))]+[(128,0,1),(129,0,2)]*9+[130],0,0,records

def tests(lit):
    for tag,job,input,rows,err,published,seed in traces():
        script=''
        for row in rows:
            if isinstance(row,int):
                row=(row,)
            script+=''.join(word(x) for x in list(row)+[0]*(4-len(row)))
        raw='b"'+''.join(f'\\x{ord(c):02x}' for c in script)+'"'
        yield f'pub fn test_lo_storage_{tag}() -> bool:'
        yield f'\treturn lo_storage_trace(job: {job}, input: {lit(input)}, script: {raw}, error: {err}, published: {published}, seed: {lit(seed)})'
