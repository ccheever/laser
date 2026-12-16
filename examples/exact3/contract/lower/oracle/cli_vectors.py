"""Feed Rust answers from the producing groups through public CLI imports."""
import collections
import struct


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data)+'"'


def words(data):
    values=[int(x) for x in data.split(',')] if data else []
    return literal(struct.pack(f'<{len(values)}I',*values))


def replay(src):
    cases=collections.defaultdict(list)
    def call(tag,fn,labels,*args):
        assert len(args)==len(labels.split())
        actual=', '.join(f'{key}: {value}' for key,value in zip(labels.split(),args))
        cases[tag].append(f'  if not cli_{fn}({actual}): return false')
    def lit(data):
        return literal(bytes.fromhex(data))
    for group in ('tags','params','expressions','.'):
        for row in (src/group/'oracle/vectors.tsv').read_text().splitlines():
            tag,*a=row.split('\t')
            if group=='tags' and tag=='valued':
                name,kind,raw,_,ids=a
                data=bytes.fromhex(raw)
                end=len(data)
                if kind=='4':
                    data+=b'none'
                    nodes=f'4,0,0,1,0,{end},1,{end},{len(data)}'
                elif kind=='5':
                    nodes=f'4,0,0,1,0,{end},2,0,0'
                else:
                    nodes=f'{kind},0,{end}'
                call(tag,tag,'name text nodes expected',lit(name),literal(data),words(nodes),lit(ids))
            if group=='params':
                if tag=='resolve':
                    data,name,status,ordinal,msg,known=a
                    call(tag,tag,'data name status ordinal msg known',lit(data),lit(name),status,ordinal,lit(msg),known)
                elif tag=='entries':
                    call(tag,tag,'data entries want msg',*map(lit,a))
                elif tag=='range':
                    present,text,status,bounds,why=a
                    call(tag,tag,'present text status want why',present,lit(text),status,lit(bounds),lit(why))
            if group=='expressions':
                if tag=='tree':
                    call(tag,tag,'rows edges want',words(a[0]),words(a[1]),lit(a[2]))
                elif tag=='route':
                    call(tag,tag,'text fields want',literal(a[0].encode()),words(a[1]),words(a[2]))
                elif tag=='evaluation':
                    call(tag,tag,'flags count want',words(a[0]),a[1],words(a[2]))
            if group=='.' and tag in ('keep','merge'):
                data,rows,split,limit,want=a
                # Entry uses MAX_REFUSALS. Other limits are foundation cases.
                if limit=='20':
                    call(tag,'order','data rows split keep want',lit(data),lit(rows),split,str(tag=='keep').lower(),lit(want))
    result=[(src/'oracle/cli_vectors.lsrk').read_text()]
    counts={tag:len(rows) for tag,rows in cases.items()}
    assert set(counts)=={'valued','resolve','entries','range','tree','route','evaluation','keep','merge'}
    for tag,rows in cases.items():
        for i in range(0,len(rows),16):
            result.extend([f'pub fn test_cl_cli_vectors_{tag}_{i}() -> bool:', '  facets fuel',
                           *rows[i:i+16],'  return true',''])
    print('CLI Rust comparisons',sum(counts.values()),counts,flush=True)
    return result
