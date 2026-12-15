"""One independent K substitution per witness. Batch tests to share the library."""
import json
import os
from pathlib import Path
import re
import subprocess

source = Path("replay.lsrk").read_text()
definition = re.compile(r"^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t][^\n]*\n|\n)*", re.M)
functions = {m[1]: m[0] for m in definition.finditer(source)}
common = definition.sub(lambda m: "" if m[1].startswith("test_gc_") else m[0], source)
call = re.compile(r"\b(\w+)\(")
ops = [line.split()[0] for line in Path("vectors.txt").read_text().splitlines()]
seeds = []


def seed(case, function, before, after):
    name = f"{ops[case]}_{case}" if isinstance(case, int) else case
    seeds.append(("test_gc_schema_" + name, function, before, after))


pairs = "gc_schema_layout_pairs"
seed(0, pairs, "!=0:", "==0:")
seed(1, pairs, "code: 4", "code: 3")
seed(2, pairs, "exact.paged.map", "exact.paged.maps")
seed(3, pairs, "not one_map", "true")
seed(4, pairs, "exact.paged.entry", "exact.paged.entries")
for i in range(3):
    seed(6+i, "gc_engine_write", f"op=={i}", "op==9")
    seed(9+i, "gc_schema_owned", "key.bound", "true")
seed(12, "gc_schema_owned", "key.list==list", "key.list!=list")
seed("doors", "gc_schema_owned", "or ignore_key", "or false")
seed(15, "gc_engine_resource_digest", "final_rounds: 3", "final_rounds: 2")
seed(16, "gc_engine_marks_changed", "and live", "and not live")
seed(17, "gc_engine_marks_changed", "present and", "true and")
for i in (1, 3):
    seed(19+i, "gc_engine_derived_capability_invalidate", f"op=={i}", "op==0")
seed(21, "gc_engine_derived_capability_invalidate", "op>3", "op>1")
seed(23, "gc_schema_name", "return i", "return GC_SCHEMA_NONE")
seed(24, "gc_schema_policy", "hz==0", "hz==1")
seed(27, "gc_schema_policy", "rows!=64", "rows!=63")
seed(30, "gc_schema_policy", "rows!=512", "rows!=511")
seed(32, "gc_schema_policy", "rows!=64", "rows!=4294967360")
seed(34, "gc_registration_new", "hz: 60", "hz: 59")
seed(35, "gc_schema_order", "<=rows", ">=rows")
seed(36, "gc_schema_description", "tick_rate: reg.hz", "tick_rate: 0")
new = "gc_schema_new"
for code in range(3, 11):
    name = {4: "gc_schema_duplicates", 5: "gc_schema_reads", 6: "gc_schema_reads"}.get(code, new)
    seed(code+35, name, f"code: {code},", "code: 12,")
