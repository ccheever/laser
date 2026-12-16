"""Run the reviewer's individual faults against the exact replay tests."""
import re, json
from pathlib import Path
from fault import declaration
from seeds import complete

FAULTS=[
    ('web_margin_parse','<0.0','<=0.0','m_'),
    ('web_margin_parse','tag=7','tag=3','m_'),
    ('web_windows_space',' or c==12','','m_'),
    ('web_margin_nonzero','bits(after)','bits(before)','nonzero'),
    ('web_reach_enabled','==37','==36','admit_'),
    ('web_reach_admit','0..<','1..<','admit_'),
    ('web_windows_put','>as_i64(dst.len)','>=as_i64(dst.len)','capacity'),
    ('web_margin_start_only','tag|8','tag+8','margin_tags'),
    ('web_reach_runtime','rows and not contained','rows or not contained','r_'),
    ('web_margin_parse','lengths.len<2','lengths.len<1','m_'),
    ('web_reach_admit','kind!=4','kind!=5','admit_'),
]

def run_faults(original,tests,work,run,laser):
    def split(body):
        matches=list(declaration.finditer(body))
        return {m[1]:body[m.start():matches[i+1].start() if i+1<len(matches) else None]
                for i,m in enumerate(matches)}
    functions=split(original)
    examples=split(tests)
    source=original
    groups={}
    for index,(name,needle,change,key) in enumerate(FAULTS,1):
        # Each test sees only one changed implementation. Clone the two
        # intermediate callers where the mutated function is a helper.
        prefix=f'audit_{index}_'
        used=[name]
        if name=='web_windows_space': used.append('web_margin_parse')
        if name=='web_reach_enabled': used.append('web_reach_admit')
        def rename(code):
            for fn in used:
                code=re.sub(r'\b'+fn+r'\b',prefix+fn,code)
            return code
        assert functions[name].count(needle)==1,(name,needle)
        source+=rename(functions[name].replace(needle,change))
        for extra in used[1:]: source+=rename(functions[extra])
        groups[f'M{index}']=[]
        for title,block in examples.items():
            if not title.startswith('test_web_windows_'+key): continue
            if key=='m_' and title.rsplit('_',1)[-1] not in ('0','3','10','24'): continue
            if key=='r_' and title.rsplit('_',1)[-1] not in ('84','85','86','87','88'): continue
            if name=='web_reach_enabled' and not any(x in block for x in ['bindings[0]=37','bindings[0]=36']): continue
            if key=='admit_' and title.rsplit('_',1)[-1] not in ('15','16','51'): continue
            fault_title='test_web_'+prefix+title.removeprefix('test_web_')
            source+=rename(block).replace(title,fault_title,1)
            groups[f'M{index}'].append(fault_title)
    path=work/'review.lsrk'
    path.write_text(source)
    data=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000',
                        '--pilot-fuel','200000000',reject=True))
    complete(data,path)
    assert not data['fuel_exhausted']
    bad={f['test']:f['pilot'] for f in data['failures'] if f['pilot']!='Ok(1)'}
    witnesses={}
    for label,names in groups.items():
        hits=[n for n in names if n in bad]
        assert hits,(label,names)
        witnesses[label]=[hits[0],bad[hits[0]]]
    return witnesses
