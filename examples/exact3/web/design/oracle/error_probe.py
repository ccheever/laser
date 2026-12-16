"""Use the pinned Rust format strings and rustc to harvest refusal bytes."""
from stage import root, work
from harvest import tree
import re, subprocess

def templates():
    source=(tree/'web/src/tokens.rs').read_text().splitlines()
    groups=[
        (range(-1,-11,-1),[132,558,561,903,908,913,919,924,931,150]),
        (range(-10,-18,-1),[975,992,997,1008,1017,1023,1026,1038]),
        ([5,6,7],[594,432,324]),
        ([1,2,3],[771,774,782]),
        ([-4,1,2],[500,470,520]),
    ]
    for family,(codes,lines) in enumerate(groups):
        for code,line in zip(codes,lines):
            template=re.findall('"([^"]+)"',source[line-1])[0]
            for kind in range(3 if family==1 and '{}' in template else 1):
                arg=''
                if '{}' in template:
                    arg=','+(['"color"','"length"','"number"'][kind] if family==1 else 'name')
                yield f'check({family},{code},{kind},name,format!("{template}"{arg}));'

def harvest():
    driver='''
use std::sync::atomic::{AtomicUsize,Ordering};
static TESTED:AtomicUsize=AtomicUsize::new(0);
static SEEN:AtomicUsize=AtomicUsize::new(0);
mod k {
    pub fn web_design_error(f:u8,c:i32,t:u8,n:&[u8],d:&mut[u8])->Result<i64,design::LaserError>{
        let result=design::web_design_error(f,c,t,n,d);
        super::SEEN.fetch_add(1,super::Ordering::Relaxed);
        result
    }
}
include!("errors.rs");
fn check(f:u8,c:i32,t:u8,name:&str,expected:String) {
    TESTED.fetch_add(1,Ordering::Relaxed);
    let before=SEEN.load(Ordering::Relaxed);
    let got=if std::env::args().len()>1 {expected.clone()} else {
        match f {0=>design_refused(c,name),1=>message(c.into(),t,name),_=>refusal(f,c,t,name)}
    };
    assert_eq!(expected,got);
    assert_eq!(SEEN.load(Ordering::Relaxed),before+1,"error renderer bypassed");
    for width in [4, 23] {
        assert_eq!(expected,refusal_bounded(f,c,t,name,width));
    }
    if name=="test" { println!("{f} {c} {t} {got}"); }
}
fn main(){
    for name in ["test","","界💡","a\\0b","x".repeat(4096).as_str()] {
    '''+'\n'.join(templates())+'''
    }
    println!("{}",TESTED.load(Ordering::Relaxed));
}
'''
    (work/'error_probe.rs').write_text(driver)
    (work/'errors.rs').write_bytes((root/'oracle/adapter/errors.rs').read_bytes())
    subprocess.run(['rustc','--edition=2021','-O','--extern','design=libdesign.rlib','error_probe.rs'],cwd=work,check=True)
    lines=subprocess.check_output(['./error_probe'],cwd=work,text=True).splitlines()
    count=int(lines.pop())
    bad=subprocess.run(['./error_probe','substitute'],cwd=work,capture_output=True,text=True)
    assert bad.returncode!=0 and 'error renderer bypassed' in bad.stderr
    tests=[]
    for i,line in enumerate(lines):
        f,c,t,expected=line.split(' ',3)
        expected=expected.replace("'",r'\x27')
        call=f'web_design_error(family: {f}, code: {c}, kind: {t}, name: b"test", edit dst: d.as_mut_slice()'
        tests.append(f'''pub fn test_web_design_refusal_{i}() -> bool:
	var d: FixedArray[u8, 160]=fixed_new()
	let answer=b"{expected}"
	if {call}.take_mut(answer.len-1))!=-1: return false
	if d[0]!=0: return false
	if {call}.take_mut(answer.len))!=as_i64(answer.len): return false
	return d.as_slice().eq_at(0,answer)
''')
    tests.append(r'''pub fn test_web_design_unknown_refusal() -> bool:
	var d: FixedArray[u8, 160]=fixed_new()
	if web_design_error(family: 1, code: -10, kind: 3, name: b"", edit dst: d.as_mut_slice())!=-3: return false
	if web_design_error(family: 2, code: 5, kind: 0, name: b"\xff", edit dst: d.as_mut_slice())!=-2: return false
	if web_design_error(family: 5, code: 5, kind: 0, name: b"", edit dst: d.as_mut_slice())!=-3: return false
	for i in 0..<5:
		if web_design_error(family: as_u8(i), code: 0, kind: 0, name: b"", edit dst: d.as_mut_slice())!=-3: return false
	return d[0]==0
''')
    return '\n'.join(tests),dict(compared=count,small_budget_rechecks=count*2,templates=len(lines),refused_bypasses=['web_design_error'])

if __name__=='__main__':
    text,record=harvest()
    (work/'errors.tests').write_text(text)
    print(record)
