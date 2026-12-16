"""Observe successful K calls in a second binding, then skip and perturb each one."""
import os
import re
import json
import shutil
from pathlib import Path

TRACE = """
thread_local! {
    static SEEN: std::cell::RefCell<Vec<&'static str>> = Default::default();
    static ALTER: std::cell::Cell<&'static str> = std::cell::Cell::new("");
    static SKIP: std::cell::Cell<&'static str> = std::cell::Cell::new("");
}
pub fn take_calls() -> Vec<&'static str> { SEEN.with(|s|s.take()) }
pub fn alter(name:&'static str) { ALTER.with(|s|s.set(name)); }
pub fn omit(name:&'static str) { SKIP.with(|s|s.set(name)); }
"""

def trace(bindings):
    def instrument(m):
        prefix, name, body=m.groups()
        assert 'LaserError::from_status(st)?;' in body
        bypass=f'    if super::SKIP.with(|s|s.get()=="{name}") {{return Ok(Default::default());}}\n'
        record=f'LaserError::from_status(st)?; super::SEEN.with(|s|s.borrow_mut().push("{name}"));'
        # Perturb a successful call *after* it returned. Keep its status
        # intact when its answer is carried in the destination slice.
        change={
            'reason':'if out_ret>0 {dst[0]^=1;}',
            'build':'if out_ret>0 {source[0]^=1; words[1]^=1; pool[0]^=1;}',
            'env_build':'if ends[0]>0 {output[0]^=1;}',
            'assemble':'if out_ret>0 {dst[0]^=1;}',
            'effect':'if out_ret>>32!=0 {text[0]^=1;}',
            'generate':'if out_ret>0 {dst[0]^=1;}',
            'pascal':'if out_ret>0 {dst[0]^=1;}',
            'cells_digest':'result[0]^=1;',
            'digest':'result[0]^=1;',
            'unquote':'if out_ret>0 {dst[0]^=1;}',
            'rows_unpack':'dst[0]^=1;',
            'wire_row':'row[0]^=1;',
            'remaining':'out_ret=0;',
            'rows_step':'if out_ret!=u32::MAX {out_ret^=1;}',
            'icon_path':'out_ret=!out_ret;',
            'bit':'out_ret=!out_ret;',
        }.get(name,'out_ret^=1;')
        if name in {'reason','build','env_build','assemble','effect','section','codec_arg','digest','unquote','generate','pascal','cells_digest','rows_unpack','wire_row',
                    'rows_step','icon_path','bit','codec','width','row_width','wire',
                    'span','vocabulary','call','remaining','rows_length'}:
            record+=f' if super::ALTER.with(|s|s.get()=="{name}") {{{change}}}'
        return prefix+bypass+body.replace('LaserError::from_status(st)?;',record)
    return re.sub(r'(?ms)^(pub fn (?:plan_schema_|plan_(?=env_build)|base_(?=unquote\())(\w+)\([^\n]+\n)(.*?^})',instrument,bindings)+TRACE

