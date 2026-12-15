"""Run the product plan reader and the cost-law subjects without hardware assertions."""
import os, resource, subprocess
from pathlib import Path
resource.setrlimit(resource.RLIMIT_CORE, (0, resource.getrlimit(resource.RLIMIT_CORE)[1]))
w=Path(os.environ["CC_WORK"])
tests=Path(os.environ["RUST_TREE"])/"engine/core-cost/tests"
laws=(tests/"laws.rs").read_text()
product=(tests/"product.rs").read_text()
def function(text, name):
    start=text.index("fn "+name)
    return text[start:text.index("\n}",start)+2]
helpers="\n".join([function(product,"workspace("), function(product,"plan_of("),
                   "fn none<E>(_: &E) {}",function(laws,"blocked<")])
arms=laws.split("let reading = cheapest(|| match subject {",1)[1].split("\n        });",1)[0]
probe=Path("oracle/law_cells.rs").read_text().replace("/* HELPERS */",helpers).replace("/* SUBJECTS */",arms)
os.environ["RUSTC_WRAPPER"]=str(Path("oracle/link.sh").resolve())
for mode in ("reference","adapter"):
    root=w/mode
    (root/"engine/core-cost/examples/cc_laws.rs").write_text(probe)
    log=w/(mode+".laws.log")
    with (w/(mode+".laws")).open("wb") as out, log.open("wb") as err:
        result=subprocess.run(["cargo","run","--offline","--locked","--release","--target-dir",
                        str(Path(os.environ["CARGO_TARGET_DIR"])/"cc-heap"),"-p","exact-core-cost",
                        "--example","cc_laws"],cwd=root,stdout=out,stderr=err)
    if result.returncode:
        print(log.read_text()[-2400:])
        result.check_returncode()
    for name in ("hello_core","rows_core","notes_core"):
        assert (root/(name+".bin")).read_bytes()==(w/"reference"/(name+".bin")).read_bytes()
subprocess.run(["cmp",w/"reference.laws",w/"adapter.laws"],check=True)
lines=(w/"adapter.laws").read_text().splitlines()
print("Matched",sum(line.startswith("CELL ") for line in lines),"functional law cells")
