import gzip, json
from pathlib import Path

def source_replay(pkg,cargo,tree,tmp,lit,laser,run):
    tests=(pkg/'src/tests.rs').read_text()
    start=tests.index("fn source_region")
    end=tests.index('#[test]\nfn queued_calls_run_once',start)
    copy=tests[start:end].replace('#[test]','').replace('.find(','.observed_find(').replace('.contains(','.observed_contains(')
    (pkg/'examples/bg_source.rs').write_text(Path('oracle/source.rs').read_text()+copy)
    raw=run('source',cargo[:-1]+['bg_source'],cwd=tree)
    assert raw.encode()==gzip.decompress(Path('oracle/source.jsonl.gz').read_bytes()), 'platform source fixture drift'
    body=Path('vendor/base/text.lsrk').read_text()
    cases=[]
    for i,line in enumerate(raw.strip().split('\n')):
        text,needle,pos=json.loads(line)
        expected=pos if pos is not None else -1
        cases.append(f'pub fn test_bg_source_{i}() -> bool:\n\treturn base_find(s: {lit(text)}, needle: {lit(needle)}, start: 0)=={expected}\n')
    (tmp/'source.lsrk').write_text(body+'\n'+'\n'.join(cases))
    from test_report import verify_tests
    assert len(verify_tests(run,laser,'platform','source.lsrk',(tmp/'source.lsrk').read_text()))==len(cases)
    return len(cases)
