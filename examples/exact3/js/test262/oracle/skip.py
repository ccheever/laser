"""Negative control, scratch only. Bypass one ABI call at a time."""
import json
import os
import re
import subprocess


def check(run,work,root,cases):
    # Limit the probe to entries with an unmodified test asserting the outcome.
    targets={
        'rules':{
            'retain':'metadata_reads_flow_and_block_lists_and_negative',
            'lookup':'metadata_reads_flow_and_block_lists_and_negative',
            'parse':'metadata_reads_flow_and_block_lists_and_negative',
            'opens_strict':'a_strict_directive_is_found_past_comments',
            'judge':'negative_tests_pass_only_on_their_phase_and_type',
            'verdict':'no_run_is_not_a_pass_and_a_dropped_sloppy_run_is_passed_strict',
            'passed':'no_run_is_not_a_pass_and_a_dropped_sloppy_run_is_passed_strict',
            'reply':'a_worker_reply_counts_only_for_the_test_it_names',
            'read_reply':'a_worker_reply_counts_only_for_the_test_it_names',
            'directory':'totals_count_every_state_and_compare_with_a_ledger',
            'names_digest':'totals_count_every_state_and_compare_with_a_ledger',
            'compare':'totals_count_every_state_and_compare_with_a_ledger',
            'reason':'totals_count_every_state_and_compare_with_a_ledger',
            'add':'totals_count_every_state_and_compare_with_a_ledger',
            'flagged':'the_sample_refuses_lines_naming_people_trackers_or_engines',
            'resolve':'a_relative_specifier_resolves_below_the_root',
            'fixture_name':'a_tests_fixtures_are_followed_through_each_fixture',
        },
        'pin':{
            'selected':'a_changed_byte_or_size_or_file_is_refused',
            'digest':'a_changed_byte_or_size_or_file_is_refused',
            'verify':'a_changed_byte_or_size_or_file_is_refused',
            'entry':'a_changed_byte_or_size_or_file_is_refused',
            'git':'a_git_file_is_resolved_and_its_commit_required',
        },
        'ibex3_realm':{
            'limits':'a_modules_evaluation_must_settle_before_it_passes',
            'session':'a_modules_evaluation_must_settle_before_it_passes',
            'plan':'a_modules_evaluation_must_settle_before_it_passes',
            'realm':'a_modules_evaluation_must_settle_before_it_passes',
            'program':'a_modules_evaluation_must_settle_before_it_passes',
            'unit':'a_modules_evaluation_must_settle_before_it_passes',
            'pending':'a_modules_evaluation_must_settle_before_it_passes',
            'thrown':'a_thrown_value_is_named_only_by_a_callable_constructor',
            'rejection':'the_compiler_decides_a_rejection_and_the_front_end_only_places_it',
            'format':'a_graph_rejection_is_classified_by_where_it_arose',
            'on_graph':'a_graph_rejection_is_classified_by_where_it_arose'
        }
    }
    bindings=(work/'t262.rs').read_text()
    worker_controls=['accept','finished']
    for methods in [*targets.values(),worker_controls]:
        for name in methods:
            pattern=rf'(?m)^pub fn t262_{name}\(.*\{{\s*$'
            # Zero is a hit at the first flag. Return the missing sentinel
            # so the original assertion on wrapped.flag("raw") tests lookup.
            value='u32::MAX' if name=='lookup' else 'Default::default()'
            insert='\n    if std::env::var("T262_SKIP").as_deref()==Ok("'+name+'") { return Ok('+value+'); }\n'
            bindings,n=re.subn(pattern,lambda m:m[0]+insert,bindings)
            assert n==1,name
    # This second build is for probes only. Record the first call to each
    # wrapper per process. The uninstrumented run has already passed.
    def observe(match):
        return match[0]+"""
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        if std::env::var_os("T262_TRACE").is_some() {
            eprintln!("ABI_ENTRY """+match[1]+"""");
        }
    });
"""
    bindings=re.sub(r'(?m)^pub fn (t262_\w+)\(.*\{\s*$',observe,bindings)
    # Keep the call, discard its answer and propagate an ABI failure.
    # Observe this independently of source integrity and default returns.
    def discard(m):
        return m[1]+'    if std::env::var("T262_DISCARD").as_deref()==Ok("'+m[2]+'") { return Err(LaserError::ContractViolation); }\n'+m[3]
    bindings,n=re.subn(r'(?ms)(^pub fn (t262_\w+)\([^\n]*\{.*?^    LaserError::from_status\(st\)\?;\n)(    Ok\(out_ret\))',discard,bindings)
    assert n==bindings.count('pub fn t262_'),n
    skip=work/'negative.rs'
    skip.write_text(bindings)
    os.environ['T262_BINDINGS']=str(skip)
    out=run('cargo','test','--release','--offline','--locked','--no-run','--message-format=json',cwd=root)
    files={}
    for line in out.splitlines():
        item=json.loads(line)
        if item.get('executable') and 'test' in item['target']['kind']:
            files[item['target']['name']]=item['executable']
    reached={}
    witnesses={}
    for suite,exe in sorted(files.items()):
        names=run(exe,'--list',cwd=root)
        for test in re.findall(r'^(.*): test$',names,re.M):
            proc=subprocess.run([exe,test,'--exact','--nocapture'],cwd=root,env=dict(os.environ,T262_TRACE="1"),
                text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=180)
            calls=set(re.findall(r'ABI_ENTRY (t262_\w+)',proc.stdout))
            if proc.returncode or not calls or '1 passed' not in proc.stdout:
                raise RuntimeError((suite,test,proc.returncode,proc.stdout[-600:]))
            reached[suite+"::"+test]=len(calls)
            for entry in calls:
                witnesses.setdefault(entry,[]).append((len(calls),suite,test))
    assert sorted(name.split("::",1)[1] for name in reached)==cases
    refused=[]
    for suite,methods in targets.items():
        for name,test in methods.items():
            proc=subprocess.run([files[suite],test,'--exact'],cwd=root,env=dict(os.environ,T262_SKIP=name),
                                text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
            if proc.returncode!=101 or '1 failed' not in proc.stdout or test not in proc.stdout:
                raise RuntimeError(f'{name} bypass status {proc.returncode}: {proc.stdout[-500:]}')
            refused.append(name)
    # The original suites do not invoke the process driver. Exercise
    # publication separately with the reference-matched worker example.
    run('cargo','build','--release','--offline','--locked','--example','worker_probe',cwd=root)
    probe=work.parent.parent/'release/examples/worker_probe'
    run(probe,cwd=root)
    for name in worker_controls:
        proc=subprocess.run([probe],cwd=root,env=dict(os.environ,T262_SKIP=name),
                            text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
        if proc.returncode!=101 or 'every test ran' not in proc.stdout:
            raise RuntimeError(f'{name} bypass status {proc.returncode}: {proc.stdout[-500:]}')
        refused.append(name)
    discarded={}
    for name in sorted(witnesses):
        for _,suite,test in sorted(witnesses[name]):
            proc=subprocess.run([files[suite],test,'--exact'],cwd=root,env=dict(os.environ,T262_DISCARD=name),
                text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
            if proc.returncode==101 and '1 failed' in proc.stdout and test in proc.stdout:
                discarded[name]=suite+"::"+test
                break
        if name not in discarded:
            raise RuntimeError(('ignored K failure',name,witnesses[name],proc.stdout[-500:]))
    return refused,reached,discarded
