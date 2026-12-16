# Compile a separate control module. Select one generated binding at a
# time and return its zero value without executing K or writing outputs.
import json
import re

def bypass(work, root, run, args, native):
    names=[]
    def inject(m):
        name=m[1]
        names.append(name)
        return m[0]+f'''
        if super::skip({len(names)}) {{ return Ok(Default::default()) }}
'''
    binding=re.sub(r'^pub fn (wh_\w+)\(.*\{',inject,(work/'abi/host.rs').read_text(),flags=re.M)
    prefix='''
#[cfg(target_arch="wasm32")]
fn skip(i:u32)->bool{
    #[link(wasm_import_module="control")]
    extern "C" {fn bypass(index:u32)->u32;}
    unsafe{bypass(i)!=0}
}
#[cfg(not(target_arch="wasm32"))]
fn skip(i:u32)->bool{std::env::var("OMIT").ok()==Some(i.to_string())}
'''
    (work/'control.rs').write_text(prefix+binding)
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=kbridge','-O','-Cpanic=abort',
        '--target','wasm32-unknown-unknown','control.rs','-o','libcontrol.rlib')
    run('rustc',*args,'store/web-host/src/lib.rs','--extern','kbridge=libcontrol.rlib','-Clink-arg=host.o','-o','control.wasm')
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=kbridge','-O','control.rs','-o','libnative.rlib')
    probe='''
#[path="store/web-host/src/debt.rs"] mod debt;
use exact_store_api::{Batch, Operation};
fn main(){
 let batch=Batch::new([Operation::Put(vec![1],vec![2;128])]).unwrap();
 let opts=exact_store_web::Options::default();
 println!("{} {}",debt::rate(34500000),debt::share(&batch,&opts));
}
'''
    (work/'probe.rs').write_text(probe)
    run('rustc',*native,'probe.rs','--extern','kbridge=libnative.rlib','-L.','-lstatic=wh','-o','probe')
    baseline=run('./probe')
    controls={}
    for i,name in enumerate(names,1):
        if name in ['wh_share','wh_entry','wh_rate']:
            assert run('env',f'OMIT={i}','./probe')!=baseline
        else:controls[name]=i
    output=run('node',root/'oracle/worker.mjs',json.dumps(controls))
    data=json.loads(output)
    assert data['refused']==len(controls),data
    return names
