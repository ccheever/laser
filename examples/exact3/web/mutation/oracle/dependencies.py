"""Use only artifacts that Cargo reported for this build of the pinned workspace."""
from pathlib import Path
import json,os,shutil
from suites import offline

def build(work,run):
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    cmd=['cargo','build','--offline','--locked','--message-format=json','--manifest-path',
         tree/'web/Cargo.toml','-p','exact-kernel-style']
    output=run(*offline(cmd))
    libraries={}
    search=set()
    for line in output.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact':continue
        for file in map(Path,item['filenames']):
            if file.suffix in ('.rlib','.so','.dylib'):
                search.add(file.parent)
            if file.suffix=='.rlib' and item['target']['name'] in ('serde_json','exact_kernel_style'):
                libraries[item['target']['name']]=file
    assert set(libraries)=={'serde_json','exact_kernel_style'},libraries
    for name,file in libraries.items():
        (work/(name+'.args')).write_text(''.join('-Ldependency='+str(d)+'\n' for d in sorted(search))+
            '--extern\n'+name+'='+str(file)+'\n')
