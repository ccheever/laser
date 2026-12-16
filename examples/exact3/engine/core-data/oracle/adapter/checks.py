"""Differential and negative controls in the scratch Rust workspace."""
import json, os, re, shutil
from pathlib import Path

def append(src, file, probe):
    with (src/file).open('a') as stream:
        stream.write('\n'+Path('oracle/'+probe+'.rs').read_text())

def edge_cases(run,work,src):
    append(src,'lib.rs','audit')
    append(src,'lib.rs','second')
    append(src,'members/sweeps.rs','local')
    log=run('cargo','test','--offline','--locked','-p','exact-core-data','--lib',
            'cd_audit_','--','--nocapture','--test-threads=1',cwd=work)
    rows=sorted(re.findall(r'EDGE [^\n]+',log))
    expected=Path('oracle/audit.txt').read_text().splitlines()
    assert rows==expected and rows, (set(rows)-set(expected),set(expected)-set(rows))
    return len(rows)

def overflow(run,work,src):
    append(src,'polls.rs','overflow')
    for checked,debug,seq in [('true','false',2**64-1),('false','true',0)]:
        log=run('env','CD_CHECK_OVERFLOW='+checked,'CARGO_PROFILE_TEST_OVERFLOW_CHECKS='+checked,
                'CARGO_PROFILE_TEST_DEBUG_ASSERTIONS='+debug,'cargo','test','--offline','--locked',
                '-p','exact-core-data','--lib','cd_overflow_setting','--','--nocapture',cwd=work)
        assert f'CD_OVERFLOW {checked} {seq}' in log

