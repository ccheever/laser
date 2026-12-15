"""Observe successful K calls in a second binding, then skip and perturb each one."""
import os
import re
import json
import shutil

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
        if name in {'digest','unquote','generate','pascal','cells_digest','rows_unpack','wire_row',
                    'rows_step','icon_path','bit','codec','width','row_width','wire',
                    'span','vocabulary','call','remaining','rows_length'}:
            record+=f' if super::ALTER.with(|s|s.get()=="{name}") {{{change}}}'
        return prefix+bypass+body.replace('LaserError::from_status(st)?;',record)
    return re.sub(r'(?ms)^(pub fn (?:plan_schema_|base_(?=unquote\())(\w+)\([^\n]+\n)(.*?^})',instrument,bindings)+TRACE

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
    entries=['read','digest','core_abi_digest','table_digest','value_full','value_core','value_table','cells_full','cells_core','cells_table','codec','generate','vocabulary','wire_row','rows_unpack']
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
    helpers='use std::collections::BTreeMap;\n'
    helpers+=stock[stock.index('#[derive(Deserialize)]'):stock.index('fn parse_codec(')]
    helpers=re.sub(r'(?m)^[ \t]*(?:#\[derive\(Deserialize\)\]|#\[serde\(.*\)\]|use serde::Deserialize;)\n','',helpers)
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
    return dict(edges=edges.splitlines(),grammar=grammar,projected=samples["projected"],bypasses_rejected=rejected,altered_results_rejected=rejected,
                discarded_result=discard.split("discarded K answer ")[1].splitlines()[0],
                stock_replacement=failure.split('missing K call ')[1].splitlines()[0])
