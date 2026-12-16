"""Isolate two intermittent integration assertions on the original Cargo binaries."""
from collections import Counter
import json,os,re,subprocess
from pathlib import Path
from suites import offline,totals

def classify(text):
    test=totals(text)
    assert test['passed']+test['failed']==1
    if not test['failed']:return 'passed'
    if "Cannot find module 'rolldown/parseAst'" in text:return 'missing rolldown/parseAst'
    if 'web/tests/mode-pins/window.rs:409' in text:return 'window.rs:409 expected nonzero exit'
    if 'web/tests/mode_pins.rs:43' in text and 'different declaration shapes' in text:
        return 'mode_pins.rs:43 compatible shape refused'
    return 'other failure'

def compare(work):
    pairs={}
    folders={'linked':work/'workspace/web','stock':work/'stock/web'}
    for target,case,n in [('mode_pins','window::window_mode_names_tokens_with_incompatible_shapes',100),
                          ('authored_data','every_browser_fixture_script_parses_without_a_browser',5)]:
        binaries={}
        for side in folders:
            log=(work/(side+'-web.log')).read_text()
            binaries[side]=Path(re.search(r'(?m)^     Running tests/'+target+r'\.rs \((.+)\)$',log)[1])
        assert binaries['linked']!=binaries['stock']
        trials={k:[] for k in folders}
        for i in range(n):
            for side in (['stock','linked'] if i%2 else ['linked','stock']):
                cmd=[str(binaries[side]),'--exact',case]
                env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
                result=subprocess.run(offline(cmd),cwd=folders[side],env=env,text=True,
                    stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
                text=result.stdout
                (work/f'paired-{side}-{target}-{i}.log').write_text(text)
                test=totals(text)
                assert test['passed']+test['failed']==1 and result.returncode==101*test['failed']
                trials[side].append(classify(text))
        counts={side:dict(Counter(values)) for side,values in trials.items()}
        pairs[case]=dict(command=target+' --exact '+case,order='linked first on even zero-based trials',trials=trials,counts=counts)
        print(case,counts,flush=True)
        (work/'paired.json').write_text(json.dumps(pairs,indent=2)+'\n')
    return pairs

if __name__=='__main__':compare(Path(os.environ['CARGO_TARGET_DIR'])/'webmutation')
