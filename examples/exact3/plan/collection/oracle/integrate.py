"""Call the K body guard, GraphQL selector and token reader from Cargo."""
import json
import os
import re

def integrated(run,verify,source,work,oracle,rust,evidence):
    def suite(output):
        counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
        passed=sum(int(x) for x,_ in counts)
        ignored=sum(int(y) for _,y in counts)
        names=sorted(re.findall(r'^test (.+?) \.\.\. (ok|ignored)\b',output,re.M))
        assert passed and len(names)==passed+ignored,(len(names),passed,ignored)
        evidence['rungs']['3'][-1].update(passed=passed,ignored=ignored)
        return names
    env=os.environ
    adapter=oracle/'adapter'
    evidence['rungs']['3']=[]
    entry=(adapter/'body.lsrk').read_text()
    verify('linked',source(entry,['plan_collection_served_graphql_pointer']))
    run(env['LASER'],'build','linked.lsrk','--target=native64','--release','--lean',
        '--emit-abi','linkedabi','--static-lib','liblinked.a',rung=1)
    run('python3',adapter/'overlay.py',rung=3)
    suites=[('exact-plan',['--release']),
            ('exact-plan',['--release','--features','account-work','--test','collection']),
            ('contract-lower',['--test','origin_lowering','--test','served_lowering','--test','origin_set'])]
    def test(index,cwd):
        package,args=suites[index]
        return run('cargo','test','--offline','--locked','-p',package,*args,'--','--show-output',cwd=cwd,rung=3)
    original=test(0,rust)
    (work/'stock.log').write_text(original)
    expected=suite(original)
    flags=f'--extern plan_collection_k={work}/libplan_collection_k.rlib -L dependency={work}'
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_TARGET_DIR=str(work/'target'),CARGO_PROFILE_TEST_DEBUG='0')
    evidence['adapter']=dict(rustflags=flags.replace(str(work),'$WORK'),bypassed=[
        'plan/src/collection/body.rs','served_graphql_pointer','parse_field_pointer'])
    markers=['K collection guard returned','K GraphQL selector returned','K field pointer returned']
    totals={marker:0 for marker in markers}
    for i in range(len(suites)):
        output=test(i,work/'overlay')
        (work/f'linked-{i}.log').write_text(output)
        names=suite(output)
        if i==0: assert names==expected,(set(names)-set(expected),set(expected)-set(names))
        observed={marker:output.count(marker) for marker in markers}
        assert observed[markers[0]],i
        evidence['rungs']['3'][-1]['observed']=observed
        for key in totals: totals[key]+=observed[key]
    assert all(totals.values()),totals
    run('python3',adapter/'overlay.py','negative',rung=3)
    flags=flags.replace('libplan_collection_k.rlib','libplan_collection_k-negative.rlib')
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    output=run('cargo','build','--offline','--locked','-p','exact-plan','--release','--message-format=json',cwd=work/'overlay',rung=3)
    (work/'negative.log').write_text(output)
    run('python3',adapter/'bypass.py',rung=3)
    bypass=json.loads((work/'refusals.json').read_text())
    assert len(bypass)==3 and all(bypass.values())
    evidence['adapter']['refused']=bypass
    evidence['files']['plan/src/collection/body.rs']=3
