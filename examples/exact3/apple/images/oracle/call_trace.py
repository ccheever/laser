"""Trace completed calls in generated bindings only for the integrated tests."""
from pathlib import Path
import os, re

# One append per distinct operation per test thread. Record after the
# generated status check. Keep the calls and their arguments intact.
observer=r'''
fn aim_trace_call(name: &'static str) {
    use std::io::Write;
    thread_local! {
        static CALLED: std::cell::RefCell<std::collections::BTreeSet<&'static str>> =
            std::cell::RefCell::new(std::collections::BTreeSet::new());
    }
    let Some(path) = std::env::var_os("AIM_OBSERVED") else { return };
    if CALLED.with(|set| set.borrow_mut().insert(name)) {
        let thread=std::thread::current();
        let row=format!("{}\t{}\n",thread.name().unwrap_or("<worker>"),name);
        std::fs::OpenOptions::new().create(true).append(true).open(path)
            .unwrap().write_all(row.as_bytes()).unwrap();
    }
}
'''

# Apply one change to the *completed* reply per rerun. All calls still
# execute. Only a consumer of the result can distinguish these reruns.
replies={
    'apple_revision_loan':'if request==3 {loan[1]^=1;}',
    'store.load':'if arg_bytes.starts_with(b"needle") {arg_bytes[0]=88;}',
    'store.header':'if arg_w[7]==4 {arg_w[12]=0;}',
    'aim_read':'if data==[255] || data=="a😀".as_bytes() {dst[..7].copy_from_slice(b"changed"); out_ret=7;}',
    'aim_live':'if actual==5 && expected==3 {out_ret=!out_ret;}',
    'aim_dialog_list':'if let Some(flag)=flags.first_mut(){*flag^=1;}',
    'aim_source_slot':'out_ret=0;',
    'aim_field_step':'out_ret=10;',
    'aim_native_step':'out_ret=4;',
    'aim_field_search':'out_ret=3;',
}

# These completed replies are checked with the stock tests. Each tag
# names the existing fixture also used by a pre-call bypass.
stock={
    'store.take_step':('finish_take','return Ok(0);'),
    'store.flight_step':('ack','return Ok(13);'),
    'aim_exports':('export','out_ret |= 1u64<<32;'),
    'aim_finish_take':('finish_take','out_ret=0;'),
    'aim_finish_entry':('ack','if tag==1 {out_ret=5;}'),
    'aim_post':('shown','out_ret=false;'),
    'aim_scroll_step':('scroll','out_ret=0;'),
    'aim_batch':('size','out_ret=2;'),
    'aim_size_start':('size','out_ret=1;'),
    'aim_size_range':('size','out_ret=false;'),
    'aim_size_source':('size','out_ret=false;'),
    'aim_size_result':('size','out_ret=false;'),
    'aim_apply_sizes':('size','out_ret=false;'),
    'aim_message':('size','if kind==3 {dst[0]=88;}'),
}

def instrument(work):
    controls={**replies,**{op:edit for op,(_,edit) in stock.items()}}
    controls['store.pair_rows']='for row in arg_nodes.chunks_exact_mut(7) {row[0]=0;}'
    for key in ('AIM_ABI','AIM_STORE'):
        lines=Path(os.environ[key]).read_text().splitlines(True)
        new=[]
        hits=set()
        name=None
        for line in lines:
            new.append(line)
            fn=re.match(r'\s*pub fn (r#)?(\w+)\(',line)
            if fn:
                name=('store.' if fn[1] else '')+fn[2]
            if name and ('LaserError::from_status(st)?;' in line or
                         (name.startswith('store.') and line.strip().startswith('status(') and '?;' in line)):
                hits.add(name)
                new.append('super::aim_trace_call("'+name+'");\n')
                if name in controls:
                    new.append('if std::env::var("AIM_REPLY").as_deref()==Ok("'+name+'"){'+controls[name]+'}\n')
                name=None
        required='aim_exports' if key=='AIM_ABI' else 'store.append'
        assert required in hits,hits
        path=work/(key+'.rs')
        path.write_text(''.join(new)+observer)
        os.environ[key]=str(path)

def observe(run,work,exe,manifest,parse):
    log=work/(exe.name+'.calls')
    os.environ['AIM_OBSERVED']=str(log)
    try:
        cases=parse(run(exe,'--test-threads=1',cwd=manifest))
    finally:
        del os.environ['AIM_OBSERVED']
    calls={name:set() for name,status in cases if status=='ok'}
    if log.exists():
        for line in log.read_text().splitlines():
            case,op=line.split('\t')
            calls.setdefault(case,set()).add(op)
    return cases,{test:sorted(ops) for test,ops in sorted(calls.items())}

def verify(table):
    """Enforce every recorded call on the fixtures the host actually ran."""
    def rows(data):
        for row in data.splitlines()[1:]:
            config,suite,test,methods=row.split('\t')
            yield (config,suite,test),set(methods.split())-{'-'}
    expected=dict(rows(Path('oracle/calls.tsv').read_text()))
    actual=dict(rows(table))
    assert expected.keys()==actual.keys(),expected.keys()^actual.keys()
    for key,calls in actual.items():
        missing=expected.get(key,set())-calls
        assert not missing,(key,missing)
        if key[1]=='images' and not key[2].startswith('scroll_tests::core_also_'):
            assert calls,key
    for group,op in [('images','aim_constructor'),('gestures','aim_reorder'),('development','aim_input_step')]:
        assert any(op in calls for (_,suite,_),calls in actual.items() if suite==group),(group,op)
