"""One damaged copy per behavior. Run each original assertion on its own mutant."""
import hashlib, json, os, re, subprocess, tempfile
from pathlib import Path
import join, replay

# name, changed function, before, after, vector test
seeds=[
    ('usage','main','argc!=1','argc==1','usage_2'),
    ('exit','main','if not finished','if finished','cli_state'),
    ('separator','messages','b"\\n"','b" "','messages'),
    ('roster_order','package','wv_schema','kb_schema','roster_39'),
    ('tier_slot','tags','i==11','i==10','roster_39'),
    ('wave_slot','tags','i==12','i==11','roster_39'),
    ('projection','schemas','tags: false','tags: true','schemas_40'),
    ('support','support','return ms_host_support_table_generate(s: rows.as_slice().take(as_u32(size)), edit dst:)',
     'return mr_schemas(edit dst:)','support_59'),
    ('version','manifest','ms_blank(version)','version.len==0','manifest_83'),
    ('digest','manifest','digest.len!=64','digest.len<64','manifest_85'),
    ('prefix','entry','@exact/','@other/','manifest_60'),
    ('uri','entry','/packages/','/package/','manifest_60'),
    ('tier','tier','tier1-a','tier1-b','tier_75'),
    ('wave','wave','wave1-b','wave1-a','wave_79'),
    ('substitution','sanitize','<workspace>','<root>','sanitize_61'),
    ('overlap','replace','p+=key.len','p+=1','sanitize_90'),
    ('map_overwrite','read_map','b: best)<=0','b: best)<0','decode_22'),
    ('entry_field','key','package_id','packageId','encode_15'),
    ('name','prepare','.json','.text','prepare_41'),
    ('plan','plan','ms_open(tag: 6','ms_open(tag: 7','plan_152'),
    ('preflight','step','advance=n==5 and mode!=2','advance=mode!=2','fs_10'),
    ('real_dir','step','if status==0:\n\t\t\t\tnext=MR_OPEN', 'if status!=0:\n\t\t\t\tnext=MR_OPEN', 'fs_5'),
    ('drift','step','status!=0 or not ms_is','status!=0 or ms_is','fs_0'),
    ('sort','next','b: best+5)<=0','b: best+5)<0','fs_0'),
    ('temporary','step','.tmp','.bak','fs_2'),
    ('close','step','next=MR_CLOSE','next=MR_RENAME','fs_2'),
    ('write_failure','step','failed=status','failed=0','fs_3'),
    ('cleanup','step','next=MR_REMOVE\n\t\t\telse:', 'next=MR_RENAME\n\t\t\telse:', 'fs_4'),
    ('stale','step','completed!=state[0]','false','retry'),
]

def functions(text):
    head=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)')
    starts=list(head.finditer(text))
    return {m[1]:text[m.start():starts[i+1].start() if i+1<len(starts) else len(text)]
            for i,m in enumerate(starts)}

def variant(name,fn,old,new,case):
    key='mr_'+fn
    assert key in items
    assert items[key].count(old)==1,(name,old)
    changed={key}
    while True:
        more={k for k,v in items.items() if set(re.findall(r'\bmr_\w+\b',v))&changed}
        if not more-changed: break
        changed.update(more)
    snippet='\n'.join(v.replace(old,new) if k==key else v for k,v in items.items() if k in changed)
    assertion=tests['test_'+case]
    assert set(re.findall(r'\bmr_\w+\b',assertion))&changed
    snippet=snippet.replace('@export_abi\n','').replace('pub fn ','fn ')
    snippet+='\n'+assertion.replace('test_'+case,'test_seed_'+name)
    return re.sub(r'\bmr_\w+\b',lambda m:'seed_'+name+'_'+m[0] if m[0] in changed else m[0],snippet)

body=join.join()[0]
items={}
for p in sorted(Path('.').glob('*.lsrk')):
    items.update(functions(p.read_text()))
tests=functions('\n'.join(text for _,text in replay.cases()))
source=body+'\n'+'\n'.join(variant(*seed) for seed in seeds).expandtabs(2)
with tempfile.TemporaryDirectory() as d:
    Path(d,'seeds.lsrk').write_text(source)
    cmd=[os.environ['LASER'],'test','seeds.lsrk','--json','--pilot-fuel','1000000000']
    p=subprocess.run(cmd,cwd=d,capture_output=True,text=True)
    if p.returncode!=1 or not p.stdout:raise RuntimeError(p.stdout[:500]+p.stderr[:500])
    result=json.loads(p.stdout)
    assert result['entries'][0]['status']=='complete' and not result['entry_errors'],p.stdout[:1000]
    refused={f['test'] for f in result['failures'] if f['pilot']=='Ok(0)' and f['o3_success'] and f['checked_success']}
    wanted={'test_seed_'+s[0] for s in seeds}
    assert refused==wanted and result['failed']==len(wanted),(wanted-refused,p.stdout[:700])
    report=dict(compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip(),
                command='python3 -B oracle/seeded.py',sha256=hashlib.sha256(source.encode()).hexdigest(),
                refused=len(refused),arms=result['arms'],mutations=seeds)
    Path('oracle/mutations.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Behavior mutations refused',len(refused))
