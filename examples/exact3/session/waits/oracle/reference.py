import os,re,json,subprocess
from pathlib import Path
from check import d,env,laser,run,commands

def rustc(rust,log,source,name):
    args=['rustc','--edition=2021','-Awarnings',str(source)]
    dirs=set()
    used={'exact_session','contract','contract_syntax','exact_plan','exact_core_route','exact_core_eval','exact_plan_observe','serde_json','exact_session_host'}
    for l in log.splitlines():
        if not l.startswith('{'):continue
        row=json.loads(l)
        for f in row.get('filenames',[]):
            dirs.add(str(Path(f).parent))
            lib=row['target']['name']
            if f.endswith('.rlib') and lib in used:
                args+=['--extern',lib+'='+f]
                used.remove(lib)
    assert not used,used
    args+=['-Ldependency='+p for p in sorted(dirs)]
    args+=['-Lnative='+str(d),'-o',str(d/name)]
    flags=d/(name+'.flags')
    flags.write_text('\n'.join(args[1:])+'\n')
    run('rustc','@'+str(flags),cwd=rust)

def harvest(rust,adapted=False):
    a='adapter' if adapted else 'original'
    env['CARGO_MANIFEST_DIR']=str(rust/'session')
    tests=(rust/'session/src/observed_tests.rs').read_text()
    for i,contract in enumerate(re.findall('contract::compile\\(\\s*r#"(.*?)"#,\n    \\)',tests,re.S)):
        (d/f'fixture{i}').write_text(contract)
    parts=['pub use exact_session::api;']
    for module in (['wait_wire','wait_eval'] if adapted else [])+['condition','observed']:
        src=(rust/'session/src'/(module+'.rs')).read_text().replace('//!','//')
        if module=='observed':
            # Exercise the original private derive helper on a real Plan.
            lookup=('let i=k::ses_wait_derive(&derives(p),name.as_bytes()).unwrap(); (i!=u32::MAX).then_some(i as usize)'
                    if adapted else 'derive(p,name).ok()')
            src+='\npub fn lookup(p:&exact_plan::Plan,name:&str)->Option<usize>{'+lookup+'}\n'
        if module=='condition':
            src+='\npub fn checked(app:&Path,x:&str,b:bool)->Result<Until,String>{compile_checked(app,x,b)}\n'
        parts.append('mod '+module+' {\n'+src+'\n}')
    parts.append('mod columns {\n'+Path('vendor/observe/oracle/adapter/wire.rs').read_text()+'\n}')
    cases=Path('oracle/cases.rs').read_text()
    if adapted:
        parts.append(Path('oracle/damaged.rs').read_text())
        cases=cases.replace('fn main() {','fn main() {if std::env::var_os("WAIT_GENERATE").is_some(){damaged();return;}')
    parts.append(Path('oracle/workload.rs').read_text())
    mode='false' if adapted else 'true'
    cases=cases.replace('fn main() {','fn main() {if let Ok(n)=std::env::var("WAIT_TRIALS"){generated_waits('+mode+',n.parse().unwrap());return;}')
    parts.append(Path('oracle/file_cases.rs').read_text())
    cases=cases.replace('fn main() {','fn main() {if std::env::var_os("WAIT_FILES").is_some(){file_cases();return;}')
    parts.append(cases)
    source=d/(a+'.rs')
    source.write_text('\n'.join(parts))
    log=run('cargo','build','--offline','--locked','-p','exact-session','--message-format=json',cwd=rust)
    rustc(rust,log,source,a)
    images=d/(a+'.images')
    images.unlink(missing_ok=True)
    env['WAIT_IMAGES']=str(images)
    try: data=run(d/a,cwd=rust)
    finally: del env['WAIT_IMAGES']
    env['WAIT_FILES']='1'
    try: (d/(a+'.files')).write_text(run(d/a,cwd=rust))
    finally: del env['WAIT_FILES']
    (d/(a+'.jsonl')).write_text(data)
    return data

if __name__=='__main__':
    rust=Path(env['RUST_TREE'])
    print(len(harvest(rust)))

