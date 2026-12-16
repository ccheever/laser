"""Negative controls in the isolated bindings package, never in the port."""
import os, re, subprocess, json
from pathlib import Path


def bindings(text):
    def observe(m):
        name=m[1]
        start,body=m[0].split('\n',1)
        assert '    Ok(out_ret)' in body,name
        return start+f'''
    if let Ok(file)=std::env::var("SES_OBSERVE") {{
        use std::io::Write;
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        writeln!(log,"{{}} {name}",std::thread::current().name().unwrap_or("-")).unwrap();
    }}
    if std::env::var("SES_OMIT").as_deref()==Ok("{name}") {{
        eprintln!("omitted {name}");
        return Ok(Default::default())
    }}
'''+body.replace('    Ok(out_ret)',f'''
    if std::env::var("SES_REPLACE").as_deref()==Ok("{name}") {{
        eprintln!("replaced {name}");
        return Ok(Default::default())
    }}
    Ok(out_ret)''')
    return re.sub(r'^pub fn (ses_\w+)\(.*?\) -> Result<[^\n]+? \{\n[\s\S]*?^}',observe,text,flags=re.M)


def bypass(tree,target,env):
    # Obtain the exact binary selected by Cargo. No target-directory glob.
    cmd=['cargo','test','--offline','--locked','--lib','--no-run','--message-format=json','-p','exact-session']
    built=subprocess.check_output(cmd,cwd=tree,env=env,text=True)
    files=[msg['executable'] for msg in map(json.loads,built.splitlines()) if msg.get('executable') and msg['target']['name']=='exact_session']
    exe,=files
    records={}
    for name,case in [('ses_select_node','a_held_selection_edits_the_addressed_call'),
                      ('ses_select_checkpoint','compiled_argument_edits_replay_the_same_source_and_driver_answers'),
                      ('ses_style_replay','compiled_argument_edits_replay_the_same_source_and_driver_answers'),
                      ('ses_studio','ordering_hostless_style_refuses_an_external_save_after_a_board_edit')]:
        results=[]
        for flag,marker in [('',None),('SES_OMIT','omitted '),('SES_REPLACE','replaced ')]:
            p=subprocess.run([exe,case,'--test-threads=1'],cwd=tree/'session',
                env=env if not flag else dict(env,**{flag:name}),capture_output=True,text=True,timeout=180)
            if not flag:
                assert p.returncode==0 and '1 passed' in p.stdout,p.stdout[-1500:]
            else:
                results.append(dict(mode=flag,called=marker+name in p.stdout+p.stderr,
                                    rejected=p.returncode!=0,exit=p.returncode))
        records[name]=dict(case=case,results=results)
        print(name,results,flush=True)
    return {'command':' '.join(cmd),'controls':records}


def held(tree,target,env):
    """Check that even the real CLI and proxy path uses the linked selection."""
    cmd=['cargo','test','--offline','--locked','-p','exact-session','--test','held_style_seeds','--','--test-threads=1']
    trace=target/'selection-held.log'
    attempts=[]
    for flag in ('','SES_OMIT','SES_REPLACE'):
        trace.write_text('')
        options=dict(env,SES_OBSERVE=str(trace))
        if flag: options[flag]='ses_select_node'
        p=subprocess.run(cmd,cwd=tree,env=options,text=True,capture_output=True,timeout=420)
        stdout=p.stdout
        (target/'selection-runs'/('held-'+(flag or 'normal')+'.log')).write_text(stdout+'\n'+p.stderr)
        calls=trace.read_text().splitlines()
        row=dict(mode=flag or 'normal',exit=p.returncode,
                 calls=sum(s.endswith(' ses_select_node') for s in calls),
                 functions=sorted({s.split()[-1] for s in calls if s.split()}))
        if flag:
            row['rejected']=p.returncode!=0 and '1 failed' in stdout and row['calls']>0
            row['output']=stdout[stdout.find('failures:'):].replace(str(tree),'$ORACLE').replace(str(target),'$TARGET').replace(str(target.parent),'$SCRATCH')
        else:
            row['passed']=p.returncode==0 and '1 passed' in stdout and row['calls']>0
        print('held_style_seeds',row['mode'],row['exit'],row['calls'],flush=True)
        attempts.append(row)
    return dict(command=' '.join(cmd),operation='ses_select_node',attempts=attempts,
                passed=attempts[0]['passed'] and all(r['rejected'] for r in attempts[1:]))