def adapter_checks(run,work,rust,src,rustc):
    adapter=src/'oracle/adapter'
    shutil.copy(adapter/'projection.rs',work)
    flags=json.loads((work/'grammar_flags.json').read_text())
    for name in ['edges','grammar','bypass']:
        shutil.copy(src/'oracle'/(name+'.rs'),work)
    normal=['-L.','--extern=schema_rows='+str(work/'libschema_rows.rlib')]
    run(3,rustc,'--edition=2021','-O','edges.rs',*flags,*normal,'-o','edges')
    edges=run(3,'./edges')
    assert 'differences 0' in edges
    run(2,rustc,'--edition=2021','-O','grammar.rs',*flags,*normal,'-o','grammar')
    samples=json.loads(run(2,'./grammar'))
    entries=['read','digest','core_abi_digest','table_digest','value_full','value_core','value_table','cells_full','cells_core','cells_table','codec','generate','vocabulary','codec_arg','build','reason','wire_row','rows_unpack']
    counts=[n for key in ('json','build','rows') for n in samples[key]]
    assert len(counts)==2*len(entries)
    grammar={}
    for i,name in enumerate(entries):
        yes,no=counts[2*i:2*i+2]
        assert yes>0 and (no>0 or name in ("value_full","cells_full")) and yes+no>=1_000_000
        grammar[name]=dict(accepted=yes,refused=no)
    # Compile the same adapter helpers as the Cargo overlay against the
    # same K archive. Only the automatic FFI binding is instrumented.
    build=(adapter/'build.rs').read_text()
    stock=(rust/'plan/build.rs').read_text()
    from integrate import declarations
    helpers=declarations(stock,False)
    helpers+=build[build.index('use schema_rows::schema'):build.index('fn main()')]
    (work/'build_helpers.rs').write_text(helpers)
    binding=work/'rowsabi/rows.rs'
    probe=work/'trace.rs'
    probe.write_text(trace(binding.read_text()))
    os.environ['SCHEMA_BINDINGS']=str(probe)
    try:
        run(3,rustc,'--edition=2021','--crate-type=rlib','--crate-name=schema_rows',
            adapter/'rows.rs','-L.','-lstatic=rows','-o','libtraced.rlib')
    finally:
        os.environ['SCHEMA_BINDINGS']=str(binding)
    args=[rustc,'--edition=2021','bypass.rs',*flags,'-L.','--extern=schema_rows='+str(work/'libtraced.rlib')]
    run(3,*args,'-o','bypass')
    rejected=json.loads(run(3,'./bypass'))
    assert rejected
    run(3,*args,'--cfg','stock','-o','stock_bypass')
    failure=run(3,'./stock_bypass',reject=True)
    assert 'missing K call cells_digest' in failure,failure
    # Audit F2. Preserve the call, then discard it and return the stock
    # Pascal spelling. The omission check alone cannot detect this.
    pascal=stock[stock.index('fn pascal('):stock.index('fn rust_type(')]
    faulty=helpers.replace('fn pascal(', 'fn discarded(')
    faulty+=pascal.replace('let mut out = String::new();','let _ = discarded(s); let mut out = String::new();')
    (work/'build_helpers.rs').write_text(faulty)
    try:
        run(3,*args,'-o','discard')
        discard=run(3,'./discard',reject=True)
        assert 'discarded K answer pascal' in discard,discard
    finally:
        (work/'build_helpers.rs').write_text(helpers)
    driver=driver_checks(run,work,rust,rustc,flags)
    # Keep the fault probes exhaustive as the adapters acquire new bindings.
    used=set(re.findall(r'\b(?:plan_schema_|plan_(?=env_build)|base_(?=unquote))(\w+)\s*\(',
                        '\n'.join(p.read_text() for p in adapter.glob('*.rs'))))
    covered=set(re.findall(r'check!\(\s*"(\w+)"',(src/'oracle/bypass.rs').read_text()))
    covered.update(driver['omitted_and_changed'])
    assert used<=covered, sorted(used-covered)
    return dict(adapter_bindings=sorted(used),driver=driver,edges=edges.splitlines(),grammar=grammar,projected=samples["projected"],bypasses_rejected=rejected,altered_results_rejected=rejected,
                discarded_result=discard.split("discarded K answer ")[1].splitlines()[0],
                stock_replacement=failure.split('missing K call ')[1].splitlines()[0])

