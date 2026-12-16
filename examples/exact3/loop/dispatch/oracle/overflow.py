"""Exercise the pin's counter fold with independent rustc profile switches."""
from pathlib import Path
import os,json,re
import check as c

def run(tree,work):
    source=(tree/'loop/src/hourly.rs').read_text()
    fields=source.split('pub struct DispatchWork {',1)[1].split('}',1)[0].replace('#[serde(default)]','')
    names=re.findall(r'pub (\w+): u64',fields)
    assert len(names)==8
    reference=source.split('dispatch_work: commands.iter().fold(',1)[1].split('}),\n        workers,',1)[0]
    adapter=Path('oracle/adapter/record.rs').read_text().split('pub(super) fn charges(',1)[1]
    program='''#[allow(unused_imports,dead_code)] mod binding { include!("abi/dispatch.rs"); }
use binding::ffi::lo_dispatch_charges;
#[derive(Default,Debug,PartialEq,Eq)]
struct DispatchWork { FIELDS }
#[derive(Default,Debug,PartialEq,Eq)]
struct Command { dispatch_work:DispatchWork }
fn hit(_: &str){}
fn original(commands:&[Command])->DispatchWork {
    commands.iter().fold(REFERENCE})
}
fn charges(ADAPTER
fn main(){
    let checked=std::env::args().nth(1).unwrap()=="yes";
    for i in 0..8 {
        let mut commands=[Command::default(),Command::default()];
        match i { MATCH _=>unreachable!() }
        let snapshot=format!("{commands:?}");
        let rust=std::panic::catch_unwind(||original(&commands));
        let k=std::panic::catch_unwind(||charges(&commands));
        assert_eq!(checked,rust.is_err());
        assert_eq!(checked,k.is_err());
        assert_eq!(rust.ok(),k.ok());
        assert_eq!(snapshot,format!("{commands:?}"));
    }
    println!("8 counters");
}
'''
    arms=''.join(f'{j}=>{{commands[0].dispatch_work.{key}=u64::MAX;commands[1].dispatch_work.{key}=2;}},' for j,key in enumerate(names))
    graph=work/'records'
    (graph/'overflow.rs').write_text(program.replace('FIELDS',fields).replace('REFERENCE',reference).replace('ADAPTER',adapter).replace('MATCH',arms))
    results=[]
    for debug in ['yes','no']:
        for overflow in ['yes','no']:
            cmd=['rustc','--edition=2021','-O','-Cdebug-assertions='+debug,'-Coverflow-checks='+overflow,'overflow.rs','-L','.','-lstatic=dispatch']
            c.run(cmd,graph)
            output=c.run(['./overflow',overflow],graph)
            assert output.rstrip().endswith('8 counters')
            results.append(dict(command=' '.join(cmd),overflow=overflow,checked=8))
    Path('oracle/overflow.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
if __name__=='__main__': print(run(Path(os.environ['RUST_TREE']),c.work))