def original_checks(run,work,crate,reference,scratch):
    src=crate/'src'
    try:
        overflow(run,work,src)
        append(src,'lib.rs','terminal_fixture')
        paths(run,work,src)
        append(src,'lib.rs','charges_probe')
        run('cargo','test','--offline','--locked','-p','exact-core-data','--lib','cd_trace_charge_clone',cwd=work)
        edges=edge_cases(run,work,src)
        shutil.copytree(reference/'src',src,dirs_exist_ok=True)
        os.environ["CD_LIBDIR"]=str(scratch)
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name=cd_bridge",
            Path("oracle/adapter/bridge.rs").resolve(),"-O","-L",scratch,"-lstatic=cd","-lstatic=owner","-lstatic=directory",
            "-o",scratch/"libcd_bridge.rlib",cwd=work)
        (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=all={}",env!("CD_LIBDIR"));}\n')
        append(src,'lib.rs','reference_tables')
        append(src,'lib.rs','adapter/project')
        append(src,'lib.rs','generated')
        append(src,'lib.rs','wide')
        append(src,'lib.rs','kept_scale')
        append(src,'lib.rs','terminal_times')
        append(src,'lib.rs','adapter/directory')
        append(src,'lib.rs','directory_cases')
        append(src,'lib.rs','due_choice')
        append(src,'polls.rs','poll_clock')
        append(src,'pages/projection/tests.rs','generated_pages')
        log=run('cargo','test','--offline','--locked','--release','-p','exact-core-data',
                '--lib','cd_generated_','--','--nocapture','--test-threads=1',cwd=work)
        stats={k:dict(inputs=int(total),accepted=int(ok)) for k,total,ok in
               re.findall(r'GENERATED (\w+) (\d+) (\d+)',log)}
        assert set(stats)==set('object validate surface activities modules conforms image validator extract policy derive landing finite arguments collect literal selector delivery directory due_choice clock'.split()),stats
        assert all(r['inputs']>=1_000_000 and 0<r['accepted']<r['inputs'] for r in stats.values())
        pairs=[dict(zip(('keys','bytes','round','rust_ns','k_ns'),map(int,row))) for row in
               re.findall(r'CD_WIDE (\d+) (\d+) (\d+) (\d+) (\d+)',log)]
        assert [(p['keys'],p['round']) for p in pairs]==[(n,i) for n in [2000,20000] for i in range(9)]
        assert pairs[-1]['bytes']==277781
        terminal=[dict(zip(('round','shipping_ns','direct_ns','k_ns','shipping_header','k_header','sample_header'),map(int,row))) for row in
                  re.findall(r'CD_REPLACE (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)',log)]
        assert [pair['round'] for pair in terminal]==list(range(1,17))
        names=('tickets','round','shipping_ns','paired_ns','k_ns','k_header','paired_row','hash_entry','hash_capacity')
        lookup=[dict(zip(names,map(int,row.split()))) for row in re.findall(r'CD_DIRECTORY_PAIRS ([0-9 ]+)',log)]
        assert [(p['tickets'],p['round']) for p in lookup]==[(n,i) for n in (64,4096) for i in range(1,16)]
        cols=('entries','bytes','reverse','round','rust_ns','k_ns','row_bytes')
        scale=[dict(zip(cols,map(int,row.split()))) for row in re.findall(r'CD_IMAGE_SCALE ([0-9 ]+)',log)]
        assert [(p['entries'],p['reverse'],p['round']) for p in scale]==[
            (n,d,i) for n in (4000,9500) for d in (0,1) for i in range(1,10)]
        return dict(image_scale=scale,directory=lookup,terminal_replace=terminal,generated=stats,audit_edges=edges,wide_objects=pairs)
    finally:
        (crate/'build.rs').unlink(missing_ok=True)
        shutil.copytree(reference/'src',src,dirs_exist_ok=True)

def instrument(program,owner=False,prefix="owner_"):
    # Inject just before entering each generated wrapper. Select one at
    # a time without recompiling or changing any original test.
    def trace(m):
        name=(prefix if owner else '')+m[2]
        err='Error::Refused' if owner else 'LaserError::ContractViolation'
        fault=''
        if name in SUPPRESS_WRITE:
            answer=SUPPRESS_WRITE[name]
            fault=(f' if std::env::var("CD_DATA_ENTRY").as_deref()==Ok("{name}") {{'
                   f'eprintln!("CD_CHANGED {name}"); return Ok({answer}); }}')
        return (m[1]+f' if std::env::var("CD_SKIP_ENTRY").as_deref()==Ok("{name}") {{'
                f'eprintln!("CD_SKIPPED {name}"); return Err({err}); }}'
                f' eprintln!("CD_ENTER {name}");'+fault)
    pattern=r'(pub fn r#(\w+)\([^\n]+\{)' if owner else r'(pub fn (cd_\w+)\([^\n]+\{)'
    if owner:
        for name,change in OWNER_ALTER.items():
            if not name.startswith(prefix): continue
            start=program.index('pub fn r#'+name[len(prefix):]+'(')
            end=program.index('\n    }',start)
            var='value' if 'Ok(value)' in program[start:end] else 'pair'
            if var=='value':
                at=program.index('Ok(value)',start,end)
            else:
                status='status((pair >> 32) as u32)?;'
                at=program.index(status,start,end)+len(status)
            fault=(f' let {var} = if std::env::var("CD_ALTER_ENTRY").as_deref()==Ok("{name}") {{'
                   f'eprintln!("CD_ALTERED {name}"); {change} }} else {{{var}}};')
            program=program[:at]+fault+program[at:]
    else:
        for name,change in ALTER.items():
            start=program.index('pub fn '+name+'(')
            end=program.index('\n}',start)
            at=program.index('    Ok(out_ret)',start,end)
            fault=(f'    if std::env::var("CD_ALTER_ENTRY").as_deref()==Ok("{name}") {{'
                   f'eprintln!("CD_ALTERED {name}"); {change} }}\n')
            program=program[:at]+fault+program[at:]
    # Alter payloads independently of failure flags. In particular an
    # ignored successful output must not pass merely because Err panics.
    for name,change in {**DATA,**EXTRA}.items():
        if owner and not name.startswith(prefix): continue
        if not owner and not name.startswith('cd_'): continue
        start=program.index(('pub fn r#'+name[len(prefix):] if owner else 'pub fn '+name)+'(')
        end=program.index('\n    }' if owner else '\n}',start)
        if owner:
            status='status((pair >> 32) as u32)?;'
            at=program.index(status,start,end)+len(status)
        else:
            at=program.index('    Ok(out_ret)',start,end)
        fault=(f' if std::env::var("CD_DATA_ENTRY").as_deref()==Ok("{name}") {{'
               f'eprintln!("CD_CHANGED {name}"); {change} }}\n')
        program=program[:at]+fault+program[at:]
    return re.sub(pattern,trace,program)

def test_executable(run,work,package):
    log=run('cargo','test','--offline','--locked','--no-run','--lib','-p',package,
            '--message-format=json',cwd=work)
    paths=[]
    for line in log.splitlines():
        if not line.startswith('{'):continue
        msg=json.loads(line)
        if msg.get('executable') and msg['target']['name']==package.replace('-','_'):
            paths.append(msg['executable'])
    [path]=paths
    return path

def forbid_skips(run,names,command,killed):
    for name in sorted(set(names)-set(killed)):
        result=run('env','CD_SKIP_ENTRY='+name,*command,reject=True)
        assert 'CD_SKIPPED '+name in result and 'CD_ENTER '+name not in result,(name,result[-500:])
        killed.append(name)

# Change a successful K answer, keeping the wrapper status successful.
# Probe the real Rust callers independently of the direct ABI controls.
ALTER = {
    'cd_kept_begin': 'dst[0] ^= 1;',
    'cd_kept_append': 'dst[0] ^= 1;',
    'cd_decode_for_account': 'out_ret = u32::MAX;',
    'cd_extract_validators': 'offsets[0] = 0;',
    'cd_valid_validator': 'out_ret = 0;',
    'cd_page_transition': 'result[0] ^= 1;',
    'cd_release_view': 'out_ret = 0;',
    'cd_sweep_swaps': 'order[0] = 0;',
    'cd_sort_cancelled': 'items.reverse();',
    'cd_schema_names': 'out_ret = u32::MAX;',
    **{name: 'out_ret = !out_ret;' for name in (
        'cd_account_cache','cd_conclude','cd_fetch_uses_secret','cd_finite','cd_within_steps')},
    'cd_account_seal': "dst[0] = b'!';",
    'cd_terminal_default': 'dst[10] ^= 1;',
    'cd_terminal_dispatch': 'out_ret = 0;',
    'cd_host_shape': 'out_ret = 0;',
    'cd_due_choice': 'out_ret = 0;',
    'cd_state': 'out_ret = 4;',
    'cd_cell': 'out_ret ^= 1;',
    'cd_work_kind': 'out_ret = 0;',
    'cd_landing': 'out_ret = u64::MAX;',
}

OWNER_ALTER = {
    'owner_bytes':'value ^ 1',
    'owner_find_key':'u64::from(u32::MAX)',
    'owner_region':'pair ^ 1',
    'owner_key_count':'0',
    'owner_staged': 'u64::MAX',
    'owner_first_at': '0',
    'owner_first_kind': '0',
    'owner_first_id': '0',
    'index_member_count': '0',
    'index_member_size': 'pair+1',
    'index_copy_member': 'u64::from(u32::MAX)',
    'index_visit_member': 'u64::from(u32::MAX)',
    'index_put_member': 'pair ^ 1',
    'index_sweep_members': '0',
    'index_issue_order': 'arg_ids.reverse(); pair',
    'index_number_ticket': 'pair ^ 1',
    'index_numbering_len': '0',
    'index_ticket_pairs': 'arg_ids[2] ^= 1; pair',
    'index_bind_plan': 'pair ^ 1',
    'index_signature': 'u64::from(u32::MAX)',
    'index_fetch_row': 'u64::from(u32::MAX)',
    'index_assignments': '0',
    'index_reserve_live': 'pair ^ 1',
    'index_put_live': 'pair ^ 1',
    'index_get_live': 'pair ^ 1',
    'index_take_live': 'pair ^ 1',
    'index_live_len': 'pair+1',
    'index_live_ids': 'arg_dst[0] ^= 1; pair',
    'index_live_at': 'arg_dst[0] = 0; pair',
    'owner_terminal_contains': 'pair ^ 1',
    'owner_link_terminal': 'pair ^ 1',
    'owner_terminal_rows_copy': 'arg_dst[0] ^= 1; pair',
    'owner_terminal_count': 'pair + 1',
    'owner_sample_len': 'pair + 1',
    'owner_read_terminal': 'arg_words[3] ^= 1; pair',
    'owner_replace_terminal': 'pair ^ 1',
}

# A write-only operation can report success yet leave the prior state.
# Check the next observable read as well as the immediate return status.
SUPPRESS_WRITE = {
    **{name:'true' for name in ('index_bind_plan','index_put_live','index_reserve_live',
        'index_put_member','owner_open','owner_set','owner_record_key','owner_link_terminal')},
    'owner_replace_terminal':'1',
}
DATA = {
    'cd_sort_cancelled':'out_ret = false;',
    'cd_page_transition':'if delta==2 && index==1 { result[1] ^= 2; }',
    'cd_schema_names':'if let Some(&at)=fields.first() { if let Some(b)=names.get_mut(at as usize+4) { *b ^= 1; } }',
    'cd_host_shape':'if out_ret as u32>0 { dst[0] ^= 1; }',
    'cd_terminal_dispatch':'if out_ret>10 { dst[10] ^= 1; }',
    'cd_decode_for_account':'if out_ret>0 && out_ret!=u32::MAX { rows[1] += 1; }',
    'index_get_live':'if pair as u32==1 { arg_dst[12] ^= 1; }',
    'index_take_live':'if pair as u32==1 { arg_dst[12] ^= 1; }',
    'index_copy_member':'if !arg_dst.is_empty() { arg_dst[0] = 126; }',
    'index_sweep_members':'if pair as u32>0 { arg_gone[0] ^= 1; }',
    'index_assignments':'if pair as u32>0 { arg_dst[0] ^= 1; }',
}

# Scalar decisions are the data for predicates and selectors. For
# buffer-producing calls, change the buffer with status and length intact.
EXTRA = {
    **{n:'out_ret = !out_ret;' for n in (
        'cd_host_is_host_resource','cd_host_reads_window','cd_kept_declared',
        'cd_need_roots','cd_page_valid','cd_plan_reads_surface','cd_same_type',
        'cd_stand_in_fits')},
    **{n:'out_ret ^= 1;' for n in (
        'cd_adjust','cd_beat_after','cd_first_invalid','cd_forbids_keep','cd_host_route',
        'cd_host_surface_name','cd_length_index','cd_member_update','cd_page_decide','cd_page_flags',
        'cd_parameter','cd_poll_find','cd_poll_next','cd_queued_work_count','cd_release_count',
        'cd_reload_flags','cd_resource_at','cd_set_initial_terminal_surface','cd_surface_slot',
        'cd_validate_surface_status','cd_viewport_with_host_body')},
    **{n:'if let Some(first)=dst.first_mut() { *first ^= 1; }' for n in (
        'cd_collect_projection','cd_derive','cd_drain_live_tickets','cd_extract_settled_resources',
        'cd_failure_new','cd_host_default_text','cd_project_activities','cd_project_delivery',
        'cd_project_page','cd_project_surface','cd_project_time','cd_reload_snapshot',
        'cd_viewport_dispatch','cd_viewport_from_env','cd_viewport_from_points')},
    'cd_cache_project':'lengths[0] ^= 1;',
    'cd_order':'edits.reverse();',
    'cd_poll_event':'words[1] ^= 1;',
    'cd_request_key':'key[0] ^= 1;',
    'cd_viewport_resize':'old[0] ^= 1; current[0] ^= 1;',
}

def paths(run,work,src):
    with (src/"members/sweeps.rs").open("a") as f:
        f.write(Path("oracle/order.rs").read_text().replace("cd_trace_order", "cd_path_sweep"))
    for file,probe in [('lib.rs','path_book'),('lib.rs','path_cancel'),('lib.rs','path_kept'),('lib.rs','path_sample'),('members.rs','path_members'),('lib.rs','path_directory'),('lib.rs','path_terminal'),('mutations.rs','path_mutations'),
                       ('pages/projection.rs','path_projection')]:
        append(src,file,probe)
    log=run('cargo','test','--offline','--locked','-p','exact-core-data','--lib',
            'cd_path_','--','--nocapture','--test-threads=1',cwd=work)
    for name in ("book", "cancel_plain", "cancel_sends", "page_install", "sweep", "kept", "sample", "members", "projection", "mutations", "terminal", "directory"):
        assert "cd_path_"+name in log,log[-500:]
    return sorted(set(re.findall(r'CD_ENTER (\w+)',log)))

def check_answers(run,exe,seen):
    names=ALTER.keys()|OWNER_ALTER.keys()
    assert names<=set(seen),names-set(seen)
    for name in sorted(names):
        case='cd_trace_charge_clone' if name in ('owner_bytes','owner_find_key','owner_key_count','owner_region') else 'cd_path_'
        log=run('env','CD_ALTER_ENTRY='+name,exe,case,'--nocapture','--test-threads=1',reject=True)
        assert 'CD_ALTERED '+name in log and 'assertion' in log,(name,log[-500:])
    # Both prepares use the same binding. A failure in one cannot prove
    # the other uses K's ordering.
    for test in ('cd_path_cancel_plain','cd_path_cancel_sends'):
        log=run('env','CD_ALTER_ENTRY=cd_sort_cancelled',exe,test,'--nocapture',reject=True)
        assert 'CD_ALTERED cd_sort_cancelled' in log and 'assertion' in log and '[2, 1]' in log
    return sorted(names)

def check_data(run,exe,seen):
    names=DATA.keys()|SUPPRESS_WRITE.keys()
    assert names<=set(seen),names-set(seen)
    missed=[]
    for name in sorted(names):
        case={'cd_page_transition':'cd_path_page_install','owner_record_key':'cd_trace_charge_clone'}.get(name,'cd_path_')
        code,log=run('env','CD_DATA_ENTRY='+name,exe,case,'--nocapture','--test-threads=1',either=True)
        if not (code==101 and 'CD_CHANGED '+name in log and 'test result: FAILED' in log):
            missed.append((name,code,log[-150:]))
    assert not missed,missed
    return sorted(names)

def other_answers(run,exe,example,calls):
    # A direct ABI test cannot satisfy a test of an adapter caller.
    exposed=set().union(*(set(v) for g,v in calls.items() if g!='binding_controls'))
    checked=ALTER.keys()|OWNER_ALTER.keys()|SUPPRESS_WRITE.keys()|DATA.keys()
    assert exposed-checked==EXTRA.keys(),(exposed-checked-EXTRA.keys(),EXTRA.keys()-exposed)
    public=set(calls['public_examples'])
    expected=Path("oracle/vectors.lsrk").read_text()+Path("oracle/schemas.lsrk").read_text()
    def trace(log):
        return sorted(re.findall(r'CDV [^\n]+',log))
    tests=[exe,'--skip','cd_control_','--skip','cd_overflow_setting','--nocapture','--test-threads=1']
    baseline=trace(run(*tests))
    assert baseline
    missed=[]
    for name in sorted(EXTRA):
        commands=[]
        if name in public: commands.append([example])
        if any(name in calls[group] for group in ('adapter_paths','additional_probes','exact-core-data')):
            commands.append(tests)
        for command in commands:
            code,log=run('env','CD_DATA_ENTRY='+name,*command,either=True)
            assert 'CD_CHANGED '+name in log,name
            if code==101 and 'panicked at' in log: break
            assert code==0,(name,code,log[-250:])
            if command==tests:
                if trace(log)!=baseline: break
            else:
                cleaned=re.sub(r'CD_(?:ENTER|CHANGED) \w+\n','',log)
                if cleaned[cleaned.index("pub fn test_cd_clock_0"):]!=expected: break
        else:
            missed.append(name)
    assert not missed,missed
    return sorted(EXTRA)
