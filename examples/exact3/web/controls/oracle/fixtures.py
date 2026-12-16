import test_report
from pathlib import Path
import os,subprocess,re,shutil
from integration import runtime

native=['select_semantics_from_the_copied_runner','checkbox_semantics_from_the_copied_runner',
        'range_semantics_from_the_copied_runner','select_native_element_and_options_publish',
        'checkbox_native_and_controlled_event_paths_publish','switch_native_checked_paths_publish',
        'range_native_values_and_event_paths_publish']

def collect(work,log):
    dest=work/'fixture'
    if dest.exists():shutil.rmtree(dest)
    dest.mkdir()
    calls=work/'fixture.calls'
    calls.write_text('')
    settings=runtime()
    settings.update(EXACT_NATIVE_CONTROLS=str(dest),EXACT_CONTROL_REPAIRS=str(dest),CONTROL_CALLS=str(calls))
    for suite,names in [('native_controls',native),('native_control_repairs',['range_sanitization_reference'])]:
        binary=re.search(r'Running tests/'+suite+r'.rs \((.+)\)',log)[1]
        with (work/(suite+'.fixture.log')).open('w') as f:
            subprocess.run([str(Path('oracle/runner.sh').resolve()),binary,'--exact',*names],cwd=work/'tree/web',
                env=settings,stdout=f,stderr=subprocess.STDOUT,check=True)
    return dest

def range_replay(work,run):
    # This test bypasses publication. The copied core-engine kernel is the
    # only dependency needed to consume its exact six numeric inputs.
    import json,struct
    from mutate import definition
    dest=work/'fixture'
    answers=json.loads((dest/'range-oracle.json').read_text())
    def word(f):
        return int.from_bytes(struct.pack('<d',f),'little')
    cases=[(.25,100,1,x,y) for x,y in zip([2.5,3.25],answers['default'])]
    cases.append((-1,1,.01,.8500000000000001,answers['decimal']))
    cases.extend([(-1,1,0,x,y) for x,y in zip([1,-3.25,.123456789123],answers['any'])])
    assert len(cases)==6
    data=''.join('\t'.join(str(word(v)) for v in row)+'\n' for row in cases)
    assert Path('oracle/range.tsv').read_text()==data
    engine=Path('engine/core-engine/fields/controls.lsrk')
    base=Path('base/006/libm/integral.lsrk')
    text=(Path('vendor')/engine).read_text()
    assert text==(Path('../..')/engine).read_text()
    lib=(Path('vendor')/base).read_text()
    assert lib==Path('../../base/snapshot/006/libm/integral.lsrk').read_text()
    code='\n'.join([lib,definition(text,'ce_fields_clamp'),'@export_abi',definition(text,'ce_sanitize_range_value')])
    tests=[]
    for i,vals in enumerate(cases):
        a,b,s,x,y=map(word,vals)
        tests.append(f'pub fn test_web_controls_range_{i}() -> bool:\n\treturn ce_sanitize_range_value(low: {a}, high: {b}, step: {s}, value: {x})=={y}\n')
    laser=os.environ['LASER']
    k=work/'range.lsrk'
    k.write_text(code+'\n'+'\n'.join(tests))
    verification=json.loads(run(laser,'verify',k,'--lean','--json'))
    assert verification['ok'] and verification['lean_certify_ok']
    check=test_report.report(run(laser,*test_report.arguments(k)),k)
    assert check['passed']==len(cases) and len(check['arms'])==3
    run(laser,'build',k,'--release','--lean','--target=wasm32','-o',work/'range.wasm')
    run('node','oracle/range.mjs',work/'range.wasm')
    original='let tidy=f64_from_bits(base_round(f64_to_bits(snapped*1000000000.0)))/1000000000.0'
    assert original in code
    k.write_text(k.read_text().replace(original,'let tidy=snapped'))
    test_report.report(run(laser,*test_report.arguments(k),reject=True),k,True)
    return dict(passed=check['passed'],arms=check['arms'],wasm=len(cases),refused='omit rounding',
                approved=verification['lean_approved_sites'],
                residual=verification['lean_total_sites']-verification['lean_approved_sites'])

def compare(work,run):
    from collections import Counter
    import json
    result=range_replay(work,run)
    counts=Counter((work/'fixture.calls').read_text().splitlines())
    calls={}
    for name in native[3:]:
        calls[name]=counts[name+'\tweb_control_ordinary']
        assert calls[name]>0
    scripts=json.loads(run('node','oracle/runner.mjs',work/'fixture'))
    assert scripts==dict(pages=12,states=42)
    return dict(range=result,scripts=scripts,ordinary_returns=calls)
