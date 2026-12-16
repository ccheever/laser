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

def generated(work,oracle,run,evidence,count):
    import json
    import re
    tree=Path(os.environ['RUST_TREE']).resolve()/'game'
    src=(tree/'android/examples/bake_shaders.rs').read_text()
    # Keep the original argument parser. Capture the diagnostic and exit
    # sites as tagged returns and stop immediately before the first I/O.
    lookup=src[src.index('fn find_game'):src.index('#[cfg',src.index('fn find_game'))]
    verify=src[src.index('    if args.first()'):src.index('        for raw_path')]
    write=src[src.index('    if args.first()',src.index('        for raw_path')):src.index('        let game = match find_game')]
    directory=src[src.index('    if args.len() != 1'):src.index('    let directory')]
    parser=verify+'return Plan::Verify;\n}\n'+write+'return Plan::Write(name,out,meta_path);\n}\n'+directory+'Plan::Directory'
    def refusal(m):
        code=next(i+1 for i,err in enumerate(errors) if m[1].startswith(err))
        return f'return Plan::Error({code});'
    parser,n=re.subn(r'eprintln!\(\s*"([^"]+)"\s*\);\s*std::process::exit\(2\);',refusal,parser)
    assert n==5
    (work/'args.rs').write_text(lookup+'fn stock(args:&[String])->Plan{\n'+parser+'\n}')
    os.environ['GA_ARGS']=str(work/'args.rs')
    fixture=(tree/'android/tests/hosted/bake.rs').read_text()
    (work/'fixture.rs').write_text(fixture[fixture.index('use exact_android_shell'):])
    os.environ['GA_BAKE_FIXTURE']=str(work/'fixture.rs')
    build=run('cargo','build','--offline','--locked','--example','bake_shaders','-p','exact-game-android','--features','readings','--message-format=json',cwd=tree)
    opts=['rustc','--edition=2021','-O','-C','overflow-checks=yes','-L','native='+str(work),'-l','static=ga']
    opts.extend(['-L','native='+str(Path(os.environ['CARGO_TARGET_DIR'])/'alsa')])
    for line in build.splitlines():
        msg=json.loads(line)
        if msg['reason']=='compiler-artifact':
            for file in msg['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    opts.extend(['-L','dependency='+str(Path(file).parent),'--extern',msg['target']['name']+'='+file])
    subprocess.run(opts+[oracle/'grammar.rs','-o','grammar'],cwd=work,check=True)
    evidence['commands'].append('rustc -O -C overflow-checks=yes oracle/grammar.rs with original parser and example dependencies')
    evidence['grammar']=run('./grammar',count,cwd=work).strip()
    print(evidence['grammar'],flush=True)
