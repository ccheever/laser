"""Observe K returns in the adapted suite and fault one binding per subprocess."""
from pathlib import Path
import os, re, shutil

# Exact stock tests. Each must observe the named calls in its own process.
CASES = {
    'pages': ('tests/it/main.rs',
              'static_data_pages::seeded_pure_pages_validation_refuses_impure_invalid_duplicate_collision_and_type_mismatch',
              ['cl_compile_route_pages_plan','cli_pages_step','cli_pages_diagnostic','cli_report','cli_constant','cli_page_list','cli_page_lease']),
    'cache': ('tests/it/main.rs',
              'static_data_pages::seeded_static_data_respects_workspace_policy_and_answers_contract_why',
              ['cli_constant','cli_pages_step','cli_why_step']),
    'snapshot': ('unittests src/lib.rs',
                 'assert_scenarios::tests::pure_scenario_act_reads_pre_action_snapshot_not_pending_writes',
                 ['cli_machine',
                  'cli_payload_init','cli_payload_put','cli_payload_get','cli_payload_snapshot']),
    'turns': ('tests/vnext/main.rs','llp1223_002::llp1223_pure_component_state_asserts',
              ['cli_turn_step','cli_turn_error','cli_turn_binding','cli_format_snapshot','cli_report']),
    'assertions': ('tests/vnext/main.rs','llp1223_002::llp1223_canonical_core_eval_asserts',
                   ['cli_assert_step','cli_constant','cli_report']),
    'preview': ('tests/vnext/main.rs','compile_assert_holes_previews_capabilities',
                ['cli_previews_json','cli_why_blast','cli_why_select','cli_why_refs']),
    'query': ('tests/vnext/main.rs','llp1223_003::llp1223_multifile_why_and_verified_previews',
              ['cli_why_step','cli_query_overlay','cli_query_sources','cli_link_index','cli_link_query','cli_component_links','cli_span_label']),
}

def link_source(work,bindings):
    source=(work/'abi/assertions.rs').read_text()
    names=[]
    def add_probe(match):
        header,name,body=match.groups()
        names.append(name)
        # One Once per wrapper, after the FFI call and the success check.
        # A skipped call cannot create a post-call record.
        assert 'unsafe { laser_'+name+'(' in body
        assert 'LaserError::from_status(st)?;' in body
        # Corrupt only the public ID after a successful operation.
        # Keep the original value addressable to avoid a bounds failure.
        if name=='cli_report':
            body+='''
    if out_ret && kind<2 && std::env::var("CLI_CHANGE_ID").ok().as_deref()==Some(if kind==0 {"turns"}else{"assertions"}) {
        let offset=if kind==0 {1}else{6*message as usize+1};
        dst[offset]=if dst[offset]==1 {2}else{1};
        eprintln!("changed diagnostic ID");
    }'''
        if name=='cli_pages_diagnostic':
            body+='''
    if out_ret>7 && std::env::var("CLI_CHANGE_ID").ok().as_deref()==Some("pages") {
        dst[7]=b'X';
        eprintln!("changed diagnostic ID");
    }'''
        if name=='cli_span_label':
            body+='''
    if out_ret && location[4]>0 && std::env::var("CLI_CHANGE_QUERY").as_deref()==Ok("file") {
        dst[..location[4] as usize].fill(b'X');
        eprintln!("changed query file");
    }'''
        if name=='cli_component_links':
            body+='''
    if out_ret && mode==0 && !dst.is_empty() && ends.len()>1 && std::env::var("CLI_CHANGE_QUERY").as_deref()==Ok("providers") {
        for id in dst { *id=if *id==0 {1}else{0}; }
        eprintln!("changed query providers");
    }'''
        if name=='cli_pages_step':
            body+='''
    if out_ret==10 && s[9]==17 && std::env::var("CLI_CHANGE_ROUTE").as_deref()==Ok("owner") {
        h[3]=s[5];
        eprintln!("changed route owner");
    }'''
        if name=='cli_page_list':
            body+='''
    if out_ret==2 && std::env::var("CLI_CHANGE_ROUTE").as_deref()==Ok("slug") {
        ranges[1]=ranges[0];
        eprintln!("changed route slug");
    }'''
        return header+'''
    if std::env::var("CLI_OMIT_BINDING").as_deref()==Ok("NAME") {
        eprintln!("omitted NAME");
        return Err(LaserError::ContractViolation);
    }
'''.replace('NAME',name)+body+'''
    static OBSERVED: std::sync::Once=std::sync::Once::new();
    OBSERVED.call_once(|| {
        if let Some(dir)=std::env::var_os("CLI_RETURN_DIR") {
            std::fs::create_dir_all(std::path::Path::new(&dir).join("NAME")).unwrap();
        }
    });'''.replace('NAME',name)
    traced=re.sub(r'^(pub fn (cli?_\w+)\([^\n]*?\{)((?:\n    [^\n]*)*?\n    LaserError::from_status\(st\)\?;)',add_probe,source,flags=re.M)
    assert names==bindings,(set(bindings)-set(names),'unobserved FFI wrappers')
    (work/'suite_bindings.rs').write_text(traced)

def fresh(work,name):
    folder=work/'returned'/name
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir(parents=True)
    return folder

def observed(directory):
    return sorted(p.name for p in directory.iterdir() if p.is_dir())

def executables(tree,lines,target):
    pattern=r'^\s*Running '+re.escape(target)+r' \((.*)\)$'
    return [tree/m[1] for line in lines if (m:=re.match(pattern,line))
            and 'exact-agent-mcp' not in line and 'exact_agent_mcp' not in line]

