"""Compile the pinned method and the exact overlay against one recording host."""
from pathlib import Path
import subprocess
import shutil

def compare(work,reference,record=False):
    test=work/'retire'
    test.mkdir(exist_ok=True)
    for flavor,impl in [('original',reference/'file-host/src/native/retire.rs'),
                        ('candidate',Path('handles/oracle/adapter/retire.rs'))]:
        d=test/flavor
        d.mkdir(exist_ok=True)
        shutil.copyfile(impl,d/'retire.rs')
        shutil.copyfile('checks/retire.rs',d/'mod.rs')
    binding=(work/'joined.rs').read_text()
    commands=['retirement_step','retirement_event','retirement_at','fh_retire','fh_retired_log']
    for name in commands:
        start=binding.index('{',binding.index('pub fn '+name+'('))+1
        end=binding.index('    Ok(out_ret)',start)
        early=f'if crate::fault("skip-{name}") {{return Ok(Default::default());}}'
        replaced=f'if crate::fault("replace-{name}") {{return Ok(Default::default());}}'
        binding=binding[:start]+early+binding[start:end]+replaced+binding[end:]
    (test/'fh_k.rs').write_text(binding)
    (test/'main.rs').write_text("""
#![allow(unused,private_interfaces)]
mod fh_k;
mod fh_calls {
    pub fn fh_retire(n:u64,h:u64,v:u64,f:bool,s:bool)->u32 {
        crate::fh_k::fh_retire(n,h,v,f,s).unwrap()
    }
    pub fn fh_retired_log(a:u64,p:u64)->u64 {
        crate::fh_k::fh_retired_log(a,p).unwrap()
    }
}
fn fault(tag:&str)->bool {std::env::args().nth(1).as_deref()==Some(tag)}
#[derive(Default,Debug,Clone,Copy,PartialEq,Eq)]
pub struct Retired {unlinked:u64,carried:u64,synced:u64,syncs:u64,idles:u64}
type Snapshot=(Option<std::io::ErrorKind>,(Retired,Vec<(String,u64)>),u64,Vec<&'static str>);
mod original;
mod candidate;
fn main(){
    let a=original::run(None);
    let b=candidate::run(Some(&a));
    assert_eq!(a.len(),b.len());
    for (i,(expected,got)) in a.iter().zip(&b).enumerate() {
        assert_eq!(expected,got,"retirement differs at {i}");
    }
    if std::env::args().len()==1 {
        use std::os::unix::ffi::OsStrExt;
        let mut seed=0xae399542ba16384bu64;
        let mut buf=Vec::with_capacity(128);
        let mut state=fh_k::NameJournal::default();
        state.count=1;
        for i in 0..1_000_000usize {
            buf.clear();
            buf.extend(b"padding");
            for _ in 0..(i%41) {
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                buf.push(match seed>>61 {0|1=>b'/',2|3=>b'.',_=> (seed>>50) as u8});
            }
            let source=std::path::Path::new(std::ffi::OsStr::from_bytes(&buf[7..]));
            let expected=source.file_name().unwrap_or_default().as_bytes();
            state.first=fh_k::NameRow{start:7,end:buf.len() as u32,length:seed};
            let answer=fh_k::retirement_at(&state,0,&buf).unwrap();
            assert_eq!(answer.length,seed);
            assert_eq!(&buf[answer.start as usize..answer.end as usize],expected);
        }
    }
    println!("{}",a.len());
}
""")
    subprocess.run(['rustc','--edition=2021','--cfg','feature="observe"','-O','main.rs',
                    '-Lnative=..','-lstatic=joined','-o','compare'],check=True,cwd=test)
    output=subprocess.check_output([test/'compare'],cwd=test,text=True).splitlines()
    cases=int(output.pop())
    assert len(output)==cases
    fixture=Path("checks/retire.txt")
    if record: fixture.write_text('\n'.join(output)+'\n')
    assert output==fixture.read_text().splitlines()
    assert cases==525
    rejected=[]
    for name in commands:
        for change in ['skip-','replace-']:
            tag=change+name
            result=subprocess.run([test/'compare',tag],cwd=test,capture_output=True,text=True,timeout=20)
            assert result.returncode!=0 and 'retirement differs at' in result.stderr,(tag,result)
            rejected.append(tag)
    return dict(snapshots=cases,generated_paths=1000000,rejected=rejected)
