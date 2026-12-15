"""Loan sequences for the segmented ABI, including merge-pass crossovers."""
import json
from pathlib import Path

def cases(test,lit):
    result=Path(__file__).with_name('wide.lsrk').read_text()
    init=["var s: FixedArray[u64,4]=fixed_new()","for i in 0..<4:","\ts[i]=0"]
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        tag,*args=line.split('\t')
        if tag!='digest': continue
        rows=json.loads(args[0])
        text=bytes.fromhex(args[1])
        body=init.copy()
        at=4
        def feed(word,chunk=b'',more=False):
            body.append(f"let h{len(body)}=ce_windows_digest_step(edit state: s.as_mut_slice(), value: {word}, chunk: {lit(chunk)}, more: {str(more).lower()})")
        for n,fmt in zip(rows[:4],['ssuuuu','uuuuu','uu','uussu']):
            feed(n)
            for _ in range(n):
                for kind in fmt:
                    x=rows[at]
                    at+=1
                    if kind=='s':
                        off=x&0xffffffff
                        b=text[off:off+(x>>32)]
                        if b: feed(x,b[:1],True)
                        feed(x,b[1:])
                    else: feed(x)
        assert at==len(rows)
        body.append(f'if s[0]!=4 or s[3]!={args[2]}: return false')
        result+=test('wide_digest'+str(i),body)
    for i,counts in enumerate([[],[[]],[[0,2],[1]]]):
        fields=[(j,0) for j in range(6)]+[(6,len(counts))]
        for entries in counts:
            fields.extend([(7,0),(8,len(entries))])
            for n in entries:
                fields.extend([(j,0) for j in range(9,14)]+[(14,n)]+[(15,0),(16,0)]*n)
        kinds=[3,4,8,8,1,8,4,1,4,8,1,1,1,1,4,1,1,0]
        body=init+['if ce_windows_wire_kind(0)!=3: return false']
        for (_,value),(stage,_) in zip(fields,fields[1:]+[(17,0)]):
            body.append(f'if ce_windows_wire_next(edit state: s.as_mut_slice(), value: {value})!={kinds[stage]} or s[0]!={stage}: return false')
        result+=test('wide_walk'+str(i),body)
    for i,keys in enumerate([b'',b'a',b'aba',b'baccdabca']):
        # The exact index sequence also checks that equal keys keep the last value.
        want=bytes(keys.rindex(v) for v in sorted(set(keys)))
        body=init+['var loans: FixedArray[u32,32]=fixed_new()','var source: u32=0','var dest: u32=16','var used: u32=0',
                   'for i in 0..<16:', '\tloans[i]=i',f'let keys={lit(keys+bytes(1))}', f'let count: u32={len(keys)}',f'let want={lit(want)}',
                   'for turn in 0..<200:', '\tvar a=count','\tvar b=count',
                   '\tlet l=as_u32(s[2])','\tlet r=as_u32(s[3])',
                   '\tif l<count: a=loans[source+l]',
                   '\tif r<count: b=loans[source+r]',
                   '\tlet action=ce_windows_pairs(edit s: s.as_mut_slice(), n: as_u64(count), left: keys.tail(a).take(1), right: keys.tail(b).take(1))',
                   '\tif action==0:', '\t\tif used!=want.len: return false','\t\tfor j in 0..<used:',
                   '\t\t\tif loans[dest+j]!=as_u32(want[j]): return false','\t\tbreak',
                   '\tif turn==199: return false','\tif action==1 or action==2:', '\t\tvar from=l',
                   '\t\tif action==2: from=r','\t\tloans[dest+used]=loans[source+from]','\t\tused+=1',
                   '\tif action==3:', '\t\tsource=dest','\t\tdest=16-source','\t\tused=0']
        result+=test('wide_pairs'+str(i),body)
    return result
