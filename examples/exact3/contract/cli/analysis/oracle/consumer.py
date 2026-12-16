"""Check every binding used by the scratch adapter with three independent faults."""
import json
import re
from integration import env, evidence, failures, helper, oracle, run, tree, work


def consumers():
    ordinary=('collection_checks','an_omitted_style_row_is_in_both_maps')
    advice=('unit','build_advice::tests::shared_loading_keeps_the_independent_passes_results')
    retry=('unit','termination::tests::warning_placement_retries_without_attribute_programs')
    report=('termination_coverage','row_cardinality_is_a_separate_verification_finding')
    app=('compiled_components','reviewed::widget_paragraph_check_omits_callers_for_repeated_uses')
    hole=('vnext','llp1223_003::llp1223_multifile_check_and_machine_fixes')
    selection={
        'cli_collection_begin':ordinary,
        'cli_collection_finish':ordinary,
        'cli_collection_reply':ordinary,
        'cli_collection_error':('collection_port','the_development_entry_refuses_an_app_with_no_collection'),
        'cli_compile_publication_in':ordinary,
        'cli_compile_path_warned_in':ordinary,
        'cli_analysis_types':ordinary,
        'cli_analysis_views':ordinary,
        'cli_compile_loaded':ordinary,
        'cli_compile_file_lowered':ordinary,
        'cli_hole_index':hole,
        'cli_hole_find':hole,
        'cli_analysis_envelope':('collection_port','manifest_finalization_keeps_collection_paging'),
        'cli_analysis_router':('termination_coverage','range_and_route_row_remedies_clear_their_findings'),
        'cli_advice_begin':advice,
        'cli_advice_resume':advice,
        'cli_advice_publish':advice,
        'cli_advice_ranks':advice,
        'cli_termination_warning':retry,
        'cli_compile_file_warned':retry,
        'cli_termination_gather':retry,
        'cli_check_app_termination':app,
        'cli_entry_table':app,
        'cli_entry_text':app,
        'cli_termination_summary':report,
        'cli_check_termination':report,
    }
    for suffix in ['omitting_bindings','without_entry_maps']:
        selection['cli_check_app_termination_'+suffix]=('unit','termination::analysis_probe_'+suffix)
    cases={name:selection[name] for name in (work/'entries.txt').read_text().splitlines()}
    assert cases.keys()==selection.keys(),set(selection)-set(cases)
    observed={row.split('\t')[1] for row in (work/'calls.tsv').read_text().splitlines()}
    assert observed<=cases.keys()
    from stages import modules
    run(3,'install_probes',['python3',oracle/'adapter/install.py','--skip-probes',*modules])
    command=['cargo','test','--offline','--locked','--no-run','--message-format=json','-p','contract','--lib']
    for name in sorted({name for name,_ in cases.values()}-{'unit'}):
        command.extend(['--test',name])
    output=run(3,'build_probes',command,cwd=tree,RUSTC_WRAPPER=str(helper/'compiler.py'),
               CLI_WORK=str(work),**env)
    executables={}
    for line in output.splitlines():
        if line.startswith('{'):
            msg=json.loads(line)
            if msg.get('executable') and msg.get('profile',{}).get('test'):
                target=msg['target']
                label='unit' if target['src_path'].endswith('/src/lib.rs') else target['name']
                executables[label]=msg['executable']
    counts=dict(entries=len(cases),positive=0,corrupt=0,skip=0,stock_body=0)
    for entry,(name,test) in cases.items():
        command=[executables[name],'--exact',test]
        for mode,options in (
            ('positive',{}),
            ('corrupt',dict(CLI_ANALYSIS_CORRUPT=entry)),
            ('skip',dict(CLI_ANALYSIS_SKIP=entry)),
            ('stock_body',dict(CLI_ANALYSIS_RUST=entry,CLI_ANALYSIS_CORRUPT=entry)),
        ):
            path=work/(mode+'_'+entry+'.tsv')
            path.unlink(missing_ok=True)
            result=run(3,mode+'_'+entry,command,cwd=tree/'contract/cli',
                       CLI_ANALYSIS_TRACE=str(path),exits=(0,101),**options,**env)
            step=evidence['rungs']['3'][-1]
            trace={row.split('\t')[1] for row in path.read_text().splitlines()} if path.exists() else set()
            ok=step['exit']==0 and f'test {test} ... ok' in result
            failed=step['exit']==101 and f'test {test} ... FAILED' in result
            if mode=='positive':
                found=ok and entry in trace
            elif mode=='corrupt':
                found=failed and entry in trace
            elif mode=='skip':
                found=failed and 'skipped_'+entry in trace and entry not in trace
            else:
                # The stock answer passes the Rust assertions with the
                # raw K result poisoned. It must fail the exact same
                # sensitivity condition as an adapter ignoring that result.
                found=ok and 'stock_'+entry in trace and entry not in trace
            if mode!='positive':
                step['refused']=found
            if not found:
                failures.append(mode+' '+entry)
            else:
                counts[mode]+=1
    evidence['consumer_probes']=counts
