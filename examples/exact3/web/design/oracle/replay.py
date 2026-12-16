from stage import root, work, stage
import json, os, re, subprocess

def literal(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'

def cases():
    from shape import decisions
    yield from decisions()
    from guards import guards
    yield from guards()
    for line in (root/'oracle/retained.tsv').read_text().splitlines():
        flat, js = line.split('\t')
        js = js.replace("\\'", "'")
        yield f'''pub fn test_web_design_region_{flat}() -> bool:
	let js=b"{js}"
	var buf: FixedArray[u8, 256]=fixed_new()
	if web_design_retained(flat: {flat}, edit dst: buf.as_mut_slice().take_mut(js.len-1))!=-1: return false
	if web_design_retained(flat: {flat}, edit dst: buf.as_mut_slice().take_mut(js.len))!=as_i64(js.len): return false
	return buf.as_slice().eq_at(0, js)
'''
    yield '''pub fn test_web_design_region_tag() -> bool:
	var buf: FixedArray[u8, 256]=fixed_new()
	return web_design_retained(flat: 2, edit dst: buf.as_mut_slice())==-3
'''
    for i,row in enumerate((root/'oracle/vectors.tsv').read_text().splitlines()):
        key,*args=row.split('\t')
        body=[f'pub fn test_web_design_{key}_{i}() -> bool:']
        if key=='range':
            k,f,col,status,answer,*inputs=args
            params=', '.join(n+': '+literal(h) for n,h in zip('src old value bounds step low high prior'.split(),inputs))
            call=f'web_design_range({params}, kind: {k}, flags: {f}, line: 2, col: {col}, edit dst: dst.as_mut_slice()'
            body.append('var dst: FixedArray[u8, 128]=fixed_new()')
            if status=='0':
                n=len(answer)//2
                body.extend([f'if {call}.take_mut({n-1}))!=-1: return false',
                             f'if {call}.take_mut({n}))!={n}: return false',
                             f'return dst.as_slice().eq_at(0,{literal(answer)})'])
            else:
                body.append(f'return {call})=={status}')
        else:
            split,compare,same,text,spans,answer=args
            values=spans.split(',') if spans else []
            body.extend([f'var spans: FixedArray[u32, {max(1,len(values))}]=fixed_new()','var w: FixedArray[u64, 7]=fixed_new()'])
            body.extend(f'spans[{j}]={v}' for j,v in enumerate(values) if v!='0')
            body.append(f'if web_design_scripts(text: {literal(text)}, spans: spans.as_slice().take({len(values)}), split: {split}, compare: {compare}, related: {same}, edit work: w.as_mut_slice())!=0: return false')
            body.append('return '+' and '.join(f'w[{j}]=={v}' for j,v in enumerate(answer.split(','))))
        yield '\n\t'.join(body)+'\n'

def replay(wasm=False):
    src=stage()
    src+='\n'.join(p.read_text() for p in sorted((root/'oracle').glob('*.lsrk')))
    src+='\n'+'\n'.join(cases())
    count=len(re.findall('^pub fn test_web_design_',src,re.M))
    file='tests.lsrk'
    cmd=['test',file,'--json']
    if wasm:
        src=src.replace('pub fn test_web_design_', '@export_abi\npub fn test_web_design_')
        file='replay.lsrk'
        cmd=['build',file,'--release','--lean','--target=wasm32','-o','replay.wasm']
    (work/file).write_text(src)
    r=subprocess.run([os.environ['LASER'],*cmd],cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(file+'.log')).write_text(r.stdout)
    if r.returncode:
        print(r.stdout[:1200],flush=True)
        raise SystemExit(r.returncode)
    if wasm:
        result=json.loads(subprocess.check_output(['node',root/'oracle/wasm.mjs','replay.wasm',str(count)],cwd=work))
    else:
        result=json.loads(r.stdout)
        assert result['ok'] and result['test_report_version']==2 and not result['entry_errors']
        assert set(result['arms'])=={'pilot','native-o3','native-asan-ubsan'}
        entry,=result.pop('entries')
        assert entry['path']==file and entry['status']=='complete' and not entry['error']
        names=re.findall(r'^pub fn (test_web_design_\w+)\(',src,re.M)
        assert sorted(names)==sorted(t['name'] for t in entry['tests'])
        assert all(t['status']=='passed' for t in entry['tests'])
        result['entry']=dict(path=file,status=entry['status'],tests=len(names))
    assert result['passed']==count
    print(result,flush=True)
    return dict(command='laser '+' '.join(cmd), **result)

if __name__=='__main__':
    import sys
    replay('wasm' in sys.argv)

