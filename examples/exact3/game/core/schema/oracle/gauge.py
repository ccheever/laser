"""Replay the three Gauge migrations directly against the published Wire graph."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from replay import literal


def gauge(root):
    laser = os.environ["LASER"]
    work = Path.cwd()/"gauge"
    work.mkdir(exist_ok=True)
    hashes = {}
    for module in ["records.lsrk", "shapes.lsrk"]:
        source = (root.parent/"shared"/module).read_bytes()
        (work/module).write_bytes(source)
        hashes[module] = sha256(source).hexdigest()
    declarations = [
        'from "records.lsrk" import GdsGraph, GdsStatus',
        'from "shapes.lsrk" import gds_graph, gds_shape_decode, gds_shape_declare, gds_shape_evolved, gds_shape_evolve',
    ]
    cases = [line.split()[1:] for line in Path('vectors.txt').read_text().splitlines()
             if line.startswith("evolve ")]
    assert cases and {case[4] for case in cases} == {"0", "7", "3"}
    for index, (old, new, src, defaults, code, ty, tag, answer) in enumerate(cases):
        lines = [
            'var graph=gds_graph()',
            'var words: FixedArray[u64, 512]=fixed_new()',
            'var bytes: FixedArray[u8, 64]=fixed_new()',
            'var mapping: FixedArray[u32, 32]=fixed_new()',
            'var zero: FixedArray[u32, 1]=fixed_new()',
            'let empty=zero.as_slice().take(0)',
            f'let a=gds_shape_decode(edit graph:, edit words: words.as_mut_slice(), src: {literal(old)})',
            f'let b=gds_shape_declare(edit graph:, edit words: words.as_mut_slice(), edit bytes: bytes.as_mut_slice(), wire: {literal(new)}, names: b"", types: b"", defaults: {literal(defaults)}, retired: empty, marks: empty)',
            'if a.code!=0 or b.code!=0: return false',
            'let plan=gds_shape_evolved(graph:, words: words.as_slice(), old: a.shape, now: b.shape, ty: 0, edit mapping: mapping.as_mut_slice())',
            f'if plan.code!={code} or plan.ty!={ty} or plan.tag!={tag}: return false',
        ]
        if code == "0":
            lines += [
                'var dst: FixedArray[u8, 32]=fixed_new()',
                'var offsets: FixedArray[u32, 32]=fixed_new()',
                f'let value=gds_shape_evolve(graph:, words: words.as_slice(), bytes: bytes.as_slice(), old: a.shape, now: b.shape, src: {literal(src)}, edit dst: dst.as_mut_slice(), edit offsets: offsets.as_mut_slice(), fault: 0, read_limit: 4294967295)',
                f'let expected={literal(answer)}',
                'if value.code!=0 or value.written!=expected.len: return false',
                'for i in 0..<expected.len:',
                '\tif expected[i]!=dst[i]: return false',
            ]
        lines.append('return true')
        declarations.append(f'pub fn test_gc_schema_gauge_{index}() -> bool:\n\t'+'\n\t'.join(lines))
    text = '\n\n'.join(declarations)+'\n'
    entry = work/"migrations.lsrk"
    entry.write_text(text)
    log = subprocess.check_output([laser,"test",entry.name,"--target=native64","--json"],cwd=work,text=True)
    (work/"native.json").write_text(log)
    results = json.loads(log)
    assert results["ok"] and results["passed"] == len(cases)
    assert len(results["entries"]) == 1 and results["entries"][0]["status"] == "complete"
    entry.write_text(text.replace("pub fn test_gc_", "@export_abi\npub fn test_gc_"))
    subprocess.run([laser,"build",entry.name,"--target=wasm32","--release","-o","replay.wasm"],cwd=work,check=True)
    subprocess.run(["node",root/"oracle/wasm.mjs",str(len(cases))],cwd=work,check=True)
    return dict(native=results["passed"], wasm=len(cases), sha256=hashes)
