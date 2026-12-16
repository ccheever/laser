"""Carry measurements forward only for unchanged files and their own cases."""
from pathlib import Path
import hashlib,json,re
import replay

def signature(file):
    kind=file.stem
    h=hashlib.sha256(file.read_bytes())
    if kind in ('arms','census','documents','publication'):
        # These four samples postdate the policy vectors and all guard
        # fixes. Exclude independent selector and file-map cases.
        for p in sorted(Path('oracle').glob('*.lsrk')):
            if p.name not in ('files.lsrk','selector.lsrk'): h.update(p.read_bytes())
        for test in replay.cases():
            if not re.search(r'fn test_web_split_(files|selector)_|const WEB_SPLIT_FIXTURE_',test): h.update(test.encode())
        h.update(Path('oracle/runtime.tsv').read_bytes())
        return h.hexdigest()
    if kind=='files':
        h.update(Path('oracle/files.lsrk').read_bytes())
        h.update(Path('oracle/files.tsv').read_bytes())
    if kind=='runtime':
        h.update(Path('oracle/runtime.tsv').read_bytes())
        h.update(Path('oracle/runtime_tests.lsrk').read_bytes())
    elif kind=='selector':
        h.update(Path('oracle/selector.lsrk').read_bytes())
    elif kind in ('initializer','library'):
        case=re.search(r'(?ms)^pub fn test_web_split_invalid_initializer.*?(?=^pub fn)',Path('oracle/boundaries.lsrk').read_text())
        if kind=='initializer': h.update(case[0].encode())
        else: h.update(Path('oracle/examples.rs').read_bytes())
    for test in replay.cases():
        if 'fn web_split_words(' in test or f'fn test_web_split_{kind}_' in test:
            h.update(test.encode())
    return h.hexdigest()

def plan():
    saved=json.loads(Path('oracle/retained.json').read_text())
    keep={k:v for k,v in saved.items() if Path(k).is_file() and v['signature']==signature(Path(k))}
    fresh=[p.stem for p in sorted(Path('.').glob('*.lsrk')) if p.name not in keep]
    return keep,fresh