def driver_checks(run,work,rust,rustc,flags):
    # Link the real build driver to the traced bindings. Compare the three
    # envelope outputs and Cargo directives to the unmodified build script.
    import hashlib
    import subprocess
    plan=work/'workspace/plan'
    body=(plan/'build.rs').read_text()
    assert body.count('fn main()')==1
    (plan/'traced.rs').write_text(body.replace('fn main()', 'fn drive()')+'''
fn main() {
    let key=std::env::args().nth(2).unwrap().leak();
    match std::env::args().nth(1).as_deref() {
        Some("omit")=>k::omit(key), Some("alter")=>k::alter(key), _=>()
    }
    drive();
    println!("{:?}", k::take_calls());
}
''')
    run(3,rustc,'--edition=2021',rust/'plan/build.rs',*flags,'-o','stock_build')
    run(3,rustc,'--edition=2021',plan/'traced.rs','-L.','--extern=schema_rows='+str(work/'libtraced.rlib'),'-o','traced_build')
    artifacts=['account_collection.rs','collection.rs','paged_collection.rs','format.rs']
    def execute(mode,name):
        original=mode=='stock'
        out=work/('driver-'+mode+'-'+name)
        out.mkdir()
        cmd=[work/('stock_build' if original else 'traced_build'),mode,name]
        p=subprocess.run(cmd,cwd=rust/'plan' if original else plan,env=dict(os.environ,OUT_DIR=str(out)),
                         capture_output=True,text=True,timeout=30)
        if p.returncode:
            assert mode in ('alter','omit'),p.stderr[-1200:]
            return None
        files={f:hashlib.sha256((out/f).read_bytes()).hexdigest() for f in artifacts}
        lines=p.stdout.splitlines()
        calls=[] if original else json.loads(lines.pop())
        return lines,files,calls
    stock,expected,_=execute('stock','base')
    lines,files,calls=execute('actual','base')
    assert stock==lines,(stock,lines)
    for name in artifacts:
        if name!='format.rs':
            assert files[name]==expected[name],name
    from products import cause, compare, pin_and_controls
    from diagnostic import harvest
    products=pin_and_controls(work)
    products['variants']=compare(work,rust)
    reasons=harvest(work,rust)
    assert reasons==json.loads((Path(__file__).parent/'causes.json').read_text())
    products['compact_causes']=len(reasons)
    checked=[]
    for name in ['effect','build','assemble','section','env_build','codec_arg','pascal','icon_path','codec','row_width']:
        assert name in calls,name
        for mode in ('omit','alter'):
            result=execute(mode,name)
            assert result is None or result[:2]!=(lines,files),(mode,name)
        checked.append(name)
    # Compare externally visible effects before cancellation. Isolate every
    # failure from the pinned tree, especially a blocked output path.
    traces={}
    cases=['missing','invalid_utf8','bad_json','bad_version','missing_collection',
           'missing_kernel','no_out_dir',*artifacts]
    for case in cases:
        root=work/('cancel-'+case)
        tables=root/'plan/tables'
        tables.mkdir(parents=True)
        if case!='missing_kernel':
            (root/'kernel').symlink_to(rust/'kernel')
        if case!='missing_collection':
            shutil.copy(rust/'plan/tables/collection.json',tables)
        if case!='missing':
            original=(rust/'plan/tables/format.json').read_bytes()
            changed=json.loads(original)
            changed['formatVersion']=8
            (tables/'format.json').write_bytes(dict(invalid_utf8=b'\xff',bad_json=b'{',
                bad_version=json.dumps(changed).encode()).get(case,original))
        pair=[]
        for exe in ['stock_build','traced_build']:
            out=root/exe
            out.mkdir()
            if case in artifacts:
                (out/case).mkdir()
            env=dict(os.environ,OUT_DIR=str(out))
            if case=='no_out_dir':
                del env['OUT_DIR']
            p=subprocess.run([work/exe,'actual','base'],cwd=tables.parent,env=env,
                             capture_output=True,text=True,timeout=30)
            assert p.returncode==101,(case,exe,p.returncode,p.stderr[-500:])
            reason=cause(p.stderr) if case in ('missing','invalid_utf8','bad_json','bad_version') else None
            pair.append(dict(events=p.stdout.splitlines(),cause=reason,
                        published={f:(out/f).read_bytes() for f in artifacts if (out/f).is_file()}))
        assert pair[0]==pair[1],case
        if case=='bad_version':
            for mode in ('omit','alter'):
                p=subprocess.run([work/'traced_build',mode,'reason'],cwd=tables.parent,env=env,
                                 capture_output=True,text=True,timeout=30)
                assert p.returncode==101 and cause(p.stderr)!=pair[0]['cause'],mode
            checked.append('reason')
        traces[case]=dict(cause=pair[0]['cause'],directives=len(pair[0]['events']),files=sorted(pair[0]['published']))
    return dict(products=products,cargo=lines,outputs=files,stock=expected,omitted_and_changed=checked,cancellations=traces)
