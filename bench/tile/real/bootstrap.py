"""Stage the pinned harness outside git; only recorded path adaptations differ."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
from protocol import HERE, ROOT, STAGE, TILE, run


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--stage-only', action='store_true')
    args=parser.parse_args()
    TILE.mkdir(parents=True, exist_ok=True)
    (TILE/'.build').mkdir(exist_ok=True)
    (TILE/'results').mkdir(exist_ok=True)
    (TILE/'third_party').mkdir(exist_ok=True)
    link=TILE/'third_party/llama.cpp'
    if not link.exists():
        link.symlink_to(STAGE/'llama.cpp')
    import subprocess
    sha=subprocess.check_output(['git','-C',str(STAGE/'llama.cpp'),'rev-parse','HEAD'],text=True).strip()
    if sha!='0c1f39a9ae68d502bc73b2901e6985ae9f4557a1':
        raise RuntimeError('llama.cpp pin mismatch')
    changes = {}
    for source in (ROOT/'bench/tile').iterdir():
        if source.suffix not in ('.py','.mm','.h','.metal','.inc'):
            continue
        text = source.read_text()
        if source.name == 'prefill_build.py':
            text = text.replace("['cargo', 'build',", "['cargo', 'build', '--manifest-path', "+repr(str(ROOT/'Cargo.toml'))+",")
        if source.name == 'pin_environment.py':
            text = text.replace('["git","rev-parse","HEAD"]', '["git","-C",'+repr(str(ROOT))+',"rev-parse","HEAD"]')
        destination = TILE/source.name
        destination.write_text(text)
        changes[source.name] = dict(original_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                                    staged_sha256=hashlib.sha256(destination.read_bytes()).hexdigest())
    (HERE/'results/staged-source-hashes.json').write_text(json.dumps(changes,indent=2)+'\n')
    if args.stage_only:
        return
    env = dict(os.environ, CARGO_TARGET_DIR=str(STAGE/'target'))
    run(['cargo','build','--release','-p','laser-tile','--example','layer_export',
         '--example','prefill_export'],HERE/'results/cargo-rebuild.log',env=env,cwd=ROOT)
    run(['python3',TILE/'decode_run.py','--build','--build-llama','--output-dir',
         TILE/'results/rebuild'],HERE/'results/rebuild-native.log',env=env)
    run(['python3',TILE/'prefill_build.py','--fixture'],HERE/'results/build-prefill.log',env=env)
    status=run(['python3',TILE/'pin_environment.py'],HERE/'results/pin-environment-retry.log',env=env,check=False)
    run(['python3',HERE/'pin_local.py'],HERE/'results/pin-local.log',env=env,cwd=ROOT)
    for name in ('environment.json','environment-commands.json','llama-build-commands.json'):
        if (TILE/'results'/name).exists():
            shutil.copyfile(TILE/'results'/name,HERE/'results'/name)


if __name__ == '__main__':
    main()
