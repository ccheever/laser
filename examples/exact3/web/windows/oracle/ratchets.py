"""Extract the Rust test's two size ceilings and its growth assertions."""
import json,re
from pathlib import Path

def harvest(tree):
    root=tree/'web'
    text=(root/'tests/support/reach.rs').read_text()
    test=text.split('fn seeded_reach_byte_growth_fails_and_shrinkage_passes() {')[1].split('\n}')[0]
    names=re.search(r'for name in (\[.*\])',test)[1]
    checks=re.findall(r'assert!\((!?)growth\(name, (.*?), (.*?)\)\);',test)
    assert len(checks)==test.count('assert!')==3
    result={}
    for name in json.loads(names):
        source=(root/f'ratchets/{name}.toml').read_text()
        raw,brotli=[int(re.search('(?m)^'+k+r' = (\d+)$',source)[1]) for k in ['raw','brotli']]
        terms={'raw + 1':raw+1,'brotli + 1':brotli+1,'0':0}
        result[name]=dict(raw=raw,brotli=brotli,probes=[[terms[a],terms[b],not neg] for neg,a,b in checks])
    assert set(result)=={'reach','reach_helper'}
    return json.dumps(result,indent=2)+'\n'

def replay(stage):
    code=Path('oracle/ratchets.lsrk').read_text()
    data=json.loads(Path('oracle/ratchets.json').read_text())
    count=0
    for name,row in data.items():
        a,b=row['raw'],row['brotli']
        code+=f'\npub fn test_web_windows_limit_{name}() -> bool:\n'
        for raw,brotli,expected in row['probes']:
            code+=f'\tif web_windows_growth(raw: {raw}, brotli: {brotli}, limit: {a}, compressed: {b})!={str(expected).lower()}: return false\n'
            count+=1
        code+=f'\treturn not web_windows_growth(raw: {a}, brotli: {b}, limit: {a}, compressed: {b})\n'
    stage['size_probes']=count
    return code