def save_stock(work,log):
    # Cargo can overwrite the test executables on the next build. Keep
    # one real Rust-only executable per target to exercise the return gate.
    saved={}
    for target in sorted({rule[0] for rule in CASES.values()}):
        paths=executables(work/'tree',log.splitlines(),target)
        if len(paths)==1 and paths[0].is_file():
            saved[target]=work/('stock_case_'+str(len(saved)))
            shutil.copy2(paths[0],saved[target])
    return saved

def returned(case_output,required,hit):
    return 'test result: ok. 1 passed' in case_output and set(required)<=set(hit)

def controls(work,env,report,run,results,originals):
    tree=work/'tree'
    lines=(work/'adapted.log').read_text().splitlines()
    stock=(work/'stock.log').read_text()
    actual=observed(Path(env['CLI_RETURN_DIR']))
    results['adapted']['returned_from_k']=actual
    # Cargo printed the exact test binaries it ran. Reuse those same
    # binaries and the package's working directory, including on macOS.
    tested={}
    altered=[]
    cases=CASES.copy()
    # Enumerate the unmodified file. Cases that never call this group
    # are still run and reported, but never counted as K replays.
    file=tree/'contract/cli/tests/it/static_data_pages.rs'
    assigned=['static_data_pages::'+n for n in re.findall(r'#\[test\]\s+fn (\w+)\(',file.read_text())]
    seen={case for _,case,_ in cases.values()}
    reached=[]
    for case in assigned:
        if case in seen: continue
        name=case.split('::')[-1]
        required={
            'seeded_static_data_root_state_init_never_uses_late_or_load_derive':['cli_constant','cli_payload_put'],
            'seeded_static_data_multifile_use_source_graph_and_1000_record_sharing':['cli_pages_step'],
            'seeded_pure_pages_non_empty_closed_domain_parity_in_runner_and_core_route':['cli_pages_step','cli_page_list','cli_page_lease'],
            'check_refuses_overlapping_siblings':['cli_pages_step'],
        }.get(name,[])
        cases['assigned_'+name]=('tests/it/main.rs',case,required)
    for label,(target,case,required) in cases.items():
        paths=executables(tree,lines,target)
        if len(paths)!=1 or not paths[0].is_file():
            report['failed_steps'].append('missing test executable '+label)
            continue
        args=[paths[0],case,'--exact','--nocapture','--test-threads=1']
        directory=fresh(work,label)
        out=run(3,'observe_'+label,args,tree/'contract/cli',env=dict(env,CLI_RETURN_DIR=str(directory)))
        hit=observed(directory)
        entry=report['rungs']['3'][-1]
        entry['returned_from_k']=hit
        if case in assigned and hit: reached.append(case)
        entry['required']=required
        if not returned(out,required,hit) or not set(hit)<=set(actual):
            report['failed_steps'].append('missing K returns '+label)
        ok='test '+case+' ... ok'
        if ok not in stock or ok not in lines:
            report['failed_steps'].append('missing stock or adapted pass '+case)
        for name in hit:
            tested.setdefault(name,(args,target))
        if label=='pages' or label=='assigned_seeded_pure_pages_non_empty_closed_domain_parity_in_runner_and_core_route':
            field='owner' if label=='pages' else 'slug'
            directory=fresh(work,'change_route_'+field)
            run(3,'change_route_'+field,args,tree/'contract/cli',
                env=dict(env,CLI_CHANGE_ROUTE=field,CLI_RETURN_DIR=str(directory)))
        if label=='query':
            for field in ('file','providers'):
                directory=fresh(work,'change_query_'+field)
                run(3,'change_query_'+field,args,tree/'contract/cli',
                    env=dict(env,CLI_CHANGE_QUERY=field,CLI_RETURN_DIR=str(directory)))
        if label in ('assertions','turns','pages'):
            directory=fresh(work,'change_id_'+label)
            run(3,'change_id_'+label,args,tree/'contract/cli',
                env=dict(env,CLI_CHANGE_ID=label,CLI_RETURN_DIR=str(directory)))
            if report['rungs']['3'][-1]['refused']: altered.append(label)
    bypasses=[]
    for name,(args,target) in sorted(tested.items()):
        if target not in originals:
            report['failed_steps'].append('missing Rust-only binary '+target)
        else:
            directory=fresh(work,'bypass_'+name)
            out=run(3,'bypass_'+name,[originals[target],*args[1:]],tree/'contract/cli',
                    env=dict(env,CLI_RETURN_DIR=str(directory)))
            # The stock Rust answer passes the original test. It must
            # fail the same K return requirement as the adapted binary.
            hit=observed(directory)
            refused='test result: ok. 1 passed' in out and not returned(out,[name],hit)
            report['rungs']['3'][-1].update(refused=refused,required=[name],returned_from_k=hit)
            if not refused: report['failed_steps'].append('accepted Rust-only answer '+name)
            else: bypasses.append(name)
        directory=fresh(work,'omit_'+name)
        run(3,'omit_'+name,args,tree/'contract/cli',
            env=dict(env,CLI_OMIT_BINDING=name,CLI_RETURN_DIR=str(directory)))
        entry=report['rungs']['3'][-1]
        entry['omitted']=name
        if name in observed(directory):
            report['failed_steps'].append('unexpected return '+name)
    report['suite_control_counts']=dict(changed_ids=sorted(altered),assigned=len(assigned),assigned_with_k=len(reached),
        assigned_without_k=sorted(set(assigned)-set(reached)),observed=len(actual),omissions=len(tested),rust_bypasses=len(bypasses),
        outside_focused_tests=sorted(set(actual)-set(tested)))

    if set(actual)-set(tested):
        report['failed_steps'].append('missing suite omissions '+str(sorted(set(actual)-set(tested))))