seed(46, new, "tag: 11, id:)!=i", "tag: 11, id:)==GC_SCHEMA_NONE")
seed(47, new, "tag: 12, id:)", "tag: 10, id:)")
entry = "gc_resource_entry_of"
seed(48, entry, "r.defaulted=has_default", "r.defaulted=not has_default")
seed(50, entry, "mode!=0", "mode==0")
seed(52, entry, "r.outer=outer", "r.outer=0")
seed(54, entry, "src: name)", "src: declared)")
seed(61, "gd_view", "path[depth]=as_u32(nodes[p+3])", "path[depth]=1")
seed(68, "gd_view", "path[depth]=as_u32(nodes[p+3])", "path[depth]=0")
seed(70, "gc_schema_value", "kind==14: n=", "kind==14: return gd_error(edit r:, code: 2, at: start, why: 1)\n\t\tif kind==14: n=")
seed(71, "gc_schema_value", "if kind==16:", "if kind==16: return gd_error(edit r:, code: 2, at: start, why: 1)\n\t\t\tif kind==16:")
seed(74, "gd_canonical32", "0x7fc00000", "0x7fc00001")
seed(77, "gd_canonical64", "0x7ff8000000000000", "0x7ff8000000000001")
seed(80, "gd_blob", "why: 4", "why: 1")
seed(81, "gd_length", "why: u32=2", "why: u32=3")
seed(82, "gc_schema_cap", "code: 6", "code: 3")
seed(83, "gc_schema_value", "why: 6", "why: 3")
seed(85, "gd_variant", "code: 5", "code: 4")
seed(86, "gc_schema_cap", "ty: as_u64(cap)", "ty: as_u64(length)")
seed(87, "gd_read", "why: 1", "why: 4")
seed(89, "gd_end", "why: 5", "why: 2")
seed(90, "gd_length", "why=3", "why=2")
seed(91, "gd_evolved", "old[p]!=now[q]", "old[p]==now[q]")
read = "gc_registration_read_rows"
seed(100, read, "why: 7", "why: 6")
seed(102, read, "0..<count", "0..<1")
seed(103, read, "r.at+=12", "r.at+=11")
seed(120, read, "why: 9", "why: 2")
seed("retry", new, "code: 11", "code: 13")
seed("retry", new, "code: GC_SCHEMA_FULL", "code: GC_SCHEMA_BAD")
seed("retry", new, "not gd_utf8", "gd_utf8")
seed("slots", new, "tag==7 and s.tracks==", "tag==7 and s.tracks!=")
seed("slots", "gc_schema_order", "<=0", ">=0")
seed("slots", "gc_registration_supplied_ids", "==12", "==10")
seed("slots", "gc_registration_saved_column", "tag: 1", "tag: 3")
seed("slots", "gc_schema_has_cue", "tag: 6", "tag: 1")
seed("doors", "gc_schema_owner", "return i+1", "return i")
seed("doors", "gc_engine_marks_activity", "samples<8", "samples<=8")
seed("doors", "gc_engine_marks_activity", "if skip", "if not skip")
seed("doors", "gc_schema_game_terms", "writers[i]!=0", "writers[i]==0")
seed("builder", "gc_registration_capability_with_boundary", "b.hooks+=1", "b.hooks+=2")
seed("builder", "gc_schema_next_hook", "return i", "return start")
seed("builder", "gc_registration_pause", "not gd_utf8", "gd_utf8")
seed("refs", "gc_schema_seal", "result.code!=0", "result.code==0")
seed("refs", "gc_schema_release", "return 2", "return 1")
seed("refs", "gc_schema_retain", "generation!=gen", "generation==gen")


for i, token in enumerate(["the list", "have one id", "names nothing", "reads 0x",
                           "counted from zero", "content resource", "registration is refused", "pause field"]):
    seed(132+i, "gc_schema_message", token, token+"!")
seed(140, "gd_skip", "if least==0: n=0", "if least==0: return gd_error(edit r:, code: 2, at: 0, why: 6)")
seed(141, "gd_skip", "if least==0: n=0", "if least==0: return gd_error(edit r:, code: 2, at: 0, why: 6)")
seed("messages", "gc_schema_message", "not gd_utf8(name)", "false")
seed("scratch", read, "why: 8", "why: 0")
seed("scratch", read, "code: 8", "code: 7")
seed("scratch", "gc_schema_index_layouts", "if top!=work.len", "if top==work.len")


def clone(index, test, target, old, new):
    # Clone precisely the call paths that this substitution affects.
    changed = {target}
    while True:
        callers = {name for name, body in functions.items() if changed.intersection(call.findall(body))}
        if callers <= changed:
            break
        changed.update(callers)
    assert test in changed and old in functions[target], (test, target, old)
    suffix = f"_mut{index}"
    seen = set()

    def visit(name):
        if name in seen:
            return ""
        seen.add(name)
        body = functions[name]
        if name == target:
            body = body.replace(old, new, 1)
        children = "".join(visit(c) for c in call.findall(body) if c in changed)
        body = call.sub(lambda m: m[1]+suffix+"(" if m[1] in changed else m[0], body)
        return children+"\n"+body

    return test+suffix, visit(test)


paths = [clone(i, *s) for i, s in enumerate(seeds)]
for start in range(0, len(paths), 12):
    batch = paths[start:start+12]
    name = f"mutants_{start}"
    Path(name+".lsrk").write_text(common+"".join(body for _, body in batch))
    run = subprocess.run([os.environ["LASER"], "test", name+".lsrk", "--target=native64"],
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+".log").write_text(run.stdout)
    expected = {test for test, _ in batch}
    failures = set(re.findall(r"FAIL (test_gc_\w+):", run.stdout))
    if not run.returncode or failures != expected or "3-arm parity test" not in run.stdout:
        raise RuntimeError((name, failures ^ expected, run.stdout[-1200:]))
    print(name, len(batch), "refused", flush=True)
Path("mutations.json").write_text(json.dumps(dict(seeded=len(paths), refused=len(paths))))
