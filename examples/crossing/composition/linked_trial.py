"""Ask for the wrong score at an existing entry. Never run a mismatched build."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

laser = os.environ["LASER"]
here = Path(__file__).resolve().parent
src = here.parent/"triples/ochre"
image = Path(sys.argv[1]).resolve()/"first0"
if not __debug__ or not image.is_file():
    raise SystemExit("run with assertions and an existing benchmark")
for name in ("baseline","umlal"):
    p = subprocess.run([laser,"check",src/"probes"/(name+".lsrk")],capture_output=True,text=True)
    if name=="baseline":
        assert not p.returncode
    else:
        assert p.returncode and "unsupported fixed instruction" in p.stderr+p.stdout
        print("authored umlal rejected")
with tempfile.TemporaryDirectory() as tmp:
    d = Path(tmp)
    code = (src/"src/client.lsrk").read_text()
    assert code.count("dc*%4")==1
    (d/"patch.lsrk").write_bytes((src/"src/patch.lsrk").read_bytes())
    for weight in ("4","8"):
        (d/"client.lsrk").write_text(code.replace("dc*%4","dc*%"+weight))
        out = "weight"+weight
        cmd = [laser,"build","client.lsrk","--release","--portable-blocks",
               "--require-linked-entries",image,"--codegen-group","patch,client",
               "--value-result","patch.plain,client.score","--value-calls",
               "--inline-edge","value:client.score=value:patch.plain",
               "--require-object-leaf","patch.value_plain,client.value_score",
               "--symbol-prefix","ochre_","--emit-abi",out,"--static-lib",out+"/lib.a","--json"]
        p = subprocess.run(cmd,cwd=d,text=True,capture_output=True)
        if weight=="4":
            assert not p.returncode, p.stderr
            print("linked weight four accepted")
        else:
            assert p.returncode and "differs from object at byte" in p.stderr, p.stderr
            assert not (d/out).exists()
            print(p.stderr.strip())
