"""Skip one linked ABI call per run and require the normal observation to fail."""
import json
import re
import subprocess
import integrate as suite


def require_call(output, case, name):
    calls=re.findall(r'DERIVES_CALL (\S+) (web_\w+)',output)
    assert (case,name) in calls,(case,name)


def verify(results):
    choices = {}
    for group in ('focused','fixtures'):
        log = (suite.work/(group+'.log')).read_text()
        for block in re.split(r'(?m)(?=^ +Running )',log):
            path = re.search(r'(?m)^ +Running .+? \(([^\n]+)\)$',block)
            if not path:
                continue
            for case,name in re.findall(r'DERIVES_CALL (\S+) (web_\w+)',block):
                choices.setdefault(name,(case,path[1],block))
    assert set(choices)=={name for group in ('focused','fixtures')
                          for row in results[group]['calls'].values() for name in row}
    refused={}
    for name,(case,path,block) in sorted(choices.items()):
        require_call(block,case,name)
        cmd=[path,'--exact',case,'--include-ignored','--nocapture']
        output=subprocess.run(cmd,cwd=suite.tree/'web',text=True,timeout=90,
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                              env=dict(suite.env,DERIVES_TRACE='1',DERIVES_SKIP=name))
        assert 'DERIVES_BYPASS '+name in output.stdout, (name,case,output.stdout[-500:])
        try:
            require_call(output.stdout,case,name)
        except AssertionError:
            refused[name]={'case':case,'exit':output.returncode,
                           'rejected_by':'libtest' if output.returncode else 'missing call'}
        else:
            raise AssertionError('bypass accepted '+name)
    assert refused
    (suite.work/'bypass.json').write_text(json.dumps(refused,indent=2)+'\n')
    return refused
