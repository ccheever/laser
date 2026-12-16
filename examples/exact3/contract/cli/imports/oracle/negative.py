"""Exercise the identity-sensitive comparisons in the small Rust harnesses."""
import re
from group_runner import run, work, evidence

def controls():
    # Mutate only the disposable caller. Let the Rust control produce
    # the right answer directly and require a recorded K call as well.
    binding=(work/'abi/imports.rs').read_text()
    observed=re.sub(r'(let st = unsafe \{ laser_(cli_\w+)\(.*?;\n)',r'\1    crate::hit("\2");\n',binding)
    assert observed!=binding
    (work/'observed.rs').write_text(observed)
    witness='''
fn hit(name:&str){
    if std::env::var("EXPECT_ENTRY").as_deref()==Ok(name) {
        SEEN.store(true,std::sync::atomic::Ordering::Relaxed);
    }
}
static SEEN:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn main(){
    exercise();
    assert!(SEEN.load(std::sync::atomic::Ordering::Relaxed),"omitted K call");
}
'''
    recovery=(work/'recovery.rs').read_text()
    alternate=recovery.replace('b.join(result)','a.join(result)').replace('b.hides(&e)','a.hides(&e)')
    cases=[
        ('edits',['cli_apply_uses'],(work/'edits.rs').read_text().replace('got=apply(', 'got=original::apply(')),
        ('walk',['cli_read_relative'],(work/'walk.rs').read_text().replace('b=read_relative(', 'b=original::read_relative(')),
        ('recovery',['cli_refused_hides','cli_refused_join','cli_import_suppression'],alternate)]
    for name,entries,mutant in cases:
        original=(work/(name+'.rs')).read_text()
        assert original!=mutant
        for suffix,body in [('_called',original),('_bypass',mutant)]:
            target=name+suffix
            source=body.replace('abi/imports.rs','observed.rs').replace('fn main()', 'fn exercise()')+witness
            (work/(target+'.rs')).write_text(source)
            if name=='edits':
                args=['--edition=2024','-O',target+'.rs','-L','native=.','-l','static=imports','-o',target]
            else:
                args=[target+'.rs' if a==name+'.rs' else target if a==name else a
                      for a in (work/(name+'.args')).read_text().splitlines()]
            (work/(target+'.args')).write_text('\n'.join(args)+'\n')
            run(2,target+'_build',['rustc','@'+target+'.args'])
            for entry in entries:
                result=run(2,entry+suffix,['./'+target],exits=(0,) if suffix=='_called' else (101,),
                           EXPECT_ENTRY=entry)
                if suffix=='_bypass': assert 'omitted K call' in result

def diagnostic_controls():
    import json
    from group_runner import laser
    source=(work/'replay.lsrk').read_text()
    for name,old,new in [
        ('change_id','phase: 0,id:,message:', 'phase: 0,id: id+1,message:'),
        ('omit_push','if not cli_diagnostic_push(edit rows:,batch:,row:): return false','if dst.len==0: return false')
    ]:
        assert source.count(old)==1
        # Keep imports live in the omitted-operation trial.
        if name=='omit_push':
            new='if dst.len==0 and not cli_diagnostic_push(edit rows:,batch:,row:): return false'
        (work/(name+'.lsrk')).write_text(source.replace(old,new))
        data=json.loads(run(2,name,[laser,'test',name+'.lsrk','--json'],exits=(1,)))
        assert data['failed'] and any(t['name']=='test_cli_import_helpers' and t['status']=='failed'
                                      for t in data['entries'][0]['tests'])

def graph_controls():
    # Match all loader outputs in the bypass too. A value comparison
    # alone cannot reject Rust returning exactly the right file set.
    binding=(work/'abi/fix_walk.rs').read_text()
    recorded,n=re.subn(r'(let st = unsafe \{ laser_cli_reached_with_fixes\(.*?;\n)',r'\1    crate::HIT.store(true,std::sync::atomic::Ordering::Relaxed);\n',binding)
    assert n==1
    (work/'fix_observed.rs').write_text(recorded)
    core=(work/'fix_walk.rs').read_text().replace('abi/fix_walk.rs','fix_observed.rs')
    core+='\nstatic HIT:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);\n'
    call='let (seen,write)=g.reached_with_fixes(reached);'
    assert core.count(call)==1
    stock='''let seen:Vec<_>=(0..n).map(|i|u8::from(expected.contains(&i))).collect();
        let write:Vec<_>=g.fixes.iter().map(|f|u8::from(expected.contains(&f.unit) &&
            !f.lines.is_empty() && g.sources.origins[f.unit]==Origin::App && f.path.starts_with(root))).collect();'''
    tail='assert!(HIT.load(std::sync::atomic::Ordering::Relaxed),"omitted K call");'
    core=core.replace('if !record {println!',tail+'\n    if !record {println!')
    for arm,body in [('called',core),('bypass',core.replace(call,stock))]:
        name='fix_'+arm
        (work/(name+'.rs')).write_text(body)
        run(2,name+'_build',['rustc','--edition=2024','-O',name+'.rs','-L','native=.','-l','static=fix_walk','-o',name])
        result=run(2,name,['./'+name,'1000'],exits=(0,) if arm=='called' else (101,))
        if arm=='bypass': assert 'omitted K call' in result
