"""After a stack abort, run every unreported test in smaller batches."""
from pathlib import Path
import re
import subprocess
import sys


def recover(binary, log, tree):
    listing=subprocess.check_output([binary,'--list'],cwd=tree/'contract/cli',text=True)
    all_names=re.findall(r'^(.+): test$',listing,re.M)
    seen=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED|ignored)',log.split('Running tests/it/main.rs')[-1].split('     Running ')[0],re.M))
    missing=[n for n in all_names if n not in seen]
    assert all_names and seen
    print('total',len(all_names),'unreported',len(missing),flush=True)
    while missing:
        size=1 if missing[0].startswith('stack_depth::') else 32
        batch,missing=missing[:size],missing[size:]
        result=subprocess.run([binary,'--test-threads=1','--exact',*batch],cwd=tree/'contract/cli',
                              text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout,flush=True)
        if result.returncode not in (0,101):
            if len(batch)==1:
                print('ABORT',batch[0],result.returncode,flush=True)
            else:
                done=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED|ignored)',result.stdout,re.M))
                remaining=[n for n in batch if n not in done]
                if remaining:
                    print('ABORT',remaining[0],result.returncode,flush=True)
                    missing=remaining[1:]+missing


if __name__=='__main__':
    recover(Path(sys.argv[1]).resolve(),Path(sys.argv[2]).read_text(),Path('tree').resolve())
