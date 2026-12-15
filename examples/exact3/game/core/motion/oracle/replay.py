import json, os, platform, subprocess
from pathlib import Path
here = Path(os.environ["here"])
def literal(b):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in b) + '"'
rows = Path("words.bin").read_bytes()
code = Path("motion.lsrk").read_text() + (here/"oracle/replay.lsrk").read_text()
Path("tests.lsrk").write_text(code + f'pub fn test_gc_motion_words() -> bool:\n\treturn gc_motion_words({literal(rows)})\n')
subprocess.run([os.environ["LASER"],"test","tests.lsrk"],check=True)
v=json.loads(Path("native.json").read_text())
evidence = dict(compiler_pin=os.environ["compiler_pin"], exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    host=platform.platform(),rungs={"1":dict(command="laser verify motion.lsrk --lean --json",approved=v["lean_approved_sites"],total=v["lean_total_sites"]),
    "2":dict(command="laser test tests.lsrk",vectors=len(rows)//20,tests=1)})
(here/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
