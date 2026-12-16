import subprocess as sp, json, os
from pathlib import Path as P

def libraries(tree):
    cmd=['cargo','build','--offline','--locked','-p','exact-static-web','--message-format=json']
    args=[]
    paths=set()
    libs={}
    for line in sp.check_output(cmd,cwd=tree,text=True,env=dict(os.environ,CARGO_TARGET_DIR=str(P(os.environ['CARGO_TARGET_DIR'])/'surfaces-reference'))).splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for path in item['filenames']:
            if path.endswith(('.rlib','.dylib','.so')):
                paths.add(P(path).parent)
                libs[item['target']['name']]=path
    for path in sorted(paths): args.extend(['-L',f'dependency={path}'])
    for name in ['exact_static_web','serde_json','brotlic']:
        args.extend(['--extern',f'{name}={libs[name]}'])
    return args

def compile_rs(d,libs,name,source):
    path=d/(name+'.rs')
    path.write_text(source)
    sp.run(['rustc','--edition=2021','-O','-Adead_code',path,*libs,'-o',d/name],check=True)
    return d/name
