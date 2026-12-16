"""Replay the valid wakelock test through the pinned CLI projection."""
import json
import re
import shutil
from join import declarations

def wake(work, rust, oracle, laser, compile_rs, run, record, lit):
    original=(rust/'contract/cli/tests/it/wakelock.rs').read_text()
    case=original.split('fn test_steps_read_the_holder_record()')[1]
    raw=json.loads(re.search(r'let src = (".*");',case)[1])
    (work/'wakelock.contract').write_text(raw)
    compile_rs('wake')
    data=run(2,'wake',['./wake'])
    record('wake',data)
    root,buf,edges,rows,cells,expected=map(json.loads,data.strip().split('\t'))
    directory=work/'wake-replay'
    directory.mkdir(exist_ok=True)
    shutil.copyfile(oracle.parent.parent/'shared.lsrk',directory/'shared.lsrk')
    for f in (oracle.parent/'vendor/base').glob('*.lsrk'):
        shutil.copy(f,directory)
    src='from "shared.lsrk" import CliStoreRow\nfrom "number.lsrk" import base_display\n'
    src+='from "text.lsrk" import base_scalar, base_validate\n'
    src+=(oracle/'vendor/loader/unicode.lsrk').read_text()+'\n'
    for module in ('quote','layouts','debug_layouts','debug','tests_json'):
        src+=(oracle/'vendor/projection'/(module+'.lsrk')).read_text()+'\n'
    src+=declarations(src,sorted((oracle/'vendor/core_eval').glob('*.lsrk')))+'\n'
    test='\npub fn test_cli_profiles_wake_json() -> bool:\n\tfacets fuel\n'
    for key,width,values in [('edges',32,edges),('rows',32,rows),('cells',64,cells)]:
        test+=f'\tvar {key}: FixedArray[u{width},{len(values)}]=fixed_new()\n'
        for index,value in enumerate(values):
            test+=f'\t{key}[{index}]={value}\n'
    test+=f'''\tvar dst: FixedArray[u8,{len(expected)}]=fixed_new()
\tlet n=cli_tests_json(root: {root}, bytes: {lit(buf)}, edges: edges.as_slice(), rows: rows.as_slice(), cells: cells.as_slice(), edit dst: dst.as_mut_slice())
\treturn n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
'''
    (directory/'wake.lsrk').write_text(src+test)
    run(2,'wake_replay',[laser,'test','wake.lsrk'],directory)
    key='expect-wakelock'
    assert src.count(key)==1
    (directory/'wrong.lsrk').write_text(src.replace(key,'expect-wakeLOCK')+test)
    run(2,'wake_mutation',[laser,'test','wrong.lsrk'],directory,reject='wake_json')

if __name__=='__main__':
    from check import work, rust, oracle, laser, compile_rs, run, record, lit, steps
    wake(work,rust,oracle,laser,compile_rs,run,record,lit)
    assert steps['2'][-2]['passed']==1
    (work/'wake.json').write_text(json.dumps(steps['2'],indent=2))
