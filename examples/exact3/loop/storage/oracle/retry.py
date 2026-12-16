"""Run just the missed mutations against additional boundary witnesses."""
from pathlib import Path
import hashlib,json,os,re,subprocess,tempfile
import piece

def run(key, change=None, occurrence=0):
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)
        source=piece.source(key,folder)
        if change:
            lines=source.splitlines()
            i=int(change['line'])-1
            assert lines[i].strip()==change['source'].strip()
            matches=list(re.finditer(re.escape(change['was']),lines[i]))
            m=matches[occurrence]
            lines[i]=lines[i][:m.start()]+change['became']+lines[i][m.end():]
            source='\n'.join(lines)+'\n'
        extra=Path('oracle',key+'_edge_test.lsrk').read_text()
        names=re.findall(r'pub fn (test_lo_storage_\w+)\(\)',extra)
        assert names
        source+='\n'+extra+'\n@export_abi\npub fn lo_storage_probe() -> u32:\n'
        source+=''.join(f'\tif not {name}(): return {i+1}\n' for i,name in enumerate(names))+'\treturn 0\n'
        if key=='routing':
            source+='''
@export_abi
pub fn lo_storage_bad_loan() -> u64:
	var s: FixedArray[u64,63]=fixed_new()
	var h: FixedArray[u64,5]=fixed_new()
	var d: FixedArray[u8,4]=fixed_new()
	return lo_storage_report(s: s.as_slice(), listing: b"", edit header: h.as_mut_slice(), edit dst: d.as_mut_slice())
'''
        (folder/'piece.lsrk').write_text(source)
        subprocess.run([os.environ['LASER'],'build','piece.lsrk','--dev','--lean','--target=wasm32',
                        '-o','batch.wasm'],cwd=folder,check=True,stdout=subprocess.DEVNULL)
        value=subprocess.check_output(['node',Path('oracle/retry.cjs').resolve(),'batch.wasm'],cwd=folder,text=True).strip()
        return names[int(value)-1] if value.isnumeric() and int(value) else value

def verify(key,missed):
    if not missed:return []
    report=Path('oracle',key+'-retries.json')
    digest=hashlib.sha256(b''.join(p.read_bytes() for p in [Path(__file__),Path('oracle/retry.cjs'),
        Path('oracle',key+'_edge_test.lsrk'),Path('oracle',key+'-faults.json')])).hexdigest()
    cache=json.loads(report.read_text()) if report.exists() else {}
    if cache.get('inputs')!=digest:
        baseline=run(key)
        assert baseline=='0',baseline
        results=[]
        for change in missed:
            answers=[run(key,change,i) for i in range(change['source'].count(change['was']))]
            result='0' if '0' in answers else ', '.join(answers)
            print(change['line'],change['was'],result,flush=True)
            results.append(result)
        cache=dict(inputs=digest,results=results)
        report.write_text(json.dumps(cache,indent=2)+'\n')
    assert len(cache['results'])==len(missed) and '0' not in cache['results'],cache
    return cache['results']

if __name__=='__main__':
    import sys
    key=sys.argv[1]
    data=json.loads(Path('oracle',key+'-faults.json').read_text())
    verify(key,[r for r in data['rows'] if r['result']=='SURVIVED'])
