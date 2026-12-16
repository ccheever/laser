"""Replay a single file's fixed contracts in isolation, also used by kmutate."""
import difflib,json,os,re,shutil,sys,tempfile
from pathlib import Path
import codec,replay

def source(name):
    if name=='trace_store':
        shutil.copy(replay.parent/'types.lsrk',replay.work)
        source=Path('owner/trace_store.lsrk').read_text()
        # A second local instance with a failing byte arena exercises
        # the allocation error path without exhausting system memory.
        fault=source[source.index('owner TraceStore:'):].replace('owner TraceStore:', 'owner FullStore:')
        fault=fault.replace('names.push(bytes[i])','(bytes[i]!=255 and names.push(bytes[i]))')
        return source+'\n'+fault+'\n'+Path('oracle/store_test.lsrk').read_text()
    replay.stage()
    impl=(replay.work/'trace.lsrk').read_text()
    if name=='codec':
        impl+='\n'+Path('oracle/private.lsrk').read_text()
        impl+='\n'+Path('oracle/codec_test.lsrk').read_text()
        tests=codec.cases(replay.literal)
        contracts=Path('oracle/contracts.lsrk').read_text()
        tests.append(contracts[contracts.index('pub fn test_lo_trace_delimiters'):contracts.index('pub fn test_lo_trace_reads')])
        tests.append('pub fn test_lo_trace_codec_bounds() -> bool:\n\tfacets no_gc, fuel\n\treturn lo_trace_private() and lo_trace_extremes() and lo_trace_exhausted()')
    else:
        from vectors import cases
        tests=cases(name)
    (replay.work/'subject.lsrk').write_text(impl)
    body='\n'.join(tests)
    imports=sorted(set(re.findall(r'lo_trace_\w+',body)) & set(re.findall(r'pub fn (lo_trace_\w+)',impl)))
    return 'from "subject.lsrk" import '+', '.join(imports)+'\n'+body+'\n'

def check(name,mode):
    with tempfile.TemporaryDirectory() as directory:
        original=replay.work
        d=replay.work=Path(directory)
        try:
            body=source(name)
            tests=re.findall(r'^pub fn (test_lo_trace_\w+)\(',body,re.M)
            assert tests
            (d/'test.lsrk').write_text(body)
            if mode!='full':
                for t in tests:
                    body+='\n@export_abi\npub fn lo_trace_run_'+t+'() -> bool:\n\tfacets fuel\n\treturn '+t+'()\n'
                (d/'run.lsrk').write_text(body)
                (d/'tests.json').write_text(json.dumps(tests))
                replay.run([replay.laser,'build','run.lsrk','--dev' if mode=='fast' else '--release','--target=wasm32','--lean','-o','run.wasm'])
                assert int(replay.run(['node',replay.root/'oracle/wasm.js','run.wasm','tests.json']))==len(tests)
            if mode!='fast':
                r=json.loads(replay.run([replay.laser,'test','test.lsrk','--json']))
                assert r['ok'] and len(r['arms'])==3 and r['passed']==len(tests) and not r['entry_errors']
                assert [e['status'] for e in r['entries']]==['complete']
                assert all(t['status']=='passed' for t in r['entries'][0]['tests'])
                if os.getenv('TRACE_DIFFS'):
                    path='owner/trace_store.lsrk' if name=='trace_store' else name+'.lsrk'
                    before=(replay.parent/'trace'/path).read_text().splitlines(True)
                    after=Path(path).read_text().splitlines(True)
                    if before!=after:
                        with tempfile.NamedTemporaryFile(mode='w',dir=os.environ['TRACE_DIFFS'],delete=False) as f:
                            f.writelines(difflib.unified_diff(before,after,path,path,n=0))
            return len(tests)
        finally:
            replay.work=original

if __name__=='__main__':
    print(check(*sys.argv[1:]))