def generated(rust):
    text=(rust/'session/src/condition.rs').read_text()
    (d/'operands.rs').write_text(text[text.index('fn operands('):text.index('/// Whether')])
    # Reuse the unmodified insertion and collision logic with parsed app fixtures.
    body=text[text.index('    let next = parsed'):text.index('    let plan = contract::compile_path_source')]
    (d/'augment.rs').write_text('fn augment(source:&str,parsed:&contract_syntax::File,expressions:&[String])->Result<(String,Vec<String>),String>{\n'+body+'    Ok((augmented,names))\n}\n')
    fields=(d/'original.flags').read_text().splitlines()
    args=[s for s in fields if s.startswith('-Ldependency=')]
    for lib in ['contract_syntax','exact_plan','contract','exact_plan_observe']:
        args+=['--extern',next(s for s in fields if s.startswith(lib+'='))]
    args+=['-O','--edition=2021','-Lnative='+str(d),'-lstatic=waits',str(Path('oracle/generated.rs').resolve()),'-o',str(d/'generated')]
    flags=d/'generated.flags'
    flags.write_text('\n'.join(args)+'\n')
    run('rustc','@'+str(flags))
    counts=json.loads(run(d/'generated'))
    assert set(counts)=={'operands','utf8','typed','table_checks','bytecode','source','augment'}
    assert min(counts.values())>=1000000
    return counts

def workload(w,adapted):
    env['WAIT_TRIALS']='1000000'
    try: result=json.loads(run(d/('adapter' if adapted else 'original'),cwd=w))
    finally: del env['WAIT_TRIALS']
    for name in ['derive','paths','observed']:
        assert result[name]['trials']>=1000000
    return result


# Binding to observe and arguments for the real, original Rust substitution.
PROBES={
    'compile':('ses_wait_read','app,expression'),
    'compile_checked':('ses_wait_read','app,expression,boolean'),
    'values':('ses_values','until,answer'),
    'observation':('ses_observation','expression,v'),
    'presented':('ses_wait_revisions','engine,applied,presented,wanted,hostless'),
    'evaluate':('ses_evaluate','until,answer'),
    'paths':('ses_wait_paths','bytes,names'),
    'paths_table':('ses_wait_paths','bytes,names'),
    'observed':('ses_observed','bytes,names,paths,values'),
}

def instrument(src):
    # Use a private copy of the exact generated ABI. Count only successful
    # returns from exported wait functions, never entry into an adapter.
    bindings=(d/'waits.rs').read_text()
    # The ffi call contains nested slice initializers. Split at function
    # boundaries instead of depending on their printed layout.
    def mark(m):
        symbol=m[2]
        code=m[1]+f'crate::calls::hit("{symbol}");'
        if symbol=='ses_wait_paths':
            # Successful nonempty paths become a valid empty result.
            when,change='out_ret>0 && out_ret>>32==0','out_ret=0;'
        elif symbol=='ses_observed':
            # Remove live bindings without changing the success status.
            when='out_ret==0 && bindings.iter().any(|&v|v!=u32::MAX)'
            change='bindings.fill(u32::MAX);'
        elif symbol in ('ses_wait_source','ses_values','ses_wait_revisions','ses_observation','ses_evaluate'):
            when,change='out_ret>>32==0','dst[0]=33; out_ret=0x500000001;'
        else:
            return code
        return code+f'if crate::calls::change("{symbol}") && {when} {{ {change} crate::calls::hit("altered"); }}'
    pattern=r'(?ms)(^pub fn (ses_\w+)\((?:(?!^pub fn ).)*?LaserError::from_status\(st\)\?;)'
    bindings=re.sub(pattern,mark,bindings)
    for symbol,_ in PROBES.values():
        assert f'crate::calls::hit("{symbol}");' in bindings,symbol
    (d/'traced.rs').write_text(bindings)
    old='pub use exact_plan_observe::k;'
    assert src.count(old)==1
    return src.replace(old,'pub mod k { include!(concat!(env!("OUT_DIR"), "/traced.rs")); }')

