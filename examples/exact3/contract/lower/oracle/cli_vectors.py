"""Feed Rust answers from the producing groups through public CLI imports."""
import collections
import re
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
    for row in (src/'sites/oracle/vectors.txt').read_text().splitlines():
        if row.startswith('capture cl_sites_capture('):
            tag,omit,mask,mapped,callers=re.fullmatch(
                r'capture cl_sites_capture\(tag: (\d+), omissions: (\w+)\)==(\d+) and '
                r'cl_capture_sites_is_mapped\(\1\)==(\w+) and cl_sites_captures_callers\((\w+)\)==\5',row).groups()
            call('sites','capture','tag payload expected mapped callers',tag,int(omit=='true'),mask,mapped,callers)
        elif row.startswith('origin cl_sites_test_origin('):
            path,index=re.fullmatch(r'origin cl_sites_test_origin\(path: (b"[^"]*"), .*, index: (\d+)\)',row).groups()
            call('sites','written','path index',path,index)
        elif row.startswith('region cl_sites_test_counts('):
            args=re.fullmatch(r'region cl_sites_test_counts\(n: (\d+), owners: (\d+), spans: (\d+), expected: (b".*")\)',row).groups()
            call('sites','region','n owners spans expected',*args)
    assert len(cases['sites'])>=28
    result=[(src/'oracle/cli_vectors.lsrk').read_text()]
    counts={tag:len(rows) for tag,rows in cases.items()}
    assert set(counts)=={'valued','resolve','entries','range','tree','route','evaluation','keep','merge','sites'}
    for tag,rows in cases.items():
        for i in range(0,len(rows),16):
            result.extend([f'pub fn test_cl_cli_vectors_{tag}_{i}() -> bool:', '  facets fuel',
                           *rows[i:i+16],'  return true',''])
    print('CLI Rust comparisons',sum(counts.values()),counts,flush=True)
    return result


def plan_bytes(src,fixture):
    """Add exact Rust wire checks to the combined consumer's successful calls."""
    answers=[]
    for row in (src/'oracle/cli_bytes.tsv').read_text().splitlines():
        kind,encoded=row.split('\t')
        assert int(kind)==len(answers)
        data=bytes.fromhex(encoded)
        assert data[:4]==b'EXPL'
        answers.append(data)
    assert len(answers)==4
    # Observe the output in the test while its private arena is live.
    # Preserve the separate native and Wasm fixture checks as well.
    lookup='  let found=cl_cli_result_find(state:, job:, generation: 17, dst:)'
    assert fixture.count(lookup)==1
    checks=['  if mode==0:']
    for i,answer in enumerate(answers):
        checks.append(f'    if kind=={i} and not cli_wire_equal(dst:, first: state.first, expected: {literal(answer)}): return false')
    compare="""
fn cli_wire_equal(dst: Arena[u8], first: u32, expected: Slice[u8]) -> bool:
  facets fuel
  if first>dst.len or dst.len-first!=expected.len: return false
  for i in 0..<expected.len:
    if dst.at(first+i)!=expected[i]: return false
  return true
"""
    print('CLI Rust Plan byte comparisons',len(answers),[len(x) for x in answers],flush=True)
    return fixture.replace(lookup,'\n'.join([lookup,*checks]))+compare


def checked_vectors(src):
    """Compare complete temporary plans with the pinned Rust lowerer."""
    cases=[(src/'oracle/cli_checked.lsrk').read_text()]
    lengths=[]
    rows=(src/'oracle/cli_checked.tsv').read_text().splitlines()
    assert len(rows)==3
    for i,row in enumerate(rows):
        *values,encoded=row.split('\t')
        args=list(map(int,values))
        assert args[:3]==[[2,1,3],[2,1,0],[3,2,3]][i] and len(args)==9
        wire=bytes.fromhex(encoded)
        assert wire[:4]==b'EXPL'
        lengths.append(len(wire))
        keys='kind left right kernel identity lo ln ro rn'.split()
        call=', '.join(f'{name}: {v}' for name,v in zip(keys,args))
        cases.extend([f'pub fn test_cl_cli_checked_{i}() -> bool:', '  facets fuel',
                      f'  return cli_checked_case({call}, want: {literal(wire)})',''])
    print('CLI checked lower comparisons',len(lengths),lengths,flush=True)
    return cases
