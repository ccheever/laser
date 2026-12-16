"""Run only the affected vector program in a kmutate checkout."""
import os,subprocess,sys
from pathlib import Path
import mutants,owned

def run(*args):
    return subprocess.run(args,check=True,stdout=subprocess.PIPE,text=True,
                          timeout=60 if args[0]=='node' else None).stdout

def main(stage,name):
    root=Path(os.environ['TMPDIR'])
    replay=owned.replay if name.startswith('state/') else mutants.replay
    assert stage in ['fast','full']
    replay(name,root,os.environ['LASER'],run)
    if stage=='full':
        # Require the same answers with release optimizations too.
        def optimized(*args):
            return run(*('--release' if a=='--dev' else a for a in args))
        replay(name,root,os.environ['LASER'],optimized)

if __name__=='__main__':
    main(*sys.argv[1:])
