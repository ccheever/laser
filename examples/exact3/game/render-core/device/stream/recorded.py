"""Reissue shader commands within real renderer and particle frames."""
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE=Path(__file__).resolve().parent


def replay(work, directory, packets, stock):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'render-stream-gpu'
    stage=Path(tempfile.mkdtemp(prefix='real-stream.',dir=work))
    (stage/'binding').mkdir()
    shutil.copyfile(work/'joined-abi/joined.rs',stage/'binding/module.rs')
    shutil.copyfile(work/'joined.wasm',stage/'module.wasm')
    shutil.copyfile(HERE/'recorded.rs',stage/'recorded.rs')
    subprocess.run(['cargo','build','--offline','--locked','--release','--lib','--target-dir',target],
                   cwd=stock/'gpu/device',check=True)
    subprocess.run(['rustc','--edition=2024','-O','recorded.rs','--extern',
                    'exact_gpu_device='+str(target/'release/libexact_gpu_device.rlib'),
                    '-Lnative='+str(work),'-lstatic=joined','-o','recorded'],cwd=stage,check=True)
    files=[]
    for name,meta in sorted(packets.items()):
        data=(directory/name).read_bytes()
        assert len(data)==meta['bytes'] and sha256(data).hexdigest()==meta['sha256']
        while data:
            if name.endswith('.bin'):
                n=int.from_bytes(data[:4],'little')
                data=data[4:]
            else:
                n=len(data)
            assert 0<n<=len(data) and data[:4]==b'EGPU'
            path=stage/f'{len(files)}.egpu'
            path.write_bytes(data[:n])
            data=data[n:]
            files.append(path.name)
    rows=subprocess.check_output(['./recorded',*files],cwd=stage)
    (stage/'rows').write_bytes(rows)
    proof=json.loads(subprocess.check_output(['node',HERE/'recorded.js'],cwd=stage))
    assert proof==dict(count=10,modules=4,commands=165,wire=64212,sources=45998)
    proof.update(archive_sha256=sha256((work/'libjoined.a').read_bytes()).hexdigest(),
                 packets=packets, encodings=['recorded','live'],targets=['native64','wasm32'],
                 short_refusals_per_target=8)
    return proof


if __name__=='__main__':
    source=Path(sys.argv[2]).resolve()
    packets=json.loads(Path(sys.argv[3]).read_text())['packets']
    proof=replay(Path(sys.argv[1]).resolve(),source,packets,Path(os.environ['RUST_TREE']))
    print(json.dumps(proof,indent=2))
