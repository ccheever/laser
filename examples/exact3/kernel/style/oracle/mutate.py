"""Replay checked-in answers in kmutate's copy of the crate."""
from pathlib import Path
import os, sys

unit = sys.argv.pop()
from check import source, base_text, schema_provider, laser, generator_vectors

numeric = ["vendor/num/"+f for f in ["records","decimal","writer","lib","digits","text","utf8"]]
runtime = ["types","words","position_try","ratio","style_viewport"]
build = ["build_validate","build_codec","debug_data","debug","build_defaults",
         "build_templates","build_storage","build_sections","build_dynamic","build_driver","generated","error_names","error","build_shape","build_input","build_host","masks","transfer"]
targets = {
    "words": ["tactic","attempts","pretty","ratio","length"],
    "position_try": ["tactic","attempts","pretty"],
    "ratio": ["ratio"],
    "style_viewport": ["basis","length"],
    "lib": ["diagnostic"],
    "error": ["error"],
    "masks": ["masks"],
    "transfer": ["transfers"],
    "build_host": ["host"],
    "build_input": ["input"],
    "build_shape": ["input"],
    "generated": ["safe_area"],
    "build_validate": ["validate","rowcode"],
    "build_codec": ["codec","rowcode","driver"],
    "build_defaults": ["defaults"],
    "build_storage": ["storage"],
    "build_templates": ["storage"],
    "debug": ["defaults"],
    "debug_data": ["defaults"],
    "build_driver": ["driver"],
    "build_dynamic": ["driver"],
    "build_sections": ["driver"],
}
cases = {name:[] for name in targets[unit]}
if unit in ["masks","transfer"]:
    code=source([unit])
elif unit=="lib":
    code=source([base_text,"types","vendor/num/utf8","lib"])
elif unit=="position_try":
    code=source([base_text,"types","words","position_try"])
else:
    code=source([base_text]+numeric+runtime)
    if unit in build:
        code+=schema_provider()+source(build)
for path in ["oracle/vectors.txt","oracle/schema_vectors.txt","oracle/host_vectors.txt"]:
    for line in Path(path).read_text().splitlines():
        name, raw = line.split()
        if name in cases:
            cases[name].append(bytes.fromhex(raw))
for key, rows in cases.items():
    assert rows
    if key in ("validate","rowcode","codec","defaults","storage","driver","error","input","masks","transfers"):
        code+=generator_vectors(key,rows)
    else:
        payload="".join("\\x%02x"%b for b in b"".join(rows))
        code+=f'const KS_{key.upper()}: Slice[u8]=b"{payload}"\n'+Path("oracle/"+key+".lsrk").read_text()
    code+='\n'
path=Path(os.environ["KMUTATE_ROOT"])/"replay.lsrk"
path.write_text(code)
os.execv(laser,[laser,"test",str(path),"--json"])
