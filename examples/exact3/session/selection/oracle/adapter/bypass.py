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
