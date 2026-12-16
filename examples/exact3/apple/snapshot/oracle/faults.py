"""One selected stock sequence for each independent fault, compiled together."""
import re, json
import program, replay
from pathlib import Path

def check(work,laser,run,record):
    anchors=[
        ('value==19: return canvas','value==19: return true',209),
        ('value<=7: return true','value<=7: return false',211),
        ('rows[p+5]==0: return -1','rows[p+5]==0: return 0',203),
        ('if parent==0:', 'if parent!=0:',204),
        ('if order[i]==id:', 'if order[i]!=id:',204),
        ('if check!=0: return check','if check!=0: return 0',212),
        ('roles[2*i+1]==7','roles[2*i+1]==6',216),
        ('if tables[i]!=template:', 'if tables[i]==template:',211),
        ('and (rows[at+2]&8)!=0','and (rows[at+2]&8)==0',213),
        ('w=right-left','w=right+left',205),
        ('h=bottom-top','h=bottom+top',206),
        ('origin-0.25','origin+0.25',231),
        ('\tx-=f32_from_bits(offsets','\tx+=f32_from_bits(offsets',231),
        ('ox-=f32_from_bits(offsets','ox+=f32_from_bits(offsets',233),
        ('axis<2','axis<1',231),
        ('(flags&16)!=0','(flags&16)==0',233),
        ('ranks[j]<ranks[i]', 'ranks[j]>ranks[i]',240)]
    before,after=program.source(document=False).split('// Default (core)',1)
    tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
    # Keep the clean definitions once. Specialize the changed body and
    # its transitive callers only, so each test reaches its own mutation.
    parts=[before+'// Default (core)'+after]
    functions={}
    for body in re.split(r'(?=^(?:pub )?fn )',after.replace('@export_abi\n',''),flags=re.M):
        match=re.match(r'(?:pub )?fn (\w+)',body)
        if match: functions[match[1]]=body
    for i,(old,new,case) in enumerate(anchors):
        assert after.count(old)==1,old
        changed={k for k,v in functions.items() if old in v}
        assert len(changed)==1
        while True:
            more={name for name,body in functions.items() if any(k+'(' in body for k in changed)}
            if more==changed: break
            changed=more
        assert any(name+'(' in tests[case] for name in changed)
        body='\n'.join(v for k,v in functions.items() if k in changed)
        body=body.replace(old,new)+'\n'+tests[case].replace('test_apple_',f'test_apple_seed{i}_')
        for name in changed:
            body=body.replace(name+'(',f'seed{i}_'+name+'(')
        parts.append(body)
    (work/'faults.lsrk').write_text('\n'.join(parts))
    result=json.loads(run([laser,'test','faults.lsrk','--json'],negative=True))
    assert result['entry_errors']==0 and result['fuel_exhausted']==0
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert result['failed']==len(anchors) and not result['passed'],result
    record['faults']={'variants':anchors,'refused':result['failed']}
