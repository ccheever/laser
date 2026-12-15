from pathlib import Path
import sys, json

sys.path.append("oracle")
from run import tmp, units, join, laser, run
src = ["vendor/layout/api/shared.lsrk",*units,"vendor/layout/api/core/types.lsrk",
       "vendor/layout/api/core/ratio.lsrk","vendor/layout/api/views/scroll.lsrk","shared.lsrk"]
src += ["geometry/logical.lsrk","geometry/geometry.lsrk"]
src += ["geometry/oracle/wire.lsrk"]
geo = tmp/"geometry"
geo.mkdir(exist_ok=True)
library = join(src)
path=geo/"geo.lsrk"
path.write_text(library)


def compile_geo():
    result = json.loads(run(laser,"build",path,"--release","--lean","--emit-abi",geo,
                            "--static-lib",geo/"libgeo.a","--json"))
    print(result["lean_approved"],result["lean_total"])
    return result


if __name__=="__main__":
    compile_geo()
