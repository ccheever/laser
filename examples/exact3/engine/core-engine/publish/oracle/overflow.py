"""Exercise the installed work expressions under independent rustc switches."""
from run import work, abi, engine, run
from adapter.install import publish
import json

stock=(engine/'src/publish.rs').read_text()
adapted=publish(stock)
def block(src,start,end):
    lo=src.index(start)
    return src[lo:src.index(end,lo)]
native=block(adapted[adapted.index('let prior=if k::ce_publish_base'):],'let mut counts=[0;3];','\n        });')
default=block(adapted[adapted.index('ce_publish_work(true'):],'let mut counts=[0;3];','\n        });')
original=block(stock,'c.bytes_copied += 2 * bytes;','\n        });')
previous=block(stock,'c.entries_compared += entries + held.map_or','\n        });')
assert 'ce_publish_work(true' in native and 'ce_publish_work(false' in default
def plain(text):
    return text.replace('self.view.last.is_some()', 'true').replace('self.view.scene.based()', 'true').replace('held.is_some()', 'true').replace(
        'held.map_or(0,|t|publication::extent(t).0)','held').replace(
        'held.map_or(0, |t| publication::extent(t).0)','held').replace('self.view.held.0','held')

driver='''
#[allow(dead_code)]
mod k {include!("abi/publish.rs");}
#[derive(Debug,Default,PartialEq)]
struct Work { bytes_copied:u64, entries_compared:u64, whole_projections:u64 }
fn sample(port:bool,native:bool,entries:u64,bytes:u64,held:u64,seed:u64)->(bool,Work){
    let mut c=Work{bytes_copied:seed,entries_compared:seed,whole_projections:seed};
    let (based,cached,prior)=(true,true,0u64);
    let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
        if port {
            if native { PORT_NATIVE } else { PORT_DEFAULT }
        } else if native { STOCK_NATIVE } else { STOCK_DEFAULT }
    })).is_err();
    (panic,c)
}
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut trials=0;
    let mut panics=0;
    for native in [false,true] {
        for entries in [0,1,2,u64::MAX-1,u64::MAX] {
            for bytes in [0,1,u64::MAX/2,u64::MAX/2+1,u64::MAX] {
                for held in [0,1,2,u64::MAX] {
                    for seed in [0,1,u64::MAX] {
                        let expected=sample(false,native,entries,bytes,held,seed);
                        assert_eq!(expected,sample(true,native,entries,bytes,held,seed));
                        trials+=1;
                        if expected.0 {panics+=1;}
                    }
                }
            }
        }
    }
    println!("{trials} {panics}");
}
'''
original=original[:original.index('let held')]+original[original.index('c.entries_compared'):]
driver=driver.replace('PORT_NATIVE',plain(native)).replace('PORT_DEFAULT',plain(default)).replace(
    'STOCK_NATIVE',original).replace('STOCK_DEFAULT',plain(previous))
path=work/'overflow.rs'
path.write_text(driver)
info=[]
for checks in ['yes','no']:
    for debug in ['no','yes']:
        out=work/'overflow'
        run('rustc','--edition=2021','-O','-C','overflow-checks='+checks,
            '-C','debug-assertions='+debug,path,'-L',abi,'-lstatic=publish','-o',out)
        trials,panics=map(int,run(out).split())
        assert trials==600 and (panics>0)==(checks=='yes')
        info.append(dict(overflow_checks=checks,debug_assertions=debug,matched=trials,panics=panics))
(work/'overflow.json').write_text(json.dumps(info,indent=2)+'\n')
