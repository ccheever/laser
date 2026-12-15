from pathlib import Path
import hashlib
import json
import lzma
import os
import platform

from build import geo, tmp, laser, path, run, compile_geo
from run import commands
from harvest import record
from replay import replay
from mutate import mutations
from sizing_check import check_sizes
from trim_check import check_trim
from vertical_check import check_vertical
from vertical_mutations import mutations as vertical_mutations
from value_check import check_values
from value_mutations import mutations as value_mutations
from size_mutations import mutations as sizing_mutations


def portable():
    results={}
    for name,extra in (("release",[]),("forced",["--force-all-checks"])):
        out=geo/(name+".wasm")
        result=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*extra,"-o",out,"--json"))
        assert result["ok"]
        run("node","geometry/oracle/wasm.mjs",out,tmp/"geometry.bin")
        results[name]={k:result[k] for k in ("lean_approved","lean_total","wasm_bytes","checks_emitted")}
    return results


def check():
    pin=Path(os.environ.get("KPORT","oracle"))/"compiler-pin"
    compiler_pin=pin.read_text().strip()
    result=compile_geo()
    counts,by,data=record()
    assert data==lzma.decompress(Path("geometry/oracle/geometry.bin.xz").read_bytes())
    report=dict(scope="21 geometry and logical operations plus Metrics construction, 13 dimension and margin operations and margin trimming plus vertical placement, overflow, intrinsic runs and empty answers",
                compiler_pin=compiler_pin,rustc=run("rustc","--version").decode().strip(),
                exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",host=platform.platform(),
                commands=commands, stock_with_one_extra=counts, distinct=len(data)//112,
                by_operation=dict(sorted(by.items())), sha256=hashlib.sha256(data).hexdigest(),
                native={k:result[k] for k in ("lean_approved","lean_total","checks_emitted")},
                wasm=portable(), tests=replay(data), mutations=mutations(data))
    report["metrics"]=check_sizes()
    report["metrics"]["mutations"]=sizing_mutations()
    report["trim"]=check_trim()
    report["values"]=check_values()
    report["values"]["mutations"]=value_mutations()
    report["vertical"]=check_vertical()
    report["vertical"]["mutations"]=vertical_mutations()
    from frame_check import check_frame
    from frame_mutations import mutations as frame_mutations
    report["frame"]=check_frame()
    report["frame"]["mutations"]=frame_mutations()
    assert pin.read_text().strip()==compiler_pin
    Path("geometry/evidence.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    check()