def bypass():
    src=instrument((d/'adapter.rs').read_text())
    entries=set()
    for path in ('condition','observed'):
        adapter=Path('oracle/adapter',path+'.rs').read_text()
        entries.update(re.findall(r'^pub(?:\(crate\))? fn (\w+)\(',adapter,re.M))
    assert entries|{'compile_checked'}==set(PROBES),entries
    for name,(symbol,args) in PROBES.items():
        pattern=r'(?m)^((?:pub(?:\(crate\))? )?fn '+name+r'\([^{}]*?\) -> Result<[^{}]*?> \{)'
        module='control_observed' if name in ('paths','paths_table','observed') else 'control_condition'
        method='checked' if name=='compile_checked' else name
        control=f'crate::{module}::{method}({args})'
        target='ses_wait_source' if symbol=='ses_wait_read' else symbol
        loan=','.join(a+'.clone()' if a in ('answer','v') else a for a in args.split(','))
        def wrap(m):
            # The discard control runs the entire adapted body first.
            # Only the public return value comes from the untouched Rust.
            real=m[1].replace('fn '+name+'(', 'fn port_'+name+'(')
            return m[1]+f"""
    let _scope=crate::calls::enter("{name}","{target}");
    if std::env::var("SKIP_WAIT").as_deref()==Ok("{name}") {{return Err("skipped K".into());}}
    if crate::calls::substitute("{name}") {{return {control};}}
    if crate::calls::discard("{name}") {{
        let _ignored=port_{name}({loan});
        crate::calls::hit("discarded");
        return {control};
    }}
    port_{name}({args})
}}
"""+real
        src,n=re.subn(pattern,wrap,src)
        assert n==1,(name,n)
    src=src.replace('let result = condition::checked(app, x, boolean);',
                    'let result = if boolean {condition::compile(app,x)} else {condition::checked(app,x,boolean)};')
    revs=[]
    for line in Path('oracle/revisions.tsv').read_text().splitlines():
        a,b,c,w,h,tag,text=line.split('\t')
        revs.append(f'let r=condition::presented({a},{b},{c},{w},{h});println!("{{}}\\t{{}}",if r.is_ok(){{0}}else{{5}},r.unwrap_or_else(|s|s));')
    src=src.replace('fn main() {','fn main() {let _record=calls::Record;'+'\n'.join(revs),1)
    src+='\n'+Path('oracle/calls.rs').read_text()
    for module in ('condition','observed'):
        body=Path(env['RUST_TREE'],'session/src',module+'.rs').read_text().replace('//!','//')
        if module=='condition':
            body=body.replace('crate::observed::','crate::control_observed::')
            body+='\npub fn checked(app:&Path,x:&str,b:bool)->Result<Until,String>{compile_checked(app,x,b)}\n'
        else:
            body+=r"""
pub fn paths_table(bytes:&[u8],names:&[u8])->Result<Vec<String>,String>{
    let offset=|i:usize|u32::from_le_bytes(names[i..i+4].try_into().unwrap()) as usize;
    let labels=(4..offset(0)).step_by(4).map(|i|std::str::from_utf8(&names[offset(i-4)..offset(i)]).unwrap().to_owned()).collect::<Vec<_>>();
    paths(bytes,&labels)
}
"""
        src+='\nmod control_'+module+' {\n'+body+'\n}\n'
    (d/'skipped.rs').write_text(src)
    args=(d/'adapter.flags').read_text().splitlines()
    args[2]=str(d/'skipped.rs')
    args[-1]=str(d/'skipped')
    (d/'skipped.flags').write_text('\n'.join(args)+'\n')
    env['CARGO_MANIFEST_DIR']=str(d/'workspace/session')
    run('rustc','@'+str(d/'skipped.flags'),cwd=d/'workspace')
    expected=''.join(line.split('\t',5)[5]+'\n' for line in Path('oracle/revisions.tsv').read_text().splitlines())
    expected+=Path('oracle/cases.jsonl').read_text()
    def trial(key=None,name=None,discard=False):
        trace=d/'calls.json'
        trace.unlink(missing_ok=True)
        if key:env[key]=name
        if discard:env['DROP_WAIT']=name
        try: answer=run(d/'skipped',cwd=d/'workspace')
        finally:
            if key:del env[key]
            if discard:del env['DROP_WAIT']
        return answer,json.loads(trace.read_text())
    normal,counts=trial()
    assert normal==expected
    refused=[]
    for name in PROBES:
        actual,_=trial('SKIP_WAIT',name)
        assert actual!=expected and 'skipped K' in actual,name
        refused.append(name)
    substitutions={}
    for name in [*PROBES,'paths,observed','paths,paths_table,observed']:
        actual,trace=trial('RUST_WAIT',name)
        assert actual==expected,name
        changes={}
        for key in name.split(','):
            symbol=PROBES[key][0]
            before,after=counts.get(symbol,0),trace.get(symbol,0)
            assert before>after,(name,symbol,before,after)
            changes[symbol]=dict(normal=before,substitution=after)
        if name in ('compile','compile_checked'):
            for symbol in ('ses_wait_source','ses_wait_prepare','ses_wait_augment','ses_wait_resolve','ses_wait_freeze'):
                before,after=counts.get(symbol,0),trace.get(symbol,0)
                assert before>after,(name,symbol,before,after)
                changes[symbol]=dict(normal=before,substitution=after)
        substitutions[name]=changes
    effects={}
    for name,(symbol,_) in PROBES.items():
        altered,live=trial('CHANGE_WAIT',name)
        assert live.get('altered',0)>0 and altered!=expected, (name,'K result not used')
        restored,ignored=trial('CHANGE_WAIT',name,discard=True)
        assert ignored.get('altered',0)>0 and ignored.get('discarded',0)>0
        assert restored==expected and ignored[symbol]==counts[symbol], (name,'discard control')
        effects[name]=dict(binding='ses_wait_source' if symbol=='ses_wait_read' else symbol,
                           alterations=live['altered'],discarded=ignored['discarded'],
                           changed=altered!=normal,restored=restored==normal)
    return refused,substitutions,effects
