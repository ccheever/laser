"""Join the mutated copy and stop at the first mismatch."""
import json, os, subprocess, sys
from pathlib import Path

# The compiler can be slow on a busy host. Limit only the resulting
# executable, whose unchanged replay normally takes well under a second.
LIMIT=30

def run(folder, stage):
    parts = ['header', *Path(folder/'order').read_text().split(), stage]
    source = ''.join((folder/name).read_text()+'\n' for name in parts)
    (folder/'trial.lsrk').write_text(source)
    program=folder/'trial-exe'
    program.unlink(missing_ok=True)
    subprocess.run([os.environ['LASER'],'build','trial.lsrk','--exe',program.name,
                    '--entry','audit_main'], cwd=folder, stdout=subprocess.PIPE, check=True)
    try:
        p=subprocess.run(['./'+program.name],cwd=folder,stdout=subprocess.PIPE,
                         text=True,timeout=LIMIT,check=True)
    except subprocess.TimeoutExpired:
        if 'EMIT_SAMPLE' in os.environ:
            # Keep a changed program that runs forever distinguishable
            # from a compile refusal or a wrong answer in the trial table.
            file=os.environ['EMIT_SAMPLE']
            work=Path(os.environ['EMIT_WORK'])
            original=(work/'sampled'/file).read_text().splitlines()
            mutated=(folder/file).read_text().splitlines()
            delta=[(i+1,b) for i,(a,b) in enumerate(zip(original,mutated)) if a!=b]
            with (work/'limits.jsonl').open('a') as out:
                print(json.dumps([file,stage,LIMIT,delta]),file=out)
        raise
    return int(p.stdout.strip())

if __name__ == '__main__':
    raise SystemExit(int(run(Path.cwd(), sys.argv[1]) != 0))
