"""Replay the recorded payload results through one isolated Wasm build."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from replay import tree_packets
from source import assemble


def run(root):
    oracle = root/'oracle'
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        source = assemble(root, work, {'payload'})
        key = 'from "policy.lsrk" import '
        assert source.count(key)==1
        source = source.replace(key, key+'xtc_component_id, xtc_component_wire, ')
        trial = (oracle/'walk.lsrk').read_text()+'\n'+(oracle/'private.lsrk').read_text()
        (work/'probe.lsrk').write_text(source+trial)
        packets = tree_packets([json.loads(line) for line in (oracle/'directories.jsonl').read_bytes().splitlines()])
        (work/'packets.json').write_text(json.dumps(packets))
        for name in ('vectors.jsonl', 'wasm.js'):
            shutil.copyfile(oracle/name, work/name)
        subprocess.run([os.environ['LASER'], 'build', 'probe.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'xtc.wasm'], cwd=work, check=True)
        subprocess.run(['node', 'wasm.js'], cwd=work, check=True)


if __name__ == '__main__':
    run(Path.cwd())
