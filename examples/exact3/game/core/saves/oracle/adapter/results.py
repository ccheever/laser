"""Change successful K replies in the scratch binding, after the real call."""
import json
import os
import subprocess


def admission(edit):
    return 'if out_ret.code==0 && saved.len()==4 { '+edit+' }'


DECISIONS = {
    'gc_saves_select': 'if out_ret.stage==2 { out_ret.stage=0; out_ret.code=1; }',
    'gc_saves_classes': admission('out_ret.code=1; out_ret.index=0;'),
    'gc_saves_digest': 'if out_ret.code==0 { out_ret.value^=1; }',
    'gc_saves_catalog': 'if !inspect && out_ret.code==0 { out_ret.tick^=1; }',
    'gc_saves_restore': 'if resources==2 && out_ret.action==5 && out_ret.index==0 { out_ret.index=1; }',
    'gc_saves_write': 'if out_ret.status==0 { dst[12]^=1; }',
    'gc_saves_rate': 'out_ret=false;',
    'gc_saves_input': 'if out_ret==0 { out_ret=1; }',
}
CLASS_VARIANTS = {
    'classes_index': admission('out_ret.code=1; out_ret.index=1;'),
    'classes_name': admission('out_ret.code=2; out_ret.index=0; out_ret.slot=slots[0];'),
    'classes_slot': admission('out_ret.code=2; out_ret.index=0; out_ret.slot=slots[1];'),
}

# These transcripts are compared byte for byte with stock Rust before each
# substitution. The changed answer must be visible to an ordinary caller.
TRANSCRIPTS = {
    'gc_saves_content': ('published','if out_ret.status==0 {out_ret.word^=1;}'),
    'gc_saves_stream': ('published','if out_ret.size==43 {out_ret.size-=1;}'),
    'gc_saves_arguments': ('closed','if out_ret==2 && rows.len()>=2 {rows[1].tick+=2;}'),
    'gc_saves_emit': ('pages','if body.len()>20 {let n=body.len();body[n-1]^=1;}'),
    'gc_saves_prepared': ('published','if out_ret.stage==3 { out_ret.logic^=1; }'),
    'gc_saves_registered_shape': ('published','if body==3 && out_ret>1 { dst[1]^=1; }'),
    'gc_saves_anchors': ('published', 'if out_ret==17 { dst[9]^=1; }'),
    'gc_saves_resource': ('published', 'if !saving && body==3 && out_ret.code==0 { dst[1]^=1; }'),
    'gc_saves_root': ('published', 'if out_ret.code==0 { out_ret.digest^=1; }'),
    'gc_events_pending': ('probe', 'dst[0]^=1;'),
    'gc_saves_materialize': ('pages', 'if !dst.is_empty() { let n=dst.len(); dst[n-1]^=1; }'),
    'gc_saves_decide': ('probe', 'out_ret.accepted=!out_ret.accepted;'),
    'gc_saves_change': ('probe', 'out_ret=!out_ret;'),
    'gc_saves_defaulted': ('routes', 'rows[at as usize*6+4]+=1;'),
    'gc_saves_diagnostic': ('messages', 'dst[0]=88;'),
    'gc_saves_register': ('messages', 'if out_ret.hook.invalid {out_ret.bad_logic^=1;}'),
    'gc_saves_field': ('routes', 'out_ret=tags.len() as u32;'),
    'gc_saves_flatten': ('routes', 'out_ret.code=1;'),
    'gc_saves_message': ('messages', 'dst[0]=88;'),
    'gc_saves_payload': ('probe', 'out_ret=false;'),
    'gc_saves_refusal': ('probe', 'dst[0]=88;'),
    'gc_saves_routes': ('messages', 'out_ret.code=1;'),
    'gc_saves_slot': ('providers', 'out_ret=ids.len() as u32;'),
    'gc_saves_candidate': ('probe', 'if out_ret.action==7 { out_ret.changed=!out_ret.changed; }'),
    'gc_saves_transfer': ('probe', 'if out_ret.action==6 { changes[0]^=1; }'),
    'gc_saves_listed': ('routes','if out_ret>0 {listed[0].logic^=1;}'),
    'gc_saves_begin': ('handoff','out_ret.step.stage=0;'),
    'gc_saves_argument': ('handoff','if out_ret.length==4 {dst[0]^=1;}'),
    'gc_saves_finish': ('handoff','out_ret.logic^=1;'),
    'gd_added': ('routes', 'found[0]^=1;'),
    'gd_change': ('routes', 'rows[out_ret as usize*6+3]+=1;'),
    'gd_field_change': ('routes', 'if out_ret.fields==0 { rows[..5].copy_from_slice(&[id,tag as u64,1,0,0]); out_ret.fields=1; }'),
}

UNIT = {
    'gc_section_capacity': ('save::resource_work::dropped_fields_are_counted_through_both_loaders', 'out_ret+=1;'),
    'gc_saves_fits': ('save::save_loan_boundaries', 'if n==4294967295 { out_ret=false; }'),
    'gc_saves_removed': ('save::resource_work::dropped_fields_are_counted_through_both_loaders', 'out_ret.work=0;'),
}


def changed(out, name, program):
    binary=out/(program+'_integrated')
    reference=out/(program+'_stock.tsv')
    if program=='routes':
        binary=out/'integrated-target/debug/examples/saves_adoption'
        reference=out/'routes.tsv'
    if program=='messages':
        reference=out/'messages.tsv'
    original=reference.read_bytes()
    assert original and subprocess.check_output([binary])==original
    p=subprocess.run([binary],capture_output=True,env=dict(os.environ,GC_SAVES_FAULT='result_'+name))
    assert p.returncode==0 and p.stdout!=original, (name,p.returncode,p.stderr[:300])
    return original.decode().splitlines(),p.stdout.decode().splitlines()


def decision(out,name):
    original,actual=changed(out,name,'decisions')
    first,second,digest,inspect,load=original
    _,a,x=first.split()
    _,b,y=second.split()
    assert a!=b and {x,y}=={'Left','Right'}
    assert inspect=='inspect 7 2' and load=='load 2 13 42'
    expected=original.copy()
    if name=='gc_saves_digest':
        expected[2]=f'hash {int(digest.split()[1])^1}'
    elif name in ('catalog_inspect','gc_saves_write'):
        expected[3]='inspect 6 2'
    else:
        expected[4]={
            'gc_saves_select':'error NotASave',
            'gc_saves_classes':f'unknown {a}',
            'classes_index':f'unknown {b}',
            'classes_name':f'class {a} {x} false',
            'classes_slot':f'class {a} {y} false',
            'gc_saves_catalog':'load 3 13 42',
            'gc_saves_restore':'load 2 0 42' if x=='Left' else 'load 2 13 0',
            'gc_saves_rate':'error Mismatch { what: "tick rate", saved: 60, current: 60 }',
            'gc_saves_input':'error Decode(End { at: 0 })',
        }[name]
    assert actual==expected,(name,actual,expected)
    return next(b for a,b in zip(original,expected) if a!=b)


def decisions(out):
    replies={name:decision(out,name) for name in [*DECISIONS,*CLASS_VARIANTS,'catalog_inspect']}
    (out/'decision-results.json').write_text(json.dumps(replies,sort_keys=True,indent=2)+'\n')
