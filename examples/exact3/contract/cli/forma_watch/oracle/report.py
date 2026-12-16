"""Report the stock comparison without conflating suite failures with K hits."""
from pathlib import Path
import json, os, re, collections, integration

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma-watch'
def summary(side):
    data=json.loads((work/(side+'.json')).read_text())
    text=(work/(side+'-full.log')).read_text(errors='replace')
    # Recompute from the raw logs, including libtest's " - should panic" suffix.
    full=data['full']
    data['full']=integration.parse_suite(side+'-full',work/(side+'-full.log'),full['command'].split(),full['exit'])
    summaries=collections.defaultdict(collections.Counter)
    for part in text.split('     Running ')[1:]:
        package='exact-agent-mcp' if '/exact-agent-mcp/' in part.splitlines()[0] else 'contract'
        expected=re.search(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored',part,re.M)
        statuses=re.findall(r'^test \S+(?: - should panic)? \.\.\. (ok|FAILED|ignored)',part,re.M)
        if not expected: raise ValueError('missing test result for '+part[:180])
        assert tuple(map(int,expected.groups()))==tuple(statuses.count(s) for s in ['ok','FAILED','ignored']),part[:180]
        summaries[package].update(statuses)
    data['full']['packages']=dict(summaries)
    data['full']['failed_targets']=re.findall(r'^error: .*?to rerun pass `(.*?)`',text,re.M)
    # Normalize generated fixture locations in assertion excerpts.
    data['full']['output']=[m.replace(str(work),'$WORK') for m in data['full']['output']]
    return data

def record():
    stock=summary('stock')
    port=summary('adapted')
    traces=json.loads((work/'trace.json').read_text())
    for side in [stock,port]:
        assert side['full']['exit'] in (0,101)
        assert side['focus']['exit']==0 and side['focus']['passed']==stock['focus']['passed']>0
        assert side['full']['packages']['exact-agent-mcp']['ok']>0
    for package,counts in stock['full']['packages'].items():
        assert sum(counts.values())==sum(port['full']['packages'][package].values()),package
    assert set(port['full']['failed_targets'])<=set(stock['full']['failed_targets'])
    hits=collections.Counter()
    totals=collections.Counter()
    for case,ops in traces.items():
        name=case.split('::')[0]
        totals[name]+=1
        if ops:hits[name]+=1
    assert len(totals)==5 and totals==collections.Counter(
        x.split('::')[0] for x in re.findall(r'^test (forma_\S+) \.\.\. ok$',(work/'stock-focus.log').read_text(),re.M)
        if not x.startswith('forma_serve::'))
    for side in ['stock','adapted']:
        log=(work/(side+'-focus.log')).read_text()
        assert set(traces)=={case for case in re.findall(r'^test (forma_\S+) \.\.\. ok$',log,re.M)
                             if not case.startswith('forma_serve::')}
    required={'forma_walk_cache':{'cli_walk','cli_fw_file','cli_fw_fresh'},
              'forma_scrub_fold':{'cli_scrub_fold','cli_fw_conflicts','cli_fw_frame','cli_write_checks'},
              'forma_resolve_batch':{'cli_walk','cli_app_params'}}
    for group,ops in required.items():
        assert totals[group]>0 and hits[group]==totals[group],group
        for case,seen in traces.items():
            if case.split('::')[0]==group: assert ops<=set(seen),case
    observed={entry for trace in traces.values() for entry in trace}
    assert {'cli_checker_step','cli_walk','cli_retention_key','cli_scrub_fold','cli_fw_frame','cli_fw_entry','cli_write_checks'}<=observed
    Path('oracle/trace.json').write_text(json.dumps(traces,indent=1)+'\n')
    Path('oracle/suites.json').write_text(json.dumps(dict(stock=stock,adapted=port),indent=1)+'\n')
    result=dict(stock=stock['full']['packages'],adapted=port['full']['packages'],
                stock_exit=stock['full']['exit'],adapted_exit=port['full']['exit'],
                added_failures=sorted(set(port['full']['failed'])-set(stock['full']['failed'])),
                missing_failures=sorted(set(stock['full']['failed'])-set(port['full']['failed'])),
                focus=port['focus']['passed'],cases=totals,with_k=hits,
                test_profile_opt_level=1,command='python3 -Bu oracle/integration.py stock adapted trace',
                rung3=False,details=['oracle/suites.json','oracle/trace.json'])
    print(json.dumps(result,indent=1))
    return result
