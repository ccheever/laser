from pathlib import Path
import json

def libraries(log,work):
    libs={}
    paths=set()
    for row in map(json.loads,log.splitlines()):
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.dylib','.so')):
                paths.add(Path(f).parent)
                libs[row['target']['name']]=f
    flags=['-Ldependency='+str(p) for p in sorted(paths)]
    for name in ['exact_static_web','serde_json','contract','sha2']:
        flags+=['--extern',name+'='+libs[name]]
    path=work/'rust.args'
    path.write_text('\n'.join(flags)+'\n')
    return ['--cfg','link_web','@'+str(path)]
