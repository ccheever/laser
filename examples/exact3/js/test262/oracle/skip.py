"""Negative control, scratch only. Bypass one ABI call at a time."""
import json
import os
import re
import subprocess


def check(run,work,root):
    # Limit the probe to entries with an unmodified test asserting the outcome.
    targets={
        'rules':{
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
    for methods in targets.values():
        for name in methods:
            pattern=rf'(?m)^pub fn t262_{name}\(.*\{{\s*$'
            insert='\n    if std::env::var("T262_SKIP").as_deref()==Ok("'+name+'") { return Ok(Default::default()); }\n'
            bindings,n=re.subn(pattern,lambda m:m[0]+insert,bindings)
            assert n==1,name
    skip=work/'negative.rs'
    skip.write_text(bindings)
    os.environ['T262_BINDINGS']=str(skip)
    out=run('cargo','test','--release','--offline','--locked','--no-run','--message-format=json',cwd=root)
    files={}
    for line in out.splitlines():
        item=json.loads(line)
        if item.get('executable') and item['target']['name'] in targets:
            files[item['target']['name']]=item['executable']
    refused=[]
    for suite,methods in targets.items():
        for name,test in methods.items():
            proc=subprocess.run([files[suite],test,'--exact'],cwd=root,env=dict(os.environ,T262_SKIP=name),
                                text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
            if proc.returncode!=101 or '1 failed' not in proc.stdout or test not in proc.stdout:
                raise RuntimeError(f'{name} bypass status {proc.returncode}: {proc.stdout[-500:]}')
            refused.append(name)
    return refused
