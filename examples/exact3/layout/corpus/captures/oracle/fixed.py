"""Generate fixed K replay without compiling a Rust oracle."""
from group import join, production, raw, words
from source import folder

imports=join(['shared.lsrk','shared/keys.lsrk','shared/declarations.lsrk','shared/frames.lsrk','shared/messages.lsrk','shared/captures.lsrk','shared/session.lsrk','shared/files.lsrk','ledger/shape.lsrk','frames/geometry.lsrk','frames/ranges.lsrk','frames/box_page.lsrk'])+'\n'+production('styles')+'\n'+production('generator')+'\n'

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*row) in enumerate(data):
        if tag=='temp':
            call=f'lcc_check_temp(path: {raw(row[0])}, expected: {raw(row[1])})'
        elif tag=='request':
            docs,names,value=row
            buf=b''
            ends=[]
            for item in docs+(names or []):
                buf+=item.encode()
                ends.append(len(buf))
            call=f'lcc_check_request(s: {raw(value)}, input: {raw(buf)}, offsets: {words(ends)}, count: {len(docs)}, computed: {str(names is not None).lower()})'
        elif tag=='reply':
            call=' and '.join(f'lcc_check_reply(s: {raw(row[0])}, expected: {raw(row[1])}, count: 1, strict: {flag})' for flag in ['true','false'])
        elif tag=='commit':
            call=f'lcc_check_rows_commit(dev: {raw(row[0])}, held: {raw(row[1])}, script: LCC_SCRIPT) and lcc_check_rows_tamper(dev: {raw(row[0])}, script: LCC_SCRIPT)'
        elif tag=='rows':
            dev,held,error=row
            call=f'lcc_check_rows(dev: {raw(dev)}, held: {raw(held)}, script: LCC_SCRIPT, error: {raw(error)})'
        elif tag=='script':
            src.insert(0,f'const LCC_SCRIPT: Slice[u8]={raw(row[0])}\n')
            continue
        elif tag=='path':
            c,t,value=row
            call=f'lcc_path(corpus: {c}, set_id: {t}, expected: {raw(value)})'
        elif tag=='rotation':
            value,ok,n=row
            call=f'lcc_rotation(value: {raw(value)}, ok: {str(ok).lower()}, expected: {n})'
        elif tag=='frame':
            browser,s,full,compared,error=row
            buf=b''
            ends=[]
            for f in ([s] if browser else s.split('\t')):
                buf+=f.encode()
                ends.append(len(buf))
            call=f'lcc_check(s: {raw(buf)}, offsets: {words(ends)}, browser: {str(browser).lower()}, full: {raw(full)}, compared: {raw(compared)}, error: {raw(error)})'
        elif tag=='pair':
            c,dev,held,identity=row
            call=f'lcc_pair(corpus: {c}, dev: {raw(dev)}, held: {raw(held)}, expected: {raw(identity)})'
        elif tag=='sample':
            c,set_id,r,v=row
            call=f'lcc_sample(corpus: {c}, set_id: {set_id}, rotation: {r}, expected: {words(v)})'
        elif tag=='valid':
            s,ok=row
            call=f'lc_captures_is_digest({raw(s)})=={str(ok).lower()}'
        else:
            if tag=='hex': a,b,c,k,out=row[0],'','',0,row[1]
            else:
                a,b,c,host,out=row
                k=1+host
            call=f'lcc_hash(a: {raw(a)}, b: {raw(b)}, c: {raw(c)}, kind: {k}, expected: {raw(out)})'
        src.append(f'pub fn test_lc_captures_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)


if __name__=='__main__':
    import json
    import lzma
    import sys
    from mutants import exercise
    from group import test
    tests=suite(list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines())))
    code=imports+production('captures')
    if sys.argv[1]=='all':
        print(test(code+'\n'+tests,tests.count('pub fn test_lc_')))
    else:
        exercise(sys.argv[1],code,tests)
