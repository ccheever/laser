"""Intervene on actual return values in a private copy of the generated bindings."""
from pathlib import Path
import os, re, subprocess
from jobs import section

def instrument(work,names):
    bindings=(work/'abi/products.rs').read_text()
    for name in names:
        symbol='at_'+name
        body=bindings.index('pub fn '+symbol+'(')
        end=bindings.index('    Ok(out_ret)',body)
        fault='out_ret ^= 16;'
        if name.startswith('build_resident') or name in ['prebuild','prebuild_resident']:
            fault='out_ret ^= 1;'
        if name=='build_at': fault='out_ret ^= 4;'
        if name=='products_inputs': fault='out_ret=2;'
        if name=='products_manifest': fault='if out_ret>0 { d[(out_ret-1) as usize] ^= 1; }'
        if name in ['product_directory','prebuild_ibex_carrier']: fault='if out_ret>0 { dst[0] ^= 1; }'
        marker='    if std::env::var("ALTER_RETURN").as_deref()==Ok("'+name+'") { '+fault+' }\n'
        bindings=bindings[:end]+marker+bindings[end:]
    (work/'probe_bindings.rs').write_text(bindings)

def check_altered(work,cmd,child,name,expected,trace):
    trace.unlink(missing_ok=True)
    p=subprocess.run(cmd,env=dict(child,ALTER_RETURN=name),cwd=work,capture_output=True,text=True,timeout=60)
    assert 'at_'+name in trace.read_text().splitlines(),name
    if p.returncode==0 and p.stdout==expected:
        raise ValueError('entry discarded its K answer: '+name)

def build_probe(work,tree):
    # Use the same provider doubles and the exact compiled overlay snippets.
    jobs=(work/'jobs.rs').read_text()
    lib=work/'overlay/apple/tool/src/build.rs'
    linked=lib.read_text()
    ref=(Path(tree)/'apple/tool/src/build.rs').read_text()
    product=Path('oracle/adapter/products.rs').read_text()
    preparation=section(linked,'use products::k;', 'pub(crate) use catalogue')+section(linked,'pub fn prebuild_resident()', 'include!("build/archive_recipes.rs")')
    names=re.findall(r'pub(?:\(crate\))? fn (\w+)\(',preparation+section(linked,'pub(crate) fn build_preparing(', 'fn build_at('))
    assert set(names)=={'prebuild','prebuild_resident','prebuild_ibex_carrier','build_preparing'}
    names+=['build_at']
    instrument(work,names+['products_inputs','products_manifest'])
    base=jobs[:jobs.index('fn inspect(')]+section(jobs,'mod catalogue {','pub fn prebuild(')
    access=section(product,'pub(super) fn bytes(', 'fn path(')+section(product,'pub(super) fn default_app()', 'fn finish(')
    shared='''
    type Product=u32;
    fn app_product_at(_:Options,(app,p):(&str,&Path),t:bool,u:bool,_:Option<()>,a:BuildAction<'_>,_:Option<()>)->Result<Product>{
        assert!(matches!(a,BuildAction::PrepareAndLink(_)));
        println!("{app} {} {t} {u}",p.display()); Ok(12)
    }
    '''
    args=section(jobs,'fn inspect(', '    let compile_only')
    initial=section(linked,'let own_tag = match action','let mut own=core_product')
    initial+=' (compile_only as u32)<<2 | (qualify_origin as u32)<<3 | (unpublished as u32)<<4 }'
    driver=base+shared+'mod products {use super::*; pub mod k {include!("probe_bindings.rs");}\n'+access+'}\n'
    driver+='mod reference {use super::*;'+section(jobs,'pub fn prebuild(', 'struct App(')+section(ref,'pub(crate) fn build_preparing(', 'fn build_at(')+section(jobs,'fn inspect(', 'fn fixtures(').replace('fn inspect(', 'pub fn inspect(')+'}\n'
    driver+=preparation+section(linked,'pub(crate) fn build_preparing(', 'fn build_at(')+args+initial
    source=Path('oracle/adapter/inputs.rs').read_text()
    bridge=section((work/'overlay/apple/tool/src/build/product_inputs.rs').read_text(),'mod k { use super::Result;', 'pub fn check_plan(')
    driver+='''
mod contract {
    pub struct Manifest;
    impl Manifest {
        pub fn read_with_source(_: &std::path::Path)->super::Result<(Self,Vec<u8>)>{
            Ok((Self,br#"{"worlds":{"x":"p"},"apple":{"launchLink":false,"twoFingerWorlds":["x"]}}"#.to_vec()))
        }
    }
}
mod input { use std::collections::BTreeMap;
'''+source+bridge+'}\n'
    calls={
      'prebuild':'prebuild(false)?; prebuild(true)?;',
      'prebuild_resident':'prebuild_resident()?;',
      'prebuild_ibex_carrier':'prebuild_ibex_carrier(true)?;',
      'build_preparing':'build_preparing(Options{simulator:false,development:false,reference:false},Path::new("app"),|_|Ok(PathBuf::new()))?;',
      'build_at':'for a in 0..12 { for b in 0..32 { println!("{}",inspect(a,b)&28); } }'
    }
    for key,body in calls.items():
        callee='inspect' if key=='build_at' else key
        driver+='\nfn probe_'+key+'(stock:bool)->Result<()> { if stock {'+body.replace(callee+'(','reference::'+callee+'(')+'} else {'+body+'} Ok(()) }'
    driver+='''fn main()->Result<()> {
        let stock=std::env::var_os("BYPASS").is_some();
        match std::env::args().nth(1).unwrap().as_str() {
    '''+''.join('"'+name+'"=>probe_'+name+'(stock),' for name in names)+'''
        "acquire"=>{
            let (_,_,s)=input::acquire(Path::new("app/contract"))?;
            println!("{} {:?} {:?} {:?}",s.launch(),s.first(),s.contacts(),s.for_link());
            Ok(())
        }
        _=>unreachable!()
        }
    }'''
    (work/'build_probe.rs').write_text(driver)
    subprocess.run(['rustc','--edition=2021','--cfg','test','build_probe.rs','-L','.','-lstatic=products'],cwd=work,check=True)
    trace=work/'build_probe.calls'
    env=dict(os.environ,PRODUCTS_TRACE=str(trace))
    for key in ['BYPASS','ALTER_RETURN']: env.pop(key,None)
    for name in names:
        cmd=['./build_probe',name]
        trace.unlink(missing_ok=True)
        expected=subprocess.check_output(cmd,cwd=work,env=dict(env,BYPASS='1'),text=True)
        assert not trace.exists(),name
        assert subprocess.check_output(cmd,cwd=work,env=env,text=True)==expected
        check_altered(work,cmd,env,name,expected,trace)
    cmd=['./build_probe','acquire']
    expected='false Some("x") ["x"] {"x": "p"}\n'
    assert subprocess.check_output(cmd,cwd=work,env=env,text=True)==expected
    for name in ['products_inputs','products_manifest']:
        check_altered(work,cmd,env,name,expected,trace)
    return dict(early_returns_refused=names,altered_returns_detected=names+['products_inputs','products_manifest'])
