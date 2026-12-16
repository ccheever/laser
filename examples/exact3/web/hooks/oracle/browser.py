from suites import runtime,work,tree
import re,subprocess,os,json
from pathlib import Path

def browser(label='adapter'):
    name='browser' if label=='adapter' else label+'-browser'
    log=(work/(label+'-form.log')).read_text()
    binary=Path(re.search(r'Running tests/form.rs \((.+)\)',log)[1])
    env=runtime()
    calls=work/(name+'.calls')
    calls.write_text('')
    env['HOOK_CALLS']=str(calls)
    runner=next(v for k,v in env.items() if k.startswith('CARGO_TARGET_') and k.endswith('_RUNNER'))
    command=[runner,binary,'--exact','--ignored','form_uses_the_runner_answers_in_chromium']
    p=subprocess.run(command,cwd=tree,env=env,text=True,stderr=subprocess.STDOUT,stdout=subprocess.PIPE)
    (work/(name+'.log')).write_text(p.stdout)
    print(p.stdout[-600:])
    result=dict(command='offline runner <form test binary> --exact --ignored form_uses_the_runner_answers_in_chromium',
        exit=p.returncode,calls=len(calls.read_text().splitlines()),
        output=[s for s in p.stdout.splitlines() if 'standalone form ships' in s or 'error: the form' in s or 'test result:' in s][:6])
    (work/(name+'.json')).write_text(json.dumps(result))
    return result
if __name__=='__main__':browser()
