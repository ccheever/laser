"""Focused K checks for internal states that lack a Rust wire type."""
from refusals import packet
from pathlib import Path as P
import json,subprocess,os

def literal(fields):
    return 'b"'+''.join('\\x%02x'%c for c in packet(fields))+'"'

def checks():
    s=literal([0,None,'','a'])
    yield 'slots',f'''let s={s}
return cli_fv_same(s:,i: 0,j: 0) and not cli_fv_same(s:,i: 1,j: 2) and cli_fv_cmp(s:,i: 1,j: 2)<0'''
    yield 'word','return cli_fv_word_char(65) and not cli_fv_named(b"Aspace.md")'
    yield 'hash','''var p: i64=0
var dst: FixedArray[u8,64]=fixed_new()
cli_fv_hash(s: b"abc",edit dst: dst.as_mut_slice(),edit p:)
if p!=64: return false
p=2
cli_fv_hash(s: b"abc",edit dst: dst.as_mut_slice(),edit p:)
return p== -1'''
    yield 'when',f'''let s={literal([1,"x",0])}
return cli_fv_when_end(s:,first: 0)==3 and cli_fv_when_end(s:,first: 3)==0'''
    yield 'escape',f'''var p: i64=0
var dst: FixedArray[u8,8]=fixed_new()
cli_fv_escape(edit dst: dst.as_mut_slice(),edit p:,s: {literal(["ok"])},i: 0)
if p!=2 or not dst.as_slice().eq_at(0,b"ok"): return false
p= -2
cli_fv_escape(edit dst: dst.as_mut_slice(),edit p:,s: {literal(["ok"])},i: 0)
return p== -2'''
    for name,op,fields in [
            ('watch_tag',25,[3,'x']),('watch_shape',25,[1]),('watch_path',25,[0,None]),
            ('asset_name',26,[None,0]),('asset_body',26,['x',5,0]),('asset_shape',26,['x']),
            ('shadow_shape',23,[1,None,1,'x',0]),('shadow_count',23,[0,None,0xffffffff]),
            ('pair_count',24,['n',0xffffffff]),('icon_count',21,[0]*12+[1])]:
        yield name,f'''var dst: FixedArray[u8,128]=fixed_new()
return cli_fv_write(op: {op},arg: 0,s: {literal(fields)},edit dst: dst.as_mut_slice())== -2'''
    for name,op,fields,want in [
            ('owner',7,['f','q',0],'null'),('unknown_row',14,['miss','f'],'null'),
            ('single_pair',24,['x',0],'{}'),('zero_pairs',24,['param.',1,'p',None,None],'{}'),
            ('empty_shadow',23,[0,None,0],'null'),('shadow_skip',23,[0,None,1,'bad',None,None],'null'),
            ('zero_meta',19,[0,'x',0],'{"dials":{},"tokens":{"x":[]}}')]:
        yield name,f'''var dst: FixedArray[u8,128]=fixed_new()
let n=cli_fv_write(op: {op},arg: 0,s: {literal(fields)},edit dst: dst.as_mut_slice())
return n=={len(want)} and dst.as_slice().eq_at(0,b{json.dumps(want)})'''
    # Before the first edit there is only a declaration, even if the
    # immediately preceding words look just like a prior removal.
    fields=['f',0,0,5,'f',4,'q','q','q','f',1,'q','',0]
    yield 'first_edit',f'return cli_fv_defined(s: {literal(fields)},declarations: 4,first: 9,at: 9,name: 11)'

def run(work,code):
    tests=list(checks())
    for name,body in tests:
        code+='\npub fn test_cli_fv_edge_'+name+'() -> bool:\n'
        code+=''.join('\t'+line+'\n' for line in body.splitlines())
    (work/'edges.lsrk').write_text(code)
    cmd=[os.environ['LASER'],'test','edges.lsrk','--json']
    p=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE)
    result=json.loads(p.stdout)
    assert [(e['path'],e['status']) for e in result['entries']]==[('edges.lsrk','complete')]
    if p.returncode: print(p.stdout[:800])
    assert result['ok'] and result['passed']==len(tests) and not p.returncode
    return dict(command='laser test edges.lsrk --json',passed=len(tests))

if __name__=='__main__':
    work=P(os.environ['CARGO_TARGET_DIR'])/'forma_view'
    print(run(work,(work/'view.lsrk').read_text()))
