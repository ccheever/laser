"""Replay independently harvested cases, including exact order, publication and end."""
from collections import defaultdict
import json
import lzma
import os
from pathlib import Path
import platform
import sys

BASE=Path(__file__).resolve().parents[1]
PARENT=Path(os.environ.get('LC_PARENT',BASE.parent/'oracle')).resolve()
sys.path.insert(0,str(PARENT))
from selector import parts, vectors
from check import COMMANDS, OUT, RUST, native, run, test, wasm, words, raw

FAMILIES={0: 'inline', 1: 'justify_spaces', 2: 'leading', 3: 'leading', 4: 'bidi_wrap', 5: 'bidi_pieces', 6: 'trailing_space', 7: 'vertical_align', 8: 'wrapping', 9: 'wrapping', 10: 'wrapping', 11: 'wrapping', 12: 'repairs', 13: 'paragraph_edges', 14: 'paragraph_edges'}


def replay(groups):
    cases=defaultdict(list)
    for line in lzma.open('oracle/cases.jsonl.xz'):
        group,index,tape=json.loads(line)
        assert index==len(cases[group]) and tape[0]==len(tape)
        cases[group].append(tape)
    cases[15]=cases[2][-8:]
    tests=[]
    counts={}
    for group in groups:
        rows=cases[group]
        assert rows
        counts[str(group)]=len(rows)
        for i in range(0,len(rows),12):
            data=words([v for row in rows[i:i+12] for v in row])
            tests.append(f'lci_compare(group: {group}, first: {i}, data: {data})')
        tests.append(f'lci_end(group: {group}, n: {len(rows)})')
    tests.append('lci_end(group: 4294967295, n: 0)')
    body='\n'.join(f'pub fn test_lc_inline_{i}() -> bool:\n\tfacets fuel\n\treturn {t}\n' for i,t in enumerate(tests))
    code=Path('oracle/replay.lsrk').read_text()+'\n'+body
    return code,code.count('pub fn test_'),counts


def comparisons():
    checks=Path('oracle/compare.lsrk').read_text()
    for i,line in enumerate(lzma.open('oracle/digests.jsonl.xz')):
        family,page,extra,html,digest=json.loads(line)
        checks+=f'\npub fn test_lc_inline_hash_{i}() -> bool:\n\tfacets fuel\n\treturn lci_digest_check(family: {raw(family)}, page: {raw(page)}, extra: {raw(bytes(extra))}, html: {raw(html)}, expected: {raw(digest)})\n'
    return checks


def main():
    mode=sys.argv[1:] or ['full']
    original,selection=parts()
    src=original+'\n'+selection
    lib=OUT/'inline.lsrk'
    lib.write_text(src)
    if mode==['build']:
        print(native(lib))
        return
    if mode==['full']:
        from record import harvest
        data=harvest()
        assert data==lzma.decompress(Path('oracle/cases.jsonl.xz').read_bytes())
    tests,n,counts=replay([*FAMILIES,15])
    from protocol import protocol
    from columns import columns
    flow,events=protocol()
    checks=comparisons()+'\n'+flow
    checks+='\n'+columns()
    tests+='\n'+checks
    n+=checks.count('pub fn test_')
    baseline=original+'\n'+tests.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_')
    tests+='\n'+vectors()
    n+=3
    from seeded import identity
    report={**identity(),'selection_tests':3,
            'host':platform.platform(),'events':events,'families':counts,'cases':sum(counts.values())}
    report['replay']=test(src+'\n'+tests,n)
    print(report,flush=True)
    if mode==['replay']: return
    report['native']=native(lib)
    from harness import grammar
    report["generated_false_true"]=grammar("inline")
    report["rustc"]=run("rustc","--version").decode().strip()
    script=OUT/'wasmcheck.lsrk'
    script.write_text(src+'\n'+tests.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_'))
    os.chdir(PARENT.parent)
    report['wasm32']=wasm(script)
    report['wasm_tests']=int(run('node','oracle/wasm.js',script.with_suffix('.wasm')))
    assert report['wasm_tests']==n
    os.chdir(BASE)
    from seeded import previous
    cached=previous('inline',baseline)
    if cached:
        report['mutations']=cached['mutations']
    else:
        from challenge import challenge,trace_challenge
        report['mutations']=challenge(src.split('// Adapted from Laser std/sha256')[0],replay)
        report['mutations'].update(trace_challenge(comparisons(),flow,columns()))
    report['commands']=COMMANDS
    (BASE/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    main()
