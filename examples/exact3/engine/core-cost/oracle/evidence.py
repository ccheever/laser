import csv,json, os, platform, subprocess
from pathlib import Path
w=Path(os.environ["CC_WORK"])
faults=[row for f in map(Path,Path("modules").read_text().split()) if len(f.parts)==1 for row in csv.DictReader(open(w/(f.name+".tsv")),delimiter="\t")]
data=dict(rust_pin=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],host=platform.platform(),
          rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
          rung1=dict(command="laser build library.lsrk --release --lean [--target=wasm32]",builds=2,lean=(w/"build").read_text().splitlines()[2].strip()),
          rung2=dict(command="rustc oracle/grid.rs && grid; laser test replay.lsrk",grid=len((w/"grid.tsv").read_text().splitlines()),source=32,kmutate=dict(command="bash oracle/km.sh *.lsrk",seeded=len(faults),refused=sum(row["result"]=="refused" for row in faults)),mutations=1,tests=(w/"test").read_text().split(": ")[-1].strip()),
          rung3=dict(dependents=0))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
