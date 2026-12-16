"""Install one selectable early return per ABI entry in the scratch binding.
A positive unmodified test must pass, then fail at the selected boundary.
The original generated binding and native library stay untouched.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

import results


CAP_TEST = 'save_loading::an_earlier_capability_registration_order_still_loads'
RESULT_FAULTS = {
    **{k:('decisions',v) for k,v in results.DECISIONS.items()},
    **{k:('transcript',v) for k,(_,v) in results.TRANSCRIPTS.items()},
    **results.UNIT,
    'gc_saves_check_hook': ('save_evolution_017::chained_migration_routes','if out_ret==139 { out_ret=0; }'),
    'gc_saves_nested': ('save_evolution_017::nested_record_load_report','out_ret=0;'),
    'gc_saves_rewrite': ('save_evolution_017::chained_migration_routes','out_ret=4;'),
    'gc_events_hash_moves': ('held::held_moves_hash_canonically', 'out_ret=0;'),
    'gc_saves_hops': ('save_evolution_017::chained_migration_routes', 'out_ret=0;'),
    'gc_saves_plan': ('save_evolution_017::chained_migration_routes', 'out_ret.count=0;'),
    'gc_saves_prepare': ('save_evolution_017::chained_migration_routes', 'out_ret=0;'),
    'gc_saves_fragment': ('fragment', 'if error==1 && out_ret.size>0 { dst[0]=84; }'),
    'gc_saves_convert': ('providers', 'if out_ret==1 { dst[0]=2; }'),
    'gc_saves_claim': (CAP_TEST,'if key.registration==1 && key.body==2 {out_ret.word=17;}'),
    'gc_saves_hooks': (CAP_TEST, 'if out_ret==34 && bodies[0]==2 { dst[9]^=1; }'),
    'gc_saves_loaded': (CAP_TEST, 'if out_ret.status==0 && slot==0 { out_ret.word^=1; }'),
    'gc_saves_observe': ('boundary::the_hook_runs_once_at_each_boundary_after_the_tick_number', 'out_ret.word^=1;'),
    'gc_saves_wire': ('save_evolution_017::retired_field_load_and_report_parity', 'if out_ret.planned==1 { out_ret.code=7; }'),
    'gc_saves_column': ('pages', 'if rows==512 && out_ret && src.len()>20 { let i=dst.len()-1; dst[i]^=1; }'),
    'gc_saves_typed': ('providers', 'if out_ret==0 && dst.len()==4 { dst[0]^=1; }'),
    'gc_saves_registered': ('providers', 'if game==3 && out_ret==1 { dst[0]=1; }'),
    'gc_saves_scalar': ('providers', 'if tag==1 && out_ret.code==0 { out_ret.bits^=1; }'),
    'gc_saves_scalar_bytes': ('providers', 'if tag==1 && bits==1 { dst[0]=0; }'),
    'gc_saves_members': ('providers', 'if out_ret==1 { out_ret=u32::MAX; }'),
    'gc_saves_events': ('providers', 'if saving && dst.len()>25 && dst[17]==4 { dst[25]^=1; }'),
    'gc_saves_words': ('closed', 'if dst.len()==10 { dst[0]^=1; }'),
    'gc_saves_queue': ('closed', 'if values.len()==10 { values[5]^=1; }'),
    'gc_saves_value': ('closed', 'if dst.len()==8 { dst[7]^=1; }'),
    'gc_saves_unpack': ('closed', 'if dst.len()==8 { dst[7]^=1; }'),
    'gc_saves_description': (None, 'static FIRST: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true); if FIRST.swap(false,std::sync::atomic::Ordering::Relaxed) { dst[0]^=1; }'),
    'gc_saves_label': (None, 'dst[..9].copy_from_slice(b"restarted"); out_ret=9;'),
    'gc_saves_arrange': (CAP_TEST, 'out_ret.ok=false;'),
    'gc_saves_bind': (CAP_TEST, 'if slots.len()>=2 { slots.swap(0,1); }'),
    'gc_saves_content_digest': (CAP_TEST, 'out_ret=false;'),
}


def instrument(out):
    base = out/'integrated/game/core/src'
    sources = [base/path for path in ('save.rs', 'save/adopt.rs', 'save/migration.rs')]
    names = sorted(set(re.findall(r'\b(?:ks|k)::(g[cd]_\w+)\(', '\n'.join(p.read_text() for p in sources))))
    assert names
    abi = (out/'abi/saves.rs').read_text()
    for name in names:
        start = abi.index('pub fn '+name+'(')
        pos = abi.index('{', start)+1
        abi = abi[:pos]+'''
    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| {
        match std::env::var("GC_SAVES_FAULT").as_deref() {
            Ok("trace") => {
                eprintln!("SAVE_ENTRY {} {}", "NAME", std::thread::current().name().unwrap_or("-"));
                false
            }
            Ok("NAME") => true,
            _ => false,
        }
    }) { return Err(LaserError::Fail(57901)); }
'''.replace('NAME',name)+abi[pos:]
    # Keep K's successful call and change only a single returned field.
    # An adapter that unwraps and discards that result misses the change.
    start=abi.index('pub fn gc_saves_identify(')
    end=abi.index('\n}', start)
    head=abi[start:end]
    assert head.count('Ok(out_ret)')==1
    head=head.replace('Ok(out_ret)', '''
    if out_ret.code==0 {
        match std::env::var("GC_SAVES_FAULT").as_deref() {
            Ok("head_logic") => out_ret.logic ^= 1,
            Ok("head_content") => out_ret.content ^= 1,
            Ok("head_status") => out_ret.code = 1,
            _ => {}
        }
    }
    Ok(out_ret)''')
    abi=abi[:start]+head+abi[end:]
    edits={name:edit for name,(_,edit) in RESULT_FAULTS.items()}
    edits['catalog_inspect']='if inspect && out_ret.code==0 { out_ret.logic^=1; }'
    for key,edit in {**edits,**results.CLASS_VARIANTS}.items():
        name='gc_saves_classes' if key in results.CLASS_VARIANTS else key
        if key=='catalog_inspect':
            name='gc_saves_catalog'
        start=abi.index('pub fn '+name+'(')
        pos=abi.index('    Ok(out_ret)',start)
        assert pos<abi.index('\n}',start)
        fault='    if std::env::var("GC_SAVES_FAULT").as_deref()==Ok("result_'+key+'") { '+edit+' }\n'
        abi=abi[:pos]+fault+abi[pos:]
    # Isolate calls from migration.rs even when the same entry is also
    # used by save, debug validation and ordinary load in this process.
    start=abi.index('pub fn gc_saves_registered(')
    end=abi.index('\n}',start)
    reg=abi[start:end]
    assert reg.count('Ok(out_ret)')==1
    reg='#[track_caller]\n'+reg.replace('Ok(out_ret)', """
    if game==3 && out_ret==1 && std::panic::Location::caller().file().ends_with("save/migration.rs")
        && std::env::var("GC_SAVES_FAULT").as_deref()==Ok("migration_result") {
        dst[0]=1;
    }
    Ok(out_ret)""")
    pos=reg.index('{')+1
    reg=reg[:pos]+"""
    if game==3 && std::panic::Location::caller().file().ends_with("save/migration.rs")
        && std::env::var("GC_SAVES_FAULT").as_deref()==Ok("migration_skip") {
        return Err(LaserError::Fail(57902));
    }
