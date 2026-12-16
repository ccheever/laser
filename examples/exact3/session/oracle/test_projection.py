"""Interoperate with the unchanged engine API and core-engine captures."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

from replay_result import complete


def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def packed(words):
    return literal(struct.pack(f'<{len(words)}Q',*words))


def check(dest):
    api=Path("../engine/api")
    projection=Path("../engine/core-engine/projection")
    captures=projection/"oracle/image.jsonl"
    provider=Path("shared/image_projection.lsrk")
    shutil.copyfile(provider,dest/provider.name)
    # Use the API owner's assembler over the original order, without
    # adding the API's own test directory to the separate consumer.
    for name in ["order","oracle/join.py",* (api/"order").read_text().splitlines()]:
        (dest/name).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(api/name,dest/name)
    subprocess.run([sys.executable,"oracle/join.py","api.lsrk"],cwd=dest,check=True)
    source=['from "image_projection.lsrk" import SesImageProjection, SesImageChange, ses_image_add, ses_image_packet, ses_image_changes',
            (dest/"api.lsrk").read_text(),(projection/"image_sizes.lsrk").read_text(),
            Path("oracle/image_projection.lsrk").read_text()]
    counts=Counter()
    for i,line in enumerate(captures.read_text().splitlines()):
        words,pool,verdict,answer=json.loads(line)
        assert len(words)>=7 and (len(words)-7)%16==0
        reports=[]
        for j in range(7,len(words),16):
            reports.extend([*words[j:j+5],words[j+5]|(words[j+6]<<32)])
        counts[verdict]+=1
        source.append(f'pub fn test_ses_image_capture_{i}() -> bool:\n'
                      f'\treturn ses_image_capture(raw: {packed(reports)},pool: {literal(pool)},'
                      f'expected: {packed(words)},answer: {packed(answer)},verdict: {verdict})\n')
    entry=dest/"capture.lsrk"
    entry.write_text("\n".join(source))
    def laser(*args):
        p=subprocess.run([os.environ["LASER"],*args],cwd=dest,capture_output=True,text=True,
                         env={**os.environ,"TMPDIR":str(dest)})
        if p.returncode:
            print((p.stdout+p.stderr)[:2000])
            p.check_returncode()
        return p.stdout
    test=complete(json.loads(laser("test",entry.name,"--json")),entry.name)
    assert test["ok"] and not test["fuel_exhausted"]
    assert set(test["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert test["passed"]==sum(counts.values())>=50
    laser("build",entry.name,"--lean","--release","--target=wasm32","-o","capture.wasm")
    wasm=int(subprocess.check_output(["node","checks/oracle/wasm.js",dest/"capture.wasm"]))
    assert wasm==test["passed"]
    files=[provider,captures,projection/"image_sizes.lsrk",dest/"api.lsrk",entry]
    report=dict(compiler_pin=os.environ["K_PIN"],cases=test["passed"],arms=test["arms"],
                wasm=wasm,verdicts=counts,sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files})
    Path("oracle/image_projection.json").write_text(json.dumps(report,indent=2)+"\n")
    print(test["passed"],test["arms"],wasm,"wasm32",dict(counts))


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as scratch:
        check(Path(scratch).resolve())
