"""Time the Rust-facing loader including page dispatch and returned String."""
from pathlib import Path
import os, tempfile

# Use the same selection, build and Rust body as check.sh bench.
exec(Path("oracle/check.py").read_text().split("with tempfile.TemporaryDirectory(dir=work) as temp:")[0])
with tempfile.TemporaryDirectory(dir=work) as temp:
    d=Path(temp)
    print(build(d,stage(d)))
    adapter=Path("oracle/adapter")
    body=(adapter/"entries.rs").read_text().split("// regions/loader.rs loader_from\n",1)[1].split("\n// ",1)[0]
    source='mod regions_k { include!("abi/regions.rs"); }\n'+reference()
    source+=(adapter/"bridge.rs").read_text().split("fn wire(")[0]+(adapter/"pages.rs").read_text()
    source+=reference().split("{",1)[0].replace("fn loader_from(","fn adapted(")+"{\n"+body+"\n}\n"
    source+=Path("oracle/pages_bench.rs").read_text()
    (d/"adapted.rs").write_text(source)
    run("rustc","--edition=2021","-O","-Awarnings",d/"adapted.rs","-L",d,"-lstatic=regions","-o",d/"adapted")
    Path("paged-baseline.csv").write_text(run(d/"adapted"))
