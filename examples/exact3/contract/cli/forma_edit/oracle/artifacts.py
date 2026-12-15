"""Resolve the exact linked files from the pinned Cargo invocation."""
import json
from stage import *
import suites

command=['cargo','test','--offline','--locked','--no-run','--message-format=json',
         '-p','contract','--bin','contract']
def build():
    env=suites.environment()
    r=subprocess.run(command,cwd=tree,env=env,stdout=subprocess.PIPE,text=True)
    if r.returncode:
        for line in r.stdout.splitlines():
            m=json.loads(line).get('message',{})
            if isinstance(m,dict):print(m.get('rendered',''))
        r.check_returncode()
    (work/'artifacts.log').write_text(r.stdout)
    return [json.loads(line) for line in r.stdout.splitlines()]

def rustc(source,records,names):
    dirs=set()
    libs={}
    for obj in records:
        if obj['reason']!='compiler-artifact': continue
        for file in map(Path,obj['filenames']):
            if file.suffix not in ('.rlib','.so','.dylib'): continue
            dirs.add(file.parent)
            if file.suffix=='.rlib':
                # The normal CLI target includes raw_value. Cargo also
                # reports a separate build dependency without this feature.
                name=obj['target']['name']
                if name not in libs or 'raw_value' in obj['features']:libs[name]=file
    args=['--edition=2024','-Awarnings','-O',source+'.rs','-L','native=.','-l','static=forma_edit']
    for directory in sorted(dirs): args.extend(['-L','dependency='+str(directory)])
    for name in names:args.extend(['--extern',name+'='+str(libs[name])])
    (work/(source+'.args')).write_text('\n'.join(args)+'\n')
    return ['rustc','@'+source+'.args']
