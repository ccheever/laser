"""Instrument only the scratch ABI after each successful native return."""
from pathlib import Path
import os, subprocess

# Each entry has an early exit and a post-call substitution control.
entries={
    'string':('string("a\\n水")',1),
    'ty':('ty(&contract_types::Ty::Number)',2),
    'emit_checked':('emit_checked(&checked,"app").unwrap()',35),
    'lean':('lean(&src,"app").unwrap()',35),
    'lean_plain':('lean_plain(&src,"app").unwrap()',36),
    'lean_components':('lean_components(&src,"app").unwrap()',37),
    'lean_path':('lean_path(path,"app").unwrap()',35),
    'lean_path_plain':('lean_path_plain(path,"app").unwrap()',36),
    'lean_components_path':('lean_components_path(path,"app").unwrap()',37),
    'shared_expressions':('shared_expressions(&sharing,None).unwrap()',38),
}
def instrument(work,adapter):
    bridge=(work/'abi/proof.rs').read_text()
    for key,bit in [('cli_string','1'),('cli_ty','2'),('cli_proof_advance','3'),('cli_proof_render','op')]:
        start=bridge.index('pub fn '+key+'(')
        at=bridge.index('    Ok(out_ret)',start)
        assert 'LaserError::from_status(st)?;' in bridge[start:at] and '\n}' not in bridge[start:at]
        hook=f'    crate::TRACE.fetch_or(1u64 << {bit},std::sync::atomic::Ordering::SeqCst);\n'
        # Perturb the first payload byte only after a successful write.
        # A shared pair starts with two little-endian lengths.
        if key!='cli_proof_advance':
            offset='if op==38 {8} else {0}' if key=='cli_proof_render' else '0'
            hook+=f'''    if crate::MARK.load(std::sync::atomic::Ordering::SeqCst) && out_ret>0 {{
        dst[{offset}]=b'~';
    }}
'''
        bridge=bridge[:at]+hook+bridge[at:]
    (work/'abi/bridge.rs').write_text(bridge+'''
pub mod queries;
pub static MARK:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub static TRACE: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
''')
    source=(adapter/'lean.rs').read_text()
    # Stock Debug output for the fixed probes consists of Rust string
    # literals and an array of string pairs. Keep these only in scratch.
    stock=(work/'stock-hits.log').read_text().splitlines()
    assert len(stock)==len(entries)
    for i,name in enumerate(entries,1):
        at=source.index('{',source.index('pub fn '+name+'('))+1
        end=source.index('\n}',at)
        early='Default::default()' if i<=2 else 'Ok(Default::default())'
        value=stock[i-1]
        if name=='shared_expressions':
            value=f'{value}.into_iter().map(|(a,b)|(a.to_owned(),b.to_owned())).collect()'
        else:
            value=f'{value}.to_owned()'
        if i>2: value=f'Ok({value})'
        source=source[:at]+f'''
    let fault=BYPASS.load(std::sync::atomic::Ordering::SeqCst);
    if fault=={i} {{return {early}}}
    let actual=(|| {{{source[at:end]}
    }})();
    if fault=={i+len(entries)} {{return {value}}}
    actual'''+source[end:]
    return source+'''
#[doc(hidden)]
pub fn proof_mark(on:bool){k::MARK.store(on,std::sync::atomic::Ordering::SeqCst)}
#[doc(hidden)]
pub static BYPASS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[doc(hidden)]
pub fn proof_hits()->u64{k::TRACE.swap(0,std::sync::atomic::Ordering::SeqCst)}
'''

def probe(dest,work,env,stage):
    src='''use contract::lean::*;
fn main(){
 let path=std::path::Path::new("semantics/corpus/counter.contract");
 let src=std::fs::read_to_string(path).unwrap();
 let sharing=std::fs::read_to_string("semantics/corpus/components/prop-sharing.contract").unwrap();
 let file=contract_syntax::parse(&src).unwrap();
 let checked=contract_types::check_all(&file,false,contract_lower::tags::style,None).unwrap();
'''
    if stage=='adapt':
        src+=' BYPASS.store(std::env::args().nth(1).map_or(0, |v|v.parse().unwrap()),std::sync::atomic::Ordering::SeqCst);\n'
    for i,(name,(expr,bit)) in enumerate(entries.items(),1):
        if stage=='stock':
            src+=' println!("{:?}",'+expr+');\n'
            continue
        mask=(1<<bit)|(8 if bit>3 else 0)
        field='[0].0' if name=='shared_expressions' else ''
        src+=f''' {{
    proof_hits();
    let original={expr};
    println!("{{:?}}",original);
    assert_eq!(proof_hits() & {mask},{mask},"missed {name}");
    proof_mark(true);
    let marked={expr};
    proof_mark(false);
    assert_eq!(proof_hits() & {mask},{mask},"missed {name}");
    let mut expected=original.clone();
    expected{field}.replace_range(..1,"~");
    assert!(marked==expected && marked!=original,"discarded K result {name}");
 }}
'''
    path=dest/'contract/cli/examples/proof_hits.rs'
    path.parent.mkdir(exist_ok=True)
    path.write_text(src+'}\n')
    options=dict(os.environ,CARGO_TARGET_DIR=str(dest/'target'),CARGO_PROFILE_DEV_DEBUG='0')
    options.update(env)
    command=['cargo','run','--offline','--locked','--quiet','-p','contract','--example','proof_hits']
    try:
        log=work/(stage+'-hits.log')
        with log.open('wb') as out,(work/(stage+'-hits.err')).open('wb') as err:
            result=subprocess.run(command,cwd=dest,env=options,stdout=out,stderr=err)
        data=log.read_bytes()
        ok=result.returncode==0 and len(data.splitlines())==len(entries) and data==(work/'stock-hits.log').read_bytes()
        rejected=[]
        replaced=[]
        if ok and stage=='adapt':
            binary=dest/'target/debug/examples/proof_hits'
            for i,name in enumerate(entries,1):
                for offset,kind,reason,found in [(0,'bypass','missed ',rejected),
                        (len(entries),'replace','discarded K result ',replaced)]:
                    fault=subprocess.run([binary,str(i+offset)],cwd=dest,env=options,capture_output=True)
                    (work/(kind+'-'+name+'.log')).write_bytes(fault.stderr)
                    if fault.returncode==0 or (reason+name).encode() not in fault.stderr: continue
                    if offset and fault.stdout.splitlines()!=data.splitlines()[:i]: continue
                    found.append(name)
            ok=rejected==replaced==list(entries)
        return dict(code=0 if ok else result.returncode or 1,command=' '.join(command),
                    count=len(data.splitlines()),bypasses_rejected=rejected,replacements_rejected=replaced)
    finally:
        path.unlink()
