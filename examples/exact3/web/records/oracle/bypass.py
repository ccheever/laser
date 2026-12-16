"""One negative control for every production Rust ABI entry.

Compile a second copy of the generated Rust bindings with a runtime switch
that returns the scalar default before calling the selected K function.
Require normal native results first, then require exactly the selected
assertion to fail. The scratch Cargo overlay never sees this switch.
"""
import json,os,re
from pathlib import Path
from replay import tests,literal

def controls(run,work):
    src=(work/'abi/records.rs').read_text()
    names=re.findall(r'^pub fn (web_\w+)\(',src,re.M)
    def insert(m):
        return m[0]+'\n    if std::env::args().nth(1).as_deref()==Some("'+m[1]+'") {return Ok(Default::default());}'
    src=re.sub(r'^pub fn (web_\w+)\([^\n]*\{',insert,src,flags=re.M)
    src+='''
fn main(){
    use ffi::*;
    let mut buf=[0;4096];
    let mut name=[0;256];
    let mut m=[0;256];
    let mut st=[0];
    let mut size=[0];
    let mut changes=[0;4096];
    let mut pos=[0;4];
    let mut starts=[0;4];
'''
    vectors=json.loads(Path('oracle/vectors.json').read_text())
    seen=set()
    # Read the same generated input literals and oracle outputs as the K
    # replay. Only select byte writers with a nonempty expected answer.
    pattern=r'if (web_\w+)\((.*)\)!=(\d+): return false\n\tif not buf.as_slice\(\).eq_at\(0,(b"[^"]*")\)'
    for fn,args,length,expected in re.findall(pattern,tests(vectors)):
        if fn in seen or int(length)==0 or fn=='web_records_plan':
            continue
        def value(m):
            key=m[1]
            return key if key.startswith('b"') else '&mut '+key.split('.')[0] if '.as_mut_slice' in key else key
        actual=','.join(value(m) for m in re.finditer(r'\w+: (b"[^"]*"|\w+\.as_mut_slice\(\)|-?\d+|true|false)',args))
        src+=f'    let n={fn}({actual}).unwrap(); assert!(n=={length} && &buf[..{length}]=={expected},"bypass {fn}");\n'
        seen.add(fn)
    msg,fix,expected=next(v[-3:] for v in vectors if v[0]=='diagnostic')
    # Positive parameters exercise the true branch of every boolean and
    # a nonzero offset or length whenever the scalar result can be zero.
    doc=next(row[1] for row in vectors if row[0]=='receipt' and isinstance(row[2],dict))
    source=literal(json.dumps(doc,separators=(',',':')))
    empty='{"version":0,"inputs_sha256":"","elements":{}}'
    probes={
        'web_records_diag_part':'web_records_diag_part(b"app",b"/: ",&mut pos,&mut buf).unwrap()==3 && pos==[3,1,1,3] && &buf[..3]==b"/: "',
        'web_records_table':f'web_records_table(0,b"",b"",&[],&mut buf).unwrap()=={len(empty)} && &buf[..{len(empty)}]=={literal(empty)}',
        'web_records_build_fields':f'web_records_build_fields({source},&mut [0;128],&mut buf).unwrap()>0 && &buf[..4]==b"dest"',
        'web_records_write_error':'web_records_write_error(b"io",&mut m,&mut buf).unwrap()>0 && &m[..6]==b"Cannot"',
        'web_records_source':r'web_records_source(b"\x01\0\0\0a\x01\0\0\0b",b"b").unwrap()==1',
        'web_records_source_message':'web_records_source_message(0,b"",0,&mut buf).unwrap()==15 && &buf[..15]==b"provenance.json"',
        'web_records_leaves':'web_records_leaves(b"1",&mut pos,&mut buf).unwrap()==2 && pos[..2]==[9,1]',
        'web_records_step':'web_records_step(1,1,0,1,0,32,0,&mut [0;5]).unwrap()==1',
        'web_records_refusal':f'web_records_refusal(b"web.static-required",0,false,{literal(msg)},{literal(fix)},&mut buf).unwrap()=={len(expected.encode())} && &buf[..{len(expected.encode())}]=={literal(expected)}',
        'web_records_path_end':'web_records_path_end(b"a/b/.",2,false).unwrap()==3',
        'web_records_path':'web_records_path(b"a",b"a/b",false).unwrap()==2',
        'web_records_consulted':'web_records_consulted(b"a",true).unwrap()',
        'web_records_location':'web_records_location(b"a",1,1,1,2,&mut pos).unwrap() && pos==[0,1,1,1]',
        'web_records_lines':'web_records_lines(b"a\\n",&mut starts).unwrap()==2 && starts[1]==2',
        'web_records_indexed':'web_records_indexed(b"a",&[0],1,1,1,2,&mut pos).unwrap() && pos==[0,1,1,1]',
        'web_records_binding':'web_records_binding(b"a",1,1,2,&mut pos).unwrap() && pos==[0,1,1,1]',
        'web_records_write_key':'web_records_write_key(1,2).unwrap()==4294967298',
        'web_records_plan':'web_records_plan(&[0,u32::MAX,u32::MAX,0,0,0,0,0],&[],&[],&[],&[],0,&mut buf).unwrap()==2 && &buf[..2]==b"{}"',
        'web_records_site_css':'web_records_site_css(57).unwrap()',
    }
    for fn,condition in probes.items():
        src+=f'    assert!({condition},"bypass {fn}");\n'
    assert seen|probes.keys()==set(names),set(names)^(seen|probes.keys())
    (work/'negative.rs').write_text(src+'}\n')
    exe=work/'negative'
    run(['rustc','--edition=2021','-O',work/'negative.rs','-L',work,'-lstatic=records','-o',exe])
    run([exe])
    for name in names:
        import subprocess
        r=run([exe,name],ok=False,capture=True,stderr=subprocess.STDOUT)
        assert r.returncode and 'bypass '+name in r.stdout,(name,r.stdout)
    return dict(passed=len(names),rejected=names)

if __name__=='__main__':
    from run import run,work
    print(json.dumps(controls(run,work)))
