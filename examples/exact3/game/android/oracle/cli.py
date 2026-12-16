"""Treat the unmodified example as a subprocess because it calls process::exit."""
import os
import subprocess
from pathlib import Path
from hashlib import sha256

cases = [
    '', '--verify', '--verify unknown.shaders', '--game', '--game drift',
    '--game drift --out', '--game --out', '--game drift unexpected',
    '--game unknown --out one', 'a b', '--game a --game',
    '--game drift --out one --out', '--game drift --out drift.shaders --meta drift.meta',
    '--game drift --out one --game greybox --out greybox.shaders --meta',
    '--verify drift.shaders greybox.shaders', 'bundles',
]
errors=['usage: bake_shaders <directory>', 'usage: bake_shaders --verify',
        'unexpected argument', 'missing --game', 'missing --out']
def capture(work, folder):
    directory=work/folder
    directory.mkdir()
    vector=bytearray()
    trace=bytearray()
    for case in cases:
        args=case.split()
        proc=subprocess.run([Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/bake_shaders',*args],
                            cwd=directory,capture_output=True)
        status=proc.returncode
        if status==2:
            tag=next(i+1 for i,e in enumerate(errors) if proc.stderr.startswith(e.encode()))
        elif status==1 and b'unknown game' in proc.stderr:
            tag=6 if args[0]=='--game' else 7
        else:
            if status!=0:
                if args[0]=='--verify':
                    assert status==1 and b'read drift.shaders failed' in proc.stderr
                else:
                    assert status==(1 if args[0]=='--game' else 101) and b'cannot run spirv-val:' in proc.stderr,proc.stderr
            tag=8 if args[0]=='--verify' else 9 if args[0]=='--game' else 10
        vector.extend([tag,len(args)])
        for arg in args+['']*(10-len(args)):
            word=arg.encode()
            assert len(word)<=20
            vector.append(len(word))
            vector.extend(word.ljust(20,b'\0'))
        # Panic sites include the line number in the source and a thread id.
        err=proc.stderr
        if status==101: err=err[err.index(b'bake Vulkan shader bundle:'):]
        trace.extend(sha256(bytes([status])+proc.stdout+b'\0'+err).digest())
    if (directory/'drift.meta').is_file():
        for game in ['drift','greybox']:
            name=game+'.shaders'
            assert (directory/name).read_bytes()==(directory/'bundles'/name).read_bytes()
    (work/(folder+'.trace')).write_bytes(trace)
    return vector
