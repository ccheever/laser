"""Replay the scroll plan's binding column against the landed selection function."""
from stock import *
from hashlib import sha256
import replay
import compiler_guard


def main():
    pin=compiler_guard.identity()
    rows=[row for line in (here/"phase.jsonl").read_text().splitlines()
          if (row:=json.loads(line))[0]=="appearance_plan"]
    assert len(rows)==1
    _,column,expected=rows[0]
    assert column and len(column)%12==0
    code=replay.selected((root/"selection/styles.lsrk").read_text(),
                         "AT_STYLE_FACTS at_selection_selects_style at_selection_appearance")
    test=f"""pub fn test_at_navigation_scroll_plan() -> bool:
\tfacets fuel
\treturn at_selection_appearance({replay.literal(bytes(column))})=={replay.literal(expected)}
"""
    (work/"appearance.lsrk").write_text(code+test)
    replay.native_report.run(work,replay.env,"appearance.lsrk",1)
    (work/"appearance_wasm.lsrk").write_text(code+"@export_abi\n"+test)
    replay.run(replay.env["LASER"],"build","appearance_wasm.lsrk","--release","--lean","--target=wasm32","-o","appearance.wasm")
    replay.run("node",root/"oracle/wasm.js","appearance.wasm","1")
    compiler_guard.verify(pin)
    result=dict(**pin,cases=1,controls=0,bindings=len(column)//12,
                source=sha256(code.encode()).hexdigest(),vectors=sha256(test.encode()).hexdigest())
    (work/"nav-plan-results.json").write_text(json.dumps(result,indent=2)+"\n")


if __name__=="__main__":main()
