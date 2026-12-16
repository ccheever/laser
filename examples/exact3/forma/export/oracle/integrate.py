import sys, json, importlib.util
from pathlib import Path
import check as c
import production
import aggregate

def run():
    c.work=c.target_dir/"forma-export-full"
    c.abi=c.work/"abi"
    c.abi.mkdir(exist_ok=True,parents=True)
    c.stage=c.report["rung3"]
    groups=aggregate.manifest()
    adapters=[]
    for name in groups[1:]:
        path=Path(name)/"oracle/prepare.py"
        if path.is_file():
            spec=importlib.util.spec_from_file_location(name+"_setup",path)
            module=importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            if hasattr(module,"bypass"):adapters.append((Path(name),module.bypass))
    c.build(production.through("export"))
    stock=c.workspace("stock")
    c.integrate(stock,adapters)

if __name__=="__main__":
    run()
    c.write(c.work/"result.json",json.dumps(c.report,indent=2))
