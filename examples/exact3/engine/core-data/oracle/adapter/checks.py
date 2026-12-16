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

def original_checks(run,work,crate,reference,scratch):
    src=crate/'src'
    try:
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
        return dict(directory=lookup,terminal_replace=terminal,generated=stats,audit_edges=edges,wide_objects=pairs)
    finally:
        (crate/'build.rs').unlink(missing_ok=True)
        shutil.copytree(reference/'src',src,dirs_exist_ok=True)

def instrument(program,owner=False,prefix="owner_"):
    # Inject just before entering each generated wrapper. Select one at
    # a time without recompiling or changing any original test.
    def trace(m):
        name=(prefix if owner else '')+m[2]
        err='Error::Refused' if owner else 'LaserError::ContractViolation'
        return (m[1]+f' if std::env::var("CD_SKIP_ENTRY").as_deref()==Ok("{name}") {{'
                f'eprintln!("CD_SKIPPED {name}"); return Err({err}); }}'
                f' eprintln!("CD_ENTER {name}");')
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
    'cd_sort_cancelled': 'out_ret = false;',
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

def paths(run,work,src):
    with (src/"members/sweeps.rs").open("a") as f:
        f.write(Path("oracle/order.rs").read_text().replace("cd_trace_order", "cd_path_sweep"))
    for file,probe in [('lib.rs','path_book'),('lib.rs','path_kept'),('lib.rs','path_sample'),('members.rs','path_members'),('lib.rs','path_directory'),('lib.rs','path_terminal'),('mutations.rs','path_mutations'),
                       ('pages/projection.rs','path_projection')]:
        append(src,file,probe)
    log=run('cargo','test','--offline','--locked','-p','exact-core-data','--lib',
            'cd_path_','--','--nocapture','--test-threads=1',cwd=work)
    for name in ("book", "sweep", "kept", "sample", "members", "projection", "mutations", "terminal", "directory"):
        assert "cd_path_"+name in log,log[-500:]
    return sorted(set(re.findall(r'CD_ENTER (\w+)',log)))

def check_answers(run,exe,seen):
    names=ALTER.keys()|OWNER_ALTER.keys()
    assert names<=set(seen),names-set(seen)
    for name in sorted(names):
        log=run('env','CD_ALTER_ENTRY='+name,exe,'cd_path_','--nocapture','--test-threads=1',reject=True)
        assert 'CD_ALTERED '+name in log and 'assertion' in log,(name,log[-500:])
    return sorted(names)
