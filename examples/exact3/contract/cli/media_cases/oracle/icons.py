"""Use the schema owner's symbol parser for the icon fixtures."""
from pathlib import Path
import shutil,json,struct,hashlib
def select(src,key):
    start=src.index(key)
    end=src.index('\n\n',start)
    return src[start:end]+'\n'
def stage(cli,work,vendor):
    here=Path(__file__).parent
    common=(vendor/'common.lsrk').read_text()
    symbols=(vendor/'symbols.lsrk').read_text()
    types=(vendor/'types.lsrk').read_text()
    parts=[select(types,'record ScSpan:')]
    for name in ['sc_space','sc_delim','sc_ws_width','sc_trim']:
        parts.append(select(common,'fn '+name+'('))
    shutil.copyfile(cli/'vendor/base/text.lsrk',work/'text.lsrk')
    entry=(here/'readers.in').read_text().split('\n',1)
    (work/'readers.lsrk').write_text('\n'.join([entry[0],*parts,entry[1]]))
    forms=['from "text.lsrk" import base_validate, base_compare',*parts]
    for name in ['sc_utf8','sc_flag']:forms.append(select(common,'fn '+name+'('))
    for name in ['sc_icon_rule','sc_icon']:forms.append(select(symbols,'fn '+name+'('))
    return forms

def guards(work):
    data=[]
    for f in sorted((work/'it/icon_path_readers').glob('guard*.bin')):
        with f.open('rb') as stream:
            while header:=stream.read(24):
                op,m,n,d,c,count=struct.unpack('<6I',header)
                row=header+stream.read(m+n)
                assert len(row)==24+m+n
                data.append(row)
    data.sort()
    full=hashlib.sha256()
    with (work/'readers.bin').open('wb') as out:
        for row in data:
            out.write(row)
            full.update(row)
    (work/'readers.sha256').write_text(full.hexdigest()+'\n')
    return len(data)

def forms(cli,work,rust,vendor,literal):
    parts=stage(cli,work,vendor)
    data=json.loads((rust/'contract/cli/tests/fixtures/icon-forms.json').read_text())['cases']
    sources=[bytes.fromhex(line.split('\t')[1]).decode() for line in (work/'it/icon_forms/0.log').read_text().splitlines() if line.startswith('icon\t')]
    assert sources==[s for s,_ in data]
    parts.append('''
fn cli_check_icon(s,sf,view,d,svg: Slice[u8], rule: u32) -> bool:
	facets no_gc, fuel
	var ends: FixedArray[u32,4]=fixed_new()
	if sc_icon(s:,edit ends: ends.as_mut_slice())!=rule: return false
	if rule==0: return true
	if base_compare(a: s.tail(5).take(ends[0]-5),b: sf)!=0: return false
	if base_compare(a: s.tail(ends[0]+1).take(ends[1]-ends[0]-1),b: view)!=0: return false
	if base_compare(a: s.tail(ends[2]).take(ends[3]-ends[2]),b: d)!=0: return false
	return base_compare(a: s.tail(ends[3]+1),b: svg)==0
''')
    for i,(s,answer) in enumerate(data):
        rule=0 if answer is None else 1+answer['even_odd']
        values=answer or {}
        args=', '.join(name+': '+literal(values.get(k,'').encode()) for name,k in [('sf','sf'),('view','view_box'),('d','path'),('svg','svg')])
        parts.append(f'pub fn test_cli_icon_{i}() -> bool:\n\treturn cli_check_icon(s: {literal(s.encode())},{args},rule: {rule})\n')
    (work/'forms_test.lsrk').write_text('\n'.join(parts))
    return guards(work)

def compare(g,n):
    for f in ['readers.rs','readers.js']:shutil.copyfile(g.oracle/f,g.work/f)
    build=[g.laser,'build','readers.lsrk','--release','--lean']
    g.run(1,'guard_native',build+['--emit-abi','guardabi','--static-lib','libreaders.a'])
    g.run(2,'link_guard',['rustc','--edition=2021','readers.rs','-L.','-lstatic=readers','-o','reader'])
    g.run(1,'guard_wasm',build+['--target=wasm32','--wasm-export','laser_cli_icon_guard','-o','readers.wasm'])
    for name,cmd in [('native',['./reader']),('wasm',['node','readers.js'])]:
        result=g.run(2,'readers_'+name,cmd)
        assert f'{n} reader inputs matched' in result
        g.evidence['rungs']['2'][-1].update(target=name,inputs=n)
    # Removing a JavaScript source marker must let a forbidden path
    # reader through. Require the exact comparison to notice.
    stage=g.work/'reader_mutation'
    stage.mkdir(exist_ok=True)
    for name in ['text.lsrk','readers.js','readers.bin']:
        if name=='readers.bin':
            path=stage/name
            if not path.exists():path.symlink_to(g.work/name)
        else:shutil.copyfile(g.work/name,stage/name)
    source=(g.work/'readers.lsrk').read_text()
    old='needle: b"symbolSource"'
    new='needle: b"SymbolSource"'
    assert source.count(old)==1
    (stage/'readers.lsrk').write_text(source.replace(old,new))
    g.run(1,'change_reader',build+['--target=wasm32','--wasm-export','laser_cli_icon_guard','-o','readers.wasm'],cwd=stage)
    result=g.run(2,'reject_reader',['node','readers.js'],cwd=stage,exits=(1,))
    assert 'reader mismatch' in result and 'got 0 0 0 expected 0 0 1' in result
    g.evidence['rungs']['2'][-1].update(negative=True,mutations=[[old,new]])
