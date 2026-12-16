"""Compare the public package function and its actual adapter in four Rust modes."""
from stage import work,tree,oracle
from adapter.wrapper import checked
import re

def overflow(run):
    text=(tree/'contract/lower/src/theme/packages.rs').read_text()
    # Copy only the reference into a test module. The K library has
    # already built without any Rust source or generated K tables.
    constants=re.findall(r'^(?:pub\(crate\) )?const (?:LINE|BAND): .*?;',text,re.M)
    assert len(constants)==2
    def function(src):
        return re.search(r'^pub fn banded\(.*?^}',src,re.M|re.S)[0]
    test='include!("abi/design.rs");\nmod reference {\n'+'\n'.join(constants)+'\n'+function(text)+'\n}\n'
    test+=function((oracle/'adapter/packages.rs').read_text())+'\n'
    test+='''
fn observed(f: fn(usize,u32)->u32,b:usize,l:u32) -> Result<u32,String> {
    std::panic::catch_unwind(|| f(std::hint::black_box(b),std::hint::black_box(l)))
        .map_err(|x| match x.downcast_ref::<&str>() {
            Some(s) => s.to_string(),
            None => x.downcast_ref::<String>().unwrap().clone(),
        })
}
fn main(){
    std::panic::set_hook(Box::new(|_| {}));
    let (mut count,mut panics)=(0,0);
    for b in [0,255,256,3839,3840,4095,4096,usize::MAX] {
        for l in [0,1,1048575,1048576,0xefffffff,0xf0000000,u32::MAX] {
            let expected=observed(reference::banded,b,l);
            assert_eq!(expected,observed(banded,b,l),"{b} {l}");
            count+=1;
            panics+=u32::from(expected.is_err());
        }
    }
    println!("{count} {panics}");
}
'''
    (work/'modes.rs').write_text(test)
    results={}
    for debug in ('yes','no'):
        for check in ('yes','no'):
            key='debug_'+debug+'_overflow_'+check
            args=['rustc','--edition=2021','-O','-C','debug-assertions='+debug,'-Coverflow-checks='+check]
            if checked(args): args.extend(['--cfg','design_checked'])
            run('compile_'+key,args+['modes.rs','-Lnative=.','-lstatic=design','-o','modes'])
            count,panics=map(int,run(key,['./modes']).split())
            assert count and (panics>0)==(check=='yes')
            results[key]=dict(compared=count,panics=panics)
    print('Rust package overflow modes',results,flush=True)
    return results
