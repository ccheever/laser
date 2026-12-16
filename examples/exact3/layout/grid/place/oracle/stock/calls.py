"""Inject one early return at a time into the binding, before its K call."""
import json
import os
from pathlib import Path
import re
import sys

sys.path.insert(0, "oracle")
import check as c


def instrument(source, faults):
    # A wrapper bypass returns a successful, wrong value. If the boundary
    # never calls this wrapper, the negative control passes and fails the run.
    for name, result in faults.items():
        pattern = r"pub fn (?:r#)?" + name + r"\([^\n]*?\) -> Result<[^\n]+?\{"
        guard = ('\nif std::env::var("GD_SKIP").as_deref()==Ok("' + name +
                 '") { eprintln!("bypassed ' + name + '"); return Ok(' + result + '); }')
        source, n = re.subn(pattern, lambda m: m.group() + guard, source)
        assert n == 1, name
    return source


def compare(abi):
    funcs = dict(gd_repeat_host_count="0", gd_repeat_oversize="3",
                 gd_absolute_edges="0", gd_in_flow_pair="Default::default()",
                 gd_extent_after="Default::default()", gd_item_range="Default::default()",
                 gd_repeat_plan_default="GdRepeatPlan{expanded: 1, index: 1, ..Default::default()}",
                 gd_repeat_request="GdRepeatRequest{status: 2, ..Default::default()}",
                 gd_repeat_plan_step="2", gd_repeat_needs_geometry="false",
                 gd_auto_repeat_count="0", gd_repeat_plan_count="0",
                 gd_repeat_plan_fit_range="Default::default()", gd_repeat_plan_track="Default::default()")
    methods = dict(create="()", destroy="()", clear_step="true", init="2", advance="2", item="false", positioned="false", coverage="1",
                   set="false", scan="2")
    retirement = dict(retire="false", release="false")
    flags = c.harness()
    src = c.work / 'lib.rs'
    lib = c.work / 'libgd_place.rlib'
    cells = (abi / 'cells.rs').read_text()
    # Enumerate the actual generated operation surface. A new wrapper
    # without a corresponding fault and a live comparison fails this check.
    place = (abi / 'place.rs').read_text()
    functions = re.findall(r"(?m)^pub fn (gd_\w+)\(", place)
    operations = re.findall(r"pub fn (?:r#(\w+)|(create|destroy))\(", cells)
    entries = functions + [name or lifecycle for name, lifecycle in operations]
    assert len(entries) == len(set(entries))
    assert set(functions) == set(funcs)
    assert set(entries) == set(funcs) | set(methods) | set(retirement), entries
    # Independently corrupt the reply after K ran, keeping its presence tag.
    start = cells.index('pub fn r#coverage(')
    end = cells.index('Ok(pair as u32)', start)
    assert 'pub fn ' not in cells[start+7:end]
    cells = cells[:end] + """
        if std::env::var("GD_SKIP").as_deref()==Ok("zero_delta") {
            eprintln!("replaced coverage reply");
            arg_dst[0] = 0;
        }
        """ + cells[end:]
    src.write_text(instrument(place, funcs) + "\npub mod cells;\n")
    (c.work / 'cells.rs').write_text(instrument(cells, {**methods, **retirement}))
    c.run("rustc", "--edition=2021", "-O", "-Cpanic=abort", "--crate-name=gd_place",
          "--crate-type=rlib", src, "-Lnative="+str(abi), "-lstatic=place", "-lstatic=cells",
          "-o", lib, cwd=c.rust)
    exe = c.work / 'calls'
    c.run("rustc", c.root / "oracle/stock/calls.rs", *flags, "--cfg", "test",
          "--extern=gd_place="+str(lib), "-o", exe, cwd=c.rust)
    os.environ.pop("GD_SKIP", None)
    count = int(c.run(exe, cwd=c.work))
    rejected = []
    for name in entries:
        os.environ["GD_SKIP"] = name
        output = c.run(exe, cwd=c.work, reject=True)
        assert "bypassed "+name in output and "panicked at" in output, (name, output)
        if name == "coverage":
            assert "coverage mismatch" in output, output
        rejected.append(name)
    os.environ["GD_SKIP"] = "zero_delta"
    output = c.run(exe, cwd=c.work, reject=True)
    assert "replaced coverage reply" in output and "coverage mismatch" in output, output
    del os.environ["GD_SKIP"]
    print(count, "adapter comparisons, refused", len(rejected), "skipped calls", flush=True)
    return dict(cases=count, entries=len(entries), refused=len(rejected), zero_delta_refused=True,
                skipped_calls_refused=[n for n in rejected if n not in retirement],
                retirement_skips_refused=[n for n in retirement if n in rejected])


if __name__ == "__main__":
    result = compare(Path(sys.argv[1]).resolve())
    result["commands"] = c.evidence["commands"]
    Path("oracle/stock/calls.json").write_text(json.dumps(result, indent=2) + "\n")
