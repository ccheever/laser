"""@ref LLP 0048.004#revision — reconstruct uses independently of the parser.
Limit this second reader to the syntax of the authored experiments.
Only accept graphs from strict inspection plus freshly checked direct calls.
"""
import json
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile

here=Path(__file__).resolve().parent
base=here.parent
if not __debug__:
    raise RuntimeError('Python assertions required')


def placements(text):
    # Track source lines, physical offsets, invocation spelling, and
    # resolved words. No register numbering or call ranges from Rust.
    ops={}
    active=None
    label=None
    body=False
    for line,raw in enumerate(text.splitlines(),1):
        s=raw.partition('//')[0].strip()
        if not s:
            continue
        if s.startswith('op '):
            head=re.fullmatch(r'op (\w+)\((.+)\):',s)
            active=head[1]
            args=[pair.split()[1] for pair in head[2].split(',')]
            assert active not in ops and not body
            ops[active]=(args,[])
        elif s=='end':
            assert active and ops[active][1]
            active=None
        elif active:
            ops[active][1].append(s)
        elif s.startswith('returns '):
            body=True
        elif body and s.endswith(':'):
            label=s[:-1]
        elif body:
            if s.startswith('use '):
                for step in inline(ops,s,{}):
                    yield (line,label,s,step)
                    label=None
            else:
                yield (line,label,s,None)
                label=None


def inline(ops,s,outer):
    _,name,registers=s.split(maxsplit=2)
    formals,body=ops[name]
    actual=[v.strip() for v in registers.split(',')]
    assert len(formals)==len(actual)
    slots={formal:outer[arg] if outer else arg for formal,arg in zip(formals,actual)}
    for step in body:
        if step.startswith('use '):
            yield from inline(ops,step,slots)
        else:
            yield re.sub(r'\b(\w+)(?=\.)',lambda m: slots[m[1]],step)


def compare(manifest,code):
    assert len(manifest)==len(code)
    for pc,(expected,found) in enumerate(zip(manifest,code)):
        assert found['offset']==4*pc
        actual=tuple(found[key] for key in ('line','label','instruction','expanded'))
        assert expected==actual,(pc,expected,actual)


def binding(text,graph):
    manifest=list(placements(text))
    code=graph['code']
    compare(manifest,code)
    sites=[i for i,row in enumerate(manifest) if row[3]]
    if len(sites)>1:
        # Simultaneous loss or relocation of all origin information
        # on one word cannot rely on unchanged binary identity.
        i,j=sites[0],sites[-1]
        origin={k:code[j][k] for k in ('line','label','instruction','expanded')}
        for donor in [dict(code[i],instruction=code[i]['expanded'],expanded=None),
                      dict(code[i],**origin)]:
            assert donor['word']==code[i]['word'] and donor['offset']==4*i
            changed=code.copy()
            changed[i]=donor
            try:
                compare(manifest,changed)
            except AssertionError:
                continue
            raise AssertionError('missing or moved use escaped inspection')
    return b''.join(int(row['word'],16).to_bytes(4,'little') for row in code)


def check(laser,work,name,digest):
    tile=name in ('flat','tile','packed','named')
    d=base/('tile' if tile else 'stereo')
    src=d/(d.name+'.lsrk')
    listing=d/(name+'.lsrm')
    if name=='named':
        text=(d/'packed.lsrm').read_text()
        for word,choice in [('#0x4e803800','#zip1'),('#0x4e807800','#zip2')]:
            assert text.count(word)==1 and choice not in text
            text=text.replace(word,choice)
        assert '#0x' not in text
        listing=work/'named.lsrm'
        listing.write_text(text)
    inputs=sp.check_output([sys.executable,'-B',d/('oracle.py' if tile else 'cases.py')])
    path=work/'cases'
    path.write_bytes(inputs)
    graph=json.loads(sp.check_output([laser,'query','region',src,listing,'--strict','--json']))
    result=json.loads(sp.check_output([laser,'test-region',src,listing,'--replay',path,
        '--exact-body','--caller','transpose' if tile else 'shape','--json']))
    assert result['passed'] and result['direct_site_checked'] and result['credit_proof_blake3']
    assert result['expected_cases']==result['cases']==(73 if tile else 128)
    assert result['test_only'] and not result['proved'] and not result['selectable']
    for entry,p in [('source_blake3',src),('region_blake3',listing)]:
        assert graph[entry]==result[entry]==digest(p.read_bytes())
    assert digest(inputs)==result['cases_blake3']
    words=binding(listing.read_text(),graph)
    if name=='named':
        selectors=[r['expanded'].split()[-1] for r in graph['code'] if r['expanded']]
        assert selectors==['#zip1','#zip2']*2
        assert result['direct_leaf_blake3']=='93dff48ea917502a2b11b8e00881dd8012da827aadf86d0a0d6d3e3d2f68bb0e'
    assert 4*result['direct_linked_words']==len(words)==4*result['exact_body_words']
    assert digest(words)==result['direct_leaf_blake3']
    print(name,result['region_blake3'],result['direct_leaf_blake3'],flush=True)
    return [int(q['word'],16) for q in graph['code']]


def run(laser,names):
    with tempfile.TemporaryDirectory() as temp:
        work=Path(temp)
        exe=work/'digest'
        sp.run(['rustc','--edition=2024',here/'digest.rs','-O','-o',exe],check=True)
        def digest(data):
            return sp.check_output([exe],input=data).decode().strip()
        return {n:check(laser,work,n,digest) for n in names}


if __name__=='__main__':
    images=run(Path(sys.argv[1]).resolve(),
               ['stages','tail','combined','folded','stereo','packed','flat','tile','named'])
    assert images['packed']==images['flat']==images['named']
    assert images['folded']==images['stereo']