"""+reg[pos:]
    abi=abi[:start]+reg+abi[end:]
    start=abi.index('pub fn gc_saves_wire(')
    end=abi.index('\n}',start)
    reg='#[track_caller]\n'+abi[start:end].replace('Ok(out_ret)', """
    if migration_call && std::env::var("GC_SAVES_FAULT").as_deref()==Ok("wire_result") {
        out_ret.code=7;
    }
    Ok(out_ret)""")
    pos=reg.index('{')+1
    reg=reg[:pos]+"""
    let migration_call=std::panic::Location::caller().file().ends_with("save/migration.rs");
    if migration_call && std::env::var("GC_SAVES_FAULT").as_deref()==Ok("wire_skip") {
        return Err(LaserError::Fail(57903));
    }
"""+reg[pos:]
    abi=abi[:start]+reg+abi[end:]
    (out/'audit.rs').write_text(abi)
    (out/'entries').write_text('\n'.join(names)+'\n')


def head_results(out):
    rows=[line.split('\t') for line in (out/'heads.tsv').read_text().splitlines()]
    data=''.join(raw+'\n' for raw,_ in rows)
    def run(binary, fault=''):
        return subprocess.run([str(out/binary)], input=data, text=True, capture_output=True,
                              env=dict(os.environ,GC_SAVES_FAULT=fault), check=True).stdout.splitlines()
    stock=run('identity_stock')
    assert len(rows)==len(stock) and stock==run('identity_integrated')
    missing=stock[next(i for i,(_,result) in enumerate(rows) if result.startswith('1 '))]
    counts={}
    for field in ('logic','content','status'):
        expected=stock.copy()
        for i,(_,result) in enumerate(rows):
            code,_,logic,content,_=map(int,result.split())
            if code==0:
                assert stock[i]==f'{logic} {content}'
                expected[i]=missing if field=='status' else f'{logic ^ (field=="logic")} {content ^ (field=="content")}'
        counts[field]=sum(a!=b for a,b in zip(stock,expected))
        actual=run('identity_integrated','head_'+field)
        assert counts[field] and actual==expected, ('identity_of ignored K field',field)
    (out/'head-results.json').write_text(json.dumps(dict(rows=len(rows),changed=counts))+'\n')


def check(out):
    head_results(out)
    names=set((out/'entries').read_text().splitlines())
    required=set(Path(__file__).with_name('entries').read_text().splitlines())
    assert names==required,(required-names,names-required)
    log=(out/'exact-game-core.log').read_text()
    bins = {name:Path(path) for name,path in re.findall(r'Running (?:unittests |tests/)(\S+) \((.+)\)',log)}
    tests = [
        (out/'pages_integrated',None),
        (out/'published_integrated',None),
        (out/'handoff_integrated',None),
        (out/'providers_integrated',None),
        (out/'closed_integrated',None),
        (out/'messages_integrated',None),
        (out/'probe_integrated',None),
        (out/'integrated-target/debug/examples/saves_adoption',None),
        (bins['suite.rs'],['boundary::','save_loading::','save_evolution_017::','inspect::','compact','migration']),
        (bins['src/lib.rs'],['save::resource_work::']),
        (bins['content.rs'],[]),
        (bins['suite.rs'],['autosave_019::','content_initialisers::','held_move']),
    ]
    tests.extend((p,[]) for p in sorted(out.glob('extra_*')) if p.is_file() and os.access(p,os.X_OK))
    assert set(RESULT_FAULTS)==names-{'gc_saves_identify'}
    results.decisions(out)
    rejected=[]
    for name,(case,_) in RESULT_FAULTS.items():
        if case=='decisions':
            rejected.append(name)
            continue
        if case=='transcript':
            results.changed(out,name,results.TRANSCRIPTS[name][0])
            rejected.append(name)
            continue
        if case=='fragment':
            args=[str(out/'probe_integrated')]
            original=(out/'probe_stock.tsv').read_bytes().splitlines()
            assert original[-1].endswith(b'the bytes end at offset 12, inside a value')
            changed=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name)).splitlines()
            assert changed==original[:-1]+[original[-1].replace(b'the bytes',b'The bytes')]
            rejected.append(name)
            continue
        if case=='pages':
            args=[str(out/'pages_integrated')]
            original=(out/'pages_stock.tsv').read_bytes()
            assert subprocess.check_output(args)==original
            changed=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name))
            assert original.endswith(b'03]\n') and changed==original[:-4]+b'02]\n'
            rejected.append(name)
            continue
        if case=='providers':
            args=[str(out/'providers_integrated')]
            original=(out/'providers_stock.tsv').read_bytes().splitlines()
            assert len(original)==7 and subprocess.check_output(args).splitlines()==original
            changed=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name)).splitlines()
            if name=='gc_saves_convert':
                assert original[-2:]==[b'flat true',b'reported true']
                assert changed==original[:-2]+[b'flat false',b'reported true'],changed[-2:]
            elif name=='gc_saves_members':
                assert original[1]==b'members true' and changed[1]==b'members false'
            else:
                i=3 if name=='gc_saves_scalar' else 2
                assert changed[:i]==original[:i], name
                def frame(line):
                    return bytes.fromhex(line.split(b'[',1)[1][:-1].decode().replace(',', ''))
                x,y=frame(original[i]),frame(changed[i])
                assert len(x)==len(y) and [a^b for a,b in zip(x,y) if a!=b]==[1],name
            rejected.append(name)
            continue
        if case=='closed':
            args=[str(out/'closed_integrated')]
            original=(out/'closed_stock.tsv').read_bytes().splitlines()
            assert len(original)==3 and subprocess.check_output(args).splitlines()==original
            changed=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name)).splitlines()
            # Compare before load, after load and after the queued tick.
            # Two flips of the resource byte on successive writes cancel.
            expected={'gc_saves_value':[1,0,0], 'gc_saves_words':[1,1,1],
                      'gc_saves_queue':[0,0,1], 'gc_saves_unpack':[0,1,1]}[name]
            assert len(changed)==3
            for before,after,count in zip(original,changed,expected):
                def unpack(line):
                    return bytes.fromhex(line[1:-1].decode().replace(',', ''))
                x,y=unpack(before),unpack(after)
                assert len(x)==len(y) and [a^b for a,b in zip(x,y) if a!=b]==[1]*count,name
            rejected.append(name)
            continue
        if case is None:
            args=[str(out/'probe_integrated')]
            original=(out/'probe_stock.tsv').read_bytes()
            assert subprocess.check_output(args)==original
            changed=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name))
            expected=b'restored ' if name=='gc_saves_description' else b'restarted '
            assert original.startswith(b'continued ') and changed.startswith(expected), (name,changed)
            rejected.append(name)
            continue
        args=[str(bins['src/lib.rs' if name in results.UNIT else 'suite.rs']),'--exact',case,'--test-threads=1']
        control=subprocess.run(args,capture_output=True,check=True)
        assert b'1 passed' in control.stdout
        negative=subprocess.run(args,env=dict(os.environ,GC_SAVES_FAULT='result_'+name),capture_output=True)
        assert negative.returncode and b'1 failed' in negative.stdout, (name,case,negative.stdout)
        rejected.append(name)
    args=[str(out/'providers_integrated')]
    control=(out/'providers_stock.tsv').read_bytes().splitlines()
    assert control[-2:]==[b'flat true',b'reported true']
    skip=subprocess.run(args,env=dict(os.environ,GC_SAVES_FAULT='migration_skip'),capture_output=True)
    assert skip.returncode and b'Fail(57902)' in skip.stderr
    replaced=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='migration_result')).splitlines()
    assert replaced==control[:-1]+[b'reported false'],replaced[-1]
    skip=subprocess.run(args,env=dict(os.environ,GC_SAVES_FAULT='wire_skip'),capture_output=True)
    assert skip.returncode and b'Fail(57903)' in skip.stderr
    replaced=subprocess.check_output(args,env=dict(os.environ,GC_SAVES_FAULT='wire_result')).splitlines()
    assert replaced==control[:-2]+[b'flat false',b'reported false'],replaced[-2:]
    (out/'migration-shape.log').write_text('skip refused, replacement refused\n')
    (out/'result-faults.json').write_text(json.dumps(rejected))
    proofs={}
    for binary, filters in tests:
        if names==proofs.keys():
            break
        command=[str(binary)]
        if filters is not None:
            command+=['--test-threads=1','--nocapture',*filters]
        positive=subprocess.run(command,env=dict(os.environ,GC_SAVES_FAULT='trace'),capture_output=True,check=True)
        if filters is None:
            reference={'handoff_integrated':'handoff_stock.tsv','published_integrated':'published_stock.tsv','pages_integrated':'pages_stock.tsv','providers_integrated':'providers_stock.tsv','closed_integrated':'closed_stock.tsv','messages_integrated':'messages.tsv',
                       'probe_integrated':'probe_stock.tsv','saves_adoption':'routes.tsv'}[binary.name]
            assert positive.stdout==(out/reference).read_bytes()
        for name,case in re.findall(r'SAVE_ENTRY (\w+) (\S+)',positive.stderr.decode()):
            if name in proofs:
                continue
            args=[str(binary)]
            if filters is not None:
                args+=['--exact',case,'--test-threads=1']
                control=subprocess.run(args,capture_output=True,check=True)
                assert b'1 passed' in control.stdout,(args,control.stdout)
            negative=subprocess.run(args,env=dict(os.environ,GC_SAVES_FAULT=name),capture_output=True)
            assert negative.returncode and b'Fail(57901)' in negative.stdout+negative.stderr,(name,args,negative.stdout,negative.stderr)
            proofs[name]=[binary.name.split('-')[0],case]
            print('rejected',name,case,flush=True)
    assert names==proofs.keys(),sorted(names-proofs.keys())
    (out/'bypass.json').write_text(json.dumps(proofs,sort_keys=True,indent=2)+'\n')


if __name__=='__main__':
    {'instrument':instrument,'check':check}[sys.argv[1]](Path(sys.argv[2]))
