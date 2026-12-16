"""Check use of every returned K result observed in the integrated suite."""
import json
import re
from integration import binary, env, evidence, failures, helper, oracle, run, tree, work


def consumers():
    # Each positive case must have run unchanged in the adapted suite.
    ordinary=('collection_checks','an_omitted_style_row_is_in_both_maps')
    advice=('unit','build_advice::tests::shared_loading_keeps_the_independent_passes_results')
    retry=('unit','termination::tests::warning_placement_retries_without_attribute_programs')
    report=('termination_coverage','row_cardinality_is_a_separate_verification_finding')
    cases={
        'cli_collection_begin':ordinary,
        'cli_collection_finish':ordinary,
        'cli_collection_error':('collection_port','the_development_entry_refuses_an_app_with_no_collection'),
        'cli_compile_publication_in':ordinary,
        'cli_compile_path_warned_in':ordinary,
        'cli_analysis_types':ordinary,
        'cli_analysis_views':ordinary,
        'cli_compile_loaded':ordinary,
        'cli_compile_file_lowered':ordinary,
        'cli_analysis_envelope':('collection_port','manifest_finalization_keeps_collection_paging'),
        'cli_analysis_router':('termination_coverage','range_and_route_row_remedies_clear_their_findings'),
        'cli_advice_begin':advice,
        'cli_advice_resume':advice,
        'cli_advice_publish':advice,
        'cli_termination_warning':retry,
        'cli_compile_file_warned':retry,
        'cli_termination_gather':retry,
        'cli_check_app_termination':('compiled_components','reviewed::widget_paragraph_check_omits_callers_for_repeated_uses'),
        'cli_termination_summary':report,
        'cli_check_termination':report,
    }
    output=(work/'adapted.log').read_text()
    observed={row.split('\t')[1] for row in (work/'calls.tsv').read_text().splitlines()}
    if observed-set(cases):
        failures.append('unprobed returns '+str(sorted(observed-set(cases))))
    for entry,(name,test) in cases.items():
        if name=='unit':
            executable=tree/re.search(r'^ +Running unittests src/lib.rs \((.+)\)$',output,re.M)[1]
        else:
            executable=binary(output,name)
        assert f'test {test} ... ok' in output,test
        path=work/(entry+'.tsv')
        path.unlink(missing_ok=True)
        result=run(3,'corrupt_'+entry,[executable,'--exact',test],cwd=tree/'contract/cli',
                   CLI_ANALYSIS_TRACE=str(path),CLI_ANALYSIS_CORRUPT=entry,exits=(0,101),**env)
        step=evidence['rungs']['3'][-1]
        step['refused']=(step['exit']==101 and f'test {test} ... FAILED' in result and
                         path.exists() and '\t'+entry+'\n' in path.read_text())
        if not step['refused']:
            failures.append('ignored result '+entry)

    bypass(cases)


def bypass(cases):
    # Rebuild only the selected test binaries with an additional early
    # return before the raw binding. The changed library digest in the
    # scratch overlay invalidates Cargo's previous build.
    modules = ['termination', 'collection', 'build_advice', 'lowered', 'placement']
    run(3, 'install_skip', ['python3', oracle/'adapter/install.py', '--skip-probes', *modules])
    command = ['cargo', 'test', '--offline', '--locked', '--no-run',
               '--message-format=json', '-p', 'contract', '--lib']
    for name in sorted({name for name, _ in cases.values()} - {'unit'}):
        command.extend(['--test', name])
    output = run(3, 'build_skip', command, cwd=tree, RUSTC_WRAPPER=str(helper/'compiler.py'),
                 CLI_WORK=str(work), **env)
    executables = {}
    for line in output.splitlines():
        if not line.startswith('{'):
            continue
        msg = json.loads(line)
        if msg.get('executable') and msg.get('profile', {}).get('test'):
            target = msg['target']
            label = 'unit' if target['src_path'].endswith('/src/lib.rs') else target['name']
            executables[label] = msg['executable']
    for entry, (name, test) in cases.items():
        path = work/('skip_' + entry + '.tsv')
        command = [executables[name], '--exact', test]
        path.unlink(missing_ok=True)
        ok = run(3, 'positive_'+entry, command, cwd=tree/'contract/cli',
                 CLI_ANALYSIS_TRACE=str(path), **env)
        assert f'test {test} ... ok' in ok and '\t'+entry+'\n' in path.read_text()
        path.unlink()
        bad = run(3, 'skip_'+entry, command, cwd=tree/'contract/cli',
                  CLI_ANALYSIS_TRACE=str(path), CLI_ANALYSIS_SKIP=entry, exits=(0,101), **env)
        probe = evidence['rungs']['3'][-1]
        trace = path.read_text() if path.exists() else ''
        probe['refused'] = (probe['exit'] == 101 and f'test {test} ... FAILED' in bad
                            and '\tskipped_'+entry+'\n' in trace and '\t'+entry+'\n' not in trace)
        if not probe['refused']:
            failures.append('accepted bypass '+entry)
