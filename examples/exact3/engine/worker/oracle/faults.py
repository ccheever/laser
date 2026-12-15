"""Permanent reproductions of the independent reviewer's 16 mutations."""
from pathlib import Path
import re

import portable
import verify


def audit(work, laser, run):
    # Anchor each change only in the implementation. Never edit a test.
    first='if s[EW_STOP]!=0: return EA_ENDED'
    second='if s[EW_LIMIT]<2: return EA_QUEUE_FULL'
    edits={
        1:('a[p+6]<=b[q+6]', 'a[p+6]<b[q+6]'),
        2:('let charged=s[EW_COUNT]-s[EW_ENDS]', 'let charged=s[EW_COUNT]'),
        3:('s[EW_ENDS]<s[EW_LIMIT]', 's[EW_ENDS]<=s[EW_LIMIT]'),
        4:('\n\t\tif s[EW_NOTES]==EW_MAX: return EW_STORAGE', ''),
        5:('s[EW_SERIAL]=0', 's[EW_SERIAL]=1'),
        6:('0..<7:\n\t\ts[EW_MOTION+i]', '0..<6:\n\t\ts[EW_MOTION+i]'),
        7:(' and s[EW_COUNT]==0: y[0]=1', ': y[0]=1'),
        8:('through=s[EW_ACTIVE]', 'through=s[EW_SERIAL]'),
        9:('((x[4]&1)<<1)', '((x[4]&1)<<2)'),
        10:('s[EW_WORK]+=x[2]', 's[EW_WORK]=x[2]'),
        11:(first+'\n\t'+second, second+'\n\t'+first),
        12:('x[2]>EW_MAX-s[EW_WORK]', 'x[2]>=EW_MAX-s[EW_WORK]'),
        13:('y[3]=x[1]', 'y[3]=0'),
        14:('\n\t\tif s[EW_COUNT]==EW_MAX: return EW_STORAGE', ''),
        16:('if sync and s[EW_COUNT]>=s[EW_LIMIT]', 'if sync and s[EW_COUNT]>s[EW_LIMIT]'),
        17:('if previous==0 and take==0: return 2', 'if previous==0 and take==0: return 3'),
    }
    source=verify.source()
    program,_=portable.tests(False)
    assert program.startswith(source)
    results={}
    for n,(before,after) in edits.items():
        name=f'M{n}'
        assert source.count(before)==1, (name,before)
        mutant=work/(name+'.lsrk')
        mutant.write_text(source.replace(before,after)+program[len(source):])
        output=run(laser,'test',mutant,'--target=native64',fault='mutation')
        failed=re.findall(r'FAIL (test_\w+):',output)
        assert failed, (name,output[-400:])
        if n==6:
            assert 'test_ew_older_queued_scroll_blocks_take' in failed
            assert any('appkit_tests_scroll_coalesce_keeps_a_different_batch' in t for t in failed)
        results[name]=failed
        print(name,failed[:3],flush=True)
    guards={}
    for name,expr,replacement,test in [
        ('startup','not ew_capacity(x[1])','false','test_ew_loan_refusal'),
        ('wrapped','s[EW_ACTIVE]==0','false','test_ew_motion_watermark_edges'),
        ('extra_loan','op<=19 or op==30','true','test_ew_abi_bounds'),
    ]:
        before='if '+expr+':'
        assert source.count(before)==1, (name,before)
        mutant=work/(name+'.lsrk')
        mutant.write_text(source.replace(before,'if '+replacement+':')+program[len(source):])
        output=run(laser,'test',mutant,'--target=native64',fault='mutation')
        assert 'FAIL '+test+':' in output
        guards[name]=test
        print(name,test,flush=True)
    return results,guards
