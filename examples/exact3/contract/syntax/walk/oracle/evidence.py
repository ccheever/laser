import json, os, platform, subprocess
from pathlib import Path
group = Path(__file__).resolve().parents[1]
def pin(name, env):
    return (Path(os.environ["KPORT"])/name).read_text().strip() if 'KPORT' in os.environ else os.environ[env]
report = dict(host=platform.platform(), rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    compiler=pin("compiler-pin","K_PIN"), exact3=pin("exact3-pin","EXACT3_PIN"),
    lean=[x for x in Path('verify.log').read_text().splitlines() if 'LEAN ' in x],
    rung1=['laser verify walk.lsrk --lean --target=native64','laser build walk.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libwalk.a','laser build walk.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_binds_is_empty'],
    differential={'command':'laser test cases.lsrk','observations':len(Path("binds.txt").read_text().splitlines()),'output':Path("parity.log").read_text()})
(group/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
