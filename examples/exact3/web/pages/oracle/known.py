"""Replay transitions against the real insert and check methods in head.rs."""
from pathlib import Path
import itertools, os


def harvest(work,run,mode):
    src=(Path(os.environ['RUST_TREE'])/'web/src/head.rs').read_text()
    owner=src[src.index('pub(crate) struct KnownUrls'):src.index('    #[cfg(test)]',src.index('impl KnownUrls'))]
    methods=src[src.index('    fn check(&self, count:'):src.index('/// Explicit cold entries')]
    path=work/'known_source.rs'
    path.write_text(owner+methods)
    os.environ['KNOWN_URLS']=str(path)
    run('rustc','--edition=2021','oracle/known.rs','-o',work/'known')
    data=run(work/'known')
    table=Path('oracle/known.tsv')
    if mode=='harvest': table.write_text(data)
    assert table.read_text()==data


def vectors(literal):
    rows=[r.split() for r in Path('oracle/known.tsv').read_text().splitlines()]
    tests=[]
    for i,((initial,limit),group) in enumerate(itertools.groupby(rows,lambda r:tuple(r[:2]))):
        tests.append(f'pub fn test_web_pages_known_{i}() -> bool:')
        steps=['var index: FixedArray[u32,17]=fixed_new()', 'var data: FixedArray[u8,64]=fixed_new()', 'var ends: FixedArray[u32,12]=fixed_new()',
               'var state: FixedArray[u64,2]=fixed_new()', 'var msg: FixedArray[u8,128]=fixed_new()',
               f'state[0]={initial}', f'state[1]={limit}', 'ends[1]=6']
        steps.extend(f'data[{k}]={b}' for k,b in enumerate(b'/shell'))
        n=1
        for _,_,url,code,count,credit,total,store,error in group:
            steps.append(f'if web_pages_admit(url: {literal(bytes.fromhex(url))}, edit bytes: data.as_mut_slice(), edit ends: ends.as_mut_slice().take_mut({n+2}), edit state: state.as_mut_slice(), edit index: index.as_mut_slice())!= {code}: return false')
            n=int(total)
            steps.append(f'if state[0]!={count} or state[1]!={limit} or ends[{n}]!={len(store)//2}: return false')
            if int(count)<=int(limit):
                steps.append(f'if state[1]-state[0]!={credit}: return false')
            steps.append(f'if not data.as_slice().eq_at(0,{literal(bytes.fromhex(store))}): return false')
            if code!='1':
                steps.append(f'if ends[{n+1}]!=0 or data[{len(store)//2}]!=0: return false')
            if error!='-':
                steps.append(f'if web_pages_overflow(limit: state[1], edit dst: msg.as_mut_slice())!={len(error)//2}: return false')
                steps.append(f'if not msg.as_slice().eq_at(0,{literal(bytes.fromhex(error))}): return false')
        tests.extend('\t'+s for s in steps+['return true'])
    return '\n'.join(tests)
