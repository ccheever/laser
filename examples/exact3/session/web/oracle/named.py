"""Run each fault on its reachable Wasm cases before the complete native replay."""
from pathlib import Path
import shutil
import tempfile
from inputs import complete
from mutations import mutations, reviewer_faults, followup_faults

def named(src,tests,work,run,test):
    files={path:path.read_text() for path in Path('.').rglob('*.lsrk')
           if 'oracle' not in path.parts and 'repro' not in path.parts}
    tried=set()
    refused=[]
    fast=[]
    with tempfile.TemporaryDirectory(dir=work) as folder:
        copy=Path(folder)/'copy'
        copy.mkdir()
        for directory in ('oracle','vendor','generated','repro'):
            shutil.copytree(directory,copy/directory)
        for path in Path('.').glob('*.lsrk'):
            shutil.copyfile(path,copy/path.name)
        for name,before,after in mutations()+reviewer_faults()+followup_faults():
            assert src.count(before)==1,(name,before)
            file,=[f for f,text in files.items() if before in text]
            assert files[file].count(before)==1
            command=['python3','-B','oracle/mutant.py',file]
            if file not in tried:
                run(*command,cwd=copy)
                tried.add(file)
            path=copy/file
            path.write_text(files[file].replace(before,after))
            result=run(*command,cwd=copy,fail=False)
            path.write_text(files[file])
            if result.returncode==1 and not result.stderr:
                fast.append(name)
            else:
                rejected=test(src.replace(before,after),tests,work/'broken.lsrk')
                assert rejected.returncode!=0 and complete(rejected,work/'broken.lsrk')['failed']>0,name
            refused.append(name)
    return dict(mutations_refused=refused,fast_refusals=fast)
