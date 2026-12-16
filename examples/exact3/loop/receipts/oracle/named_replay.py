"""Replay the settings-path hits from the pinned select calls.

Unlike Cargo.lock this path cannot widen. The union of the observed gate
and hourly indices is exactly the inputs whose settings reading changed.
"""
import json
from pathlib import Path
from replay import test, check, array, lit

def vectors():
    yield Path("oracle/named.in").read_text()
    for width,path,gate,hourly,widened in json.loads(Path("oracle/named.json").read_text()):
        if path!="loop/tables/units.toml": continue
        assert widened is None
        hits=set(gate)|{i for i,_ in hourly}
        answer=bytes([0]+[1 if i in hits else 2 for i in range(width)])
        # Only hourly and whole-table readers see the changed hourly_jobs.
        size=3+(width+63)//64
        body=array("w",[width,0,0,0,0])+[
            "var entries: FixedArray[u64,135]=fixed_new()",
            f"entries[0]={len(path)}","entries[1]=1",
            f"for i in 0..<{width}:",
            "\tif i%3==1 or i%5==0: entries[5+2*i]=1",
            "var flags: FixedArray[u8,65]=fixed_new()",
            f"var dst: FixedArray[u64,{size}]=fixed_new()",
            f"var d: FixedArray[u8,{width+1}]=fixed_new()",
            f"let text={lit(path)}",
            check(f"lo_receipts_changed_readers(catalog: w.as_slice(), entries: entries.as_slice().take({5+width*2}), text:, edit flags: flags.as_mut_slice().take_mut({width}), edit dst: dst.as_mut_slice())=={size}"),
            check(f"lo_receipts_choose(w: dst.as_slice(), text:, paths: entries.as_slice().take(1), names: text, units: {width}, edit decisions: d.as_mut_slice())=={width+1}"),
            check(f"d.as_slice().eq_at(0,{lit(answer)})")]
        yield test("settings_"+str(width),body)
