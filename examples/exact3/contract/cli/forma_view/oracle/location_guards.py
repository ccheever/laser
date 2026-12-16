"""Inject a failed name allocation and exercise the exact staging capacity."""
import json
from refusals import packet
from pathlib import Path as P

def literal(fields):
    return 'b"'+''.join('\\x%02x'%v for v in packet(fields))+'"'

def controls():
    msg='line '+'0'*160+'268435460'
    s=literal(['f',1,2,'id',msg,0,0,0])
    expected=json.dumps(dict(col=2,file='f',id='id',line=1,message='line 4'),separators=(',',':'))
    yield f'''pub fn test_cli_fv_location_exact_staging() -> bool:
	var dst: FixedArray[u8,{len(msg)}]=fixed_new()
	let n=cli_fv_relocate(s: {s},edit dst: dst.as_mut_slice())
	return n=={len(expected)} and dst.as_slice().eq_at(0,b{json.dumps(expected)})
'''
    original=P('relocation/relocate.lsrk').read_text()
    key='if not names.push(s[at+k]): return false'
    assert original.count(key)==1
    body=original.replace(key,'if true: return false').replace('@export_abi\n','').replace('pub fn','fn')
    for name in ('cli_fv_relocate','cli_fv_shown','cli_fv_pair_table'):
        body=body.replace(name,name+'_fail')
    data=literal(['f',1,2,'id','param.a',0,0,1,4,5,9,'a#P','param.a','full'])
    yield body+f'''
pub fn test_cli_fv_location_key_capacity() -> bool:
	var dst: FixedArray[u8,250]=fixed_new()
	return cli_fv_relocate_fail(s: {data},edit dst: dst.as_mut_slice())== -3
'''

def run():
    import os,sys,tempfile,subprocess
    sys.path.insert(0,'relocation')
    from stage import stage_vendor
    from stage_relocation import join
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        stage_vendor(d)
        body='\n'.join(l for l in P('writer.lsrk').read_text().splitlines() if not l.startswith(('from "digest','from "codec')))
        code=join(d,body)
        (d/'guard.lsrk').write_text(code+'\n'+'\n'.join(controls()))
        p=subprocess.run([os.environ['LASER'],'test','guard.lsrk','--json'],cwd=d,text=True,stdout=subprocess.PIPE)
        r=json.loads(p.stdout)
        assert p.returncode==0 and r['ok'] and r['passed']==2 and [(e['path'],e['status']) for e in r['entries']]==[('guard.lsrk','complete')],p.stdout[:900]
        return dict(command='laser test guard.lsrk --json',passed=r['passed'])
