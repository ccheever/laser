"""One independent K substitution per witness. Batch tests to share the library."""
import json
import os
from pathlib import Path
import re
import subprocess
from audit import focus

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
seed(120, "gc_schema_run_budget", "why: 9", "why: 2")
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
seed(151, "gd_skip", "if least==0: n=0", "if least==0: return gd_error(edit r:, code: 2, at: 0, why: 6)")
seed(152, "gd_skip", "if least==0: n=0", "if least==0: return gd_error(edit r:, code: 2, at: 0, why: 6)")
seed("messages", "gc_schema_message", "not gd_utf8(name)", "false")
seed("scratch", read, "why: 8", "why: 0")
seed("scratch", read, "code: 8", "code: 7")
seed("scratch", "gc_schema_index_layouts", "if top!=work.len", "if top==work.len")


seed(25, "gc_schema_policy", "return 1", "return 0")
seed(26, "gc_schema_policy", "rows!=64", "rows!=63")
seed(28, "gc_schema_policy", "rows!=64", "rows!=65")
seed(29, "gc_schema_policy", "rows!=512", "rows!=511")
seed(31, "gc_schema_policy", "rows!=512", "rows!=513")
seed(33, "gc_schema_policy", "hz==0", "hz==4294967295")
seed(5, pairs, "not one_map", "true")
seed(19, "gc_engine_derived_capability_invalidate", "invalidate: 0, bytes: 0)\n\tif op==1", "invalidate: 0, bytes: 0)\n\tif op==0 or op==1")
seed(49, entry, "r.inner=inner", "r.inner=0")
seed(51, entry, "src: units", "src: name")
seed(53, entry, "src: value", "src: units")
seed(55, entry, "r.unit_end=r.name_end", "r.unit_end=0")
seed(72, "gd_canonical32", "return bits", "return bits&0x7fffffff")
seed(75, "gd_canonical32", "bits&0x7fffffff", "bits&0")
seed(76, "gd_canonical32", ">0x7f800000", ">=0x7f800000")
seed(78, "gd_canonical64", ">0x7ff0000000000000", ">=0x7ff0000000000000")
seed(79, "gd_canonical64", "return bits", "return bits&0x7fffffffffffffff")
seed(88, "gd_take", "code: 1, at: limit, why: 0)\n\tr.pos", "code: 2, at: limit, why: 0)\n\tr.pos")
seed(92, "gd_evolved", "code: 7", "code: 3")
seed(93, "gd_evolved", "var code: u32=3", "var code: u32=7")
seed(99, read, "if src.len!=0:", "if src.len==0:")
seed(121, read, "r.code==1 or", "r.code==3 or")
seed(130, "gc_schema_value", "if cap==GD_NONE:", "if true:")
seed("builder", "gc_registration_list", "b.lists>=lists.len", "b.lists+1>=lists.len")
seed("refs", "gc_schema_seal", "root.generation+=1", "root.generation+=2")
seed("refs", "gc_schema_retain", "root.refs==0", "root.refs==1")
seed("doors", "gc_engine_marks_activity", "and live", "and true")


seed(153, "gc_content_hash", "final_rounds: 3", "final_rounds: 2")
seed(154, "gc_content_node", "node[1]", "node[2]")
seed(165, "gc_engine_denial", "hierarchy", "owner")
seed(166, "gc_engine_denial", "only the key", "the key")
seed(167, "gc_engine_marks_changed_pages", "run[2]=row+1", "run[2]=row")
seed(168, "gc_engine_activity_step", "if event==4: state[1]=1", "if event==4: state[1]=2")
seed(169, "gc_engine_denial", "no key writes", "a key writes")
seed("append", "gc_schema_append", "r.hook=makers", "r.hook=lists")
seed("append", "gc_registration_settings", "if change_hz", "if not change_hz")
seed("kinds", "gc_schema_kinds", "columns+=1", "columns+=2")
seed("kinds", "gc_registration_saved_slot", "slot+=1", "slot+=2")
seed("collision_order", "gc_schema_duplicates", "prior<id", "prior<=id")
seed("ascending_collisions", "gc_schema_duplicates", "cmp==0", "cmp!=0")
seed("policy_first", "gc_schema_new", "if s.code!=0: return s", "if false: return s")
seed("descriptor_sequence", "gc_schema_new", "if s.lists==0:", "if false:")
seed("descriptor_sequence", "gc_schema_new", "if s.capabilities!=makers:", "if false:")
seed("stop_bad_row", "gc_schema_value", "if r.code!=0: return false", "if r.code!=0: return true")
seed("stop_bad_row", "gc_schema_value", "if r.code!=0: return false\n\t\tif n>0:", "if r.code!=0: return true\n\t\tif n>0:")
seed("kind_limit", "gc_schema_index_layouts", "kind>16", "kind>17")
seed("declared_depth", "gc_schema_row_shape", "depth: 0", "depth: 64")
seed("store_limits", "gc_schema_run_budget", "total>budget", "total>=budget")
seed("store_limits", "gc_schema_run_budget", "total>ceiling", "total>=ceiling")
seed("store_limits", "gc_schema_run_budget", "pages*336", "pages*335")
seed("store_limits", "gc_schema_run_budget", "pages>1", "pages>2")


seed("resource_read", "gc_schema_reads", "tag: 3, id:", "tag: 4, id:")
seed("run_plan", "gc_registration_plan_rows", "if run.len<12:", "if run.len<=12:")
seed("run_plan", "gc_registration_plan_rows", "bits: as_u64(count)", "bits: as_u64(count)+1")
seed("run_plan", "gc_registration_plan_rows", "if remaining!=0:", "if remaining==0:")
seed("run_plan", "gc_registration_plan_rows", "if budget.code!=0:", "if budget.code==0:")

seed("stop_bad_container", "gc_schema_value", "if r.code!=0: return false\n\t\t\tn=as_u32(nodes[p+2])", "if r.code!=0: return true\n\t\t\tn=as_u32(nodes[p+2])")
seed("stop_bad_container", "gc_schema_value", "if r.code!=0: return false\n\t\t\tif not gc_schema_cap", "if r.code!=0: return true\n\t\t\tif not gc_schema_cap")

# The second review's N1 to N5 and N7. N6 has identical outcomes.
seed("store_limits", "gc_schema_run_budget", "64+1)*4", "64+2)*4")
for case in [140, 143, 147, 148]:
    seed(case, "gc_schema_cap", "length<=cap", "length<cap")
seed("shape_slot", "gc_schema_row_shape", "nodes.len/8+1", "nodes.len/8")
seed("store_limits", "gc_schema_run_budget", "count>remaining", "count>=remaining")
seed(70, "gc_schema_next_value", "outer>=15", "outer>15")
seed("doors", "gc_schema_owner", "return 0", "return GC_SCHEMA_NONE")


# Follow up the independent P-series, including the unrun substitutions.
seed("resource_slots", "gc_schema_resource_slot", "tag==0 or tag==7", "tag==0")
seed("resource_slots", "gc_schema_resource_slot", "entry: local", "entry: count")
seed("store_limits", "gc_schema_run_budget", "u64=16777216", "u64=16777217")
seed("kinds", "gc_registration_saved_slot", "==1 or rows[i*4]==2", "==1")
seed("supplied_start", "gc_registration_supplied_ids", "start..<n", "(start+1)..<n")
seed("denial_utf8", "gc_engine_denial", "or not gd_utf8(capability)", "and not gd_utf8(capability)")
seed("resource_chunk", "gc_engine_resource_chunk", "gd_hash_raw", "gd_hash_bytes")
seed("columns","gc_schema_columns","return count","return 0")
seed("catalog","gc_schema_info","form: about.form","form: 7")
seed("body","gc_schema_open_resource","if canonical:","if false:")
seed("banks","gc_schema_record","result.deadline=i","result.deadline=0")
seed("owner_bits","gc_schema_record","result.first=state.reads.first","result.first=0")
seed("sections","gc_schema_section","version: p.version","version: 0")
seed("sections","gc_schema_section","r.storage=item.storage","r.storage=0")
seed("sealed","gc_schema_section","if sealed and item.digest!=digest","if false")
seed("fallback","gc_engine_window","present_only: false","present_only: true")
seed("dense","gc_engine_fetch","engine: 0","engine: 1")
seed("dense","gc_engine_fetch","mode: 1","mode: 3")
seed("paged","gc_engine_paged","if changed:","if false:")
seed("binding","gc_engine_paged","id: memo[0]","id: id")
seed("capture_capacity","gc_schema_capture_limit","current>","current>=")
seed("whole_capture","gc_schema_capture","row.hashed=hashed","row.hashed=false")
seed("whole_capture","gc_schema_capture","revision: result.item.revision","revision: 0")
seed("factory_names","gc_schema_session","if not gc_factory_name","if gc_factory_name")
seed("session","gc_schema_session","loan.word=image.at(0).value","loan.word=0")
seed("session","gc_schema_session","result.first=loan.word","result.first=0")
seed("identity","gc_schema_identity",'name: b"Identity"','name: b"Entity"')
seed("bounded_text","gc_schema_bounded","used: 0","used: 1")
seed("ordered_resources","gc_schema_section","scan: false","scan: true")
seed("ordered_resources","gc_schema_section","at: p.at","at: 0")
seed("ordered_resources","gc_schema_section","why: p.why","why: 0")
seed("ordered_resources","gc_schema_section","detail: p.detail","detail: 0")
# P5 reaches an overflowing addition before its caller can inspect a code.
overflow = len(seeds)
seed("store_limits", "gc_schema_run_budget", "offset>ceiling or payload>ceiling", "offset>ceiling")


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
    expected = {test for test, _ in batch}
    source, _ = focus(common+"".join(body for _, body in batch), "", expected)
    Path(name+".lsrk").write_text(source)
    run = subprocess.run([os.environ["LASER"], "test", name+".lsrk", "--target=native64"],
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+".log").write_text(run.stdout)
    failures = set(re.findall(r"FAIL (test_gc_\w+):", run.stdout))
    wrong = {name for name in expected if
             f"FAIL {name}: pilot=Ok(0) arm1=`{name} 0 0` arm2=`{name} 0 0`" not in run.stdout}
    trap = paths[overflow][0]
    if trap in expected:
        # Only this deliberately broken program should trap, on all arms.
        if (f'FAIL {trap}: pilot=Err("Trap(Overflow' in run.stdout and
                f'arm1=`{trap} 2 0` arm2=`{trap} 2 0`' in run.stdout):
            wrong.discard(trap)
    if not run.returncode or failures != expected or wrong or "3-arm parity test" not in run.stdout:
        raise RuntimeError((name, failures ^ expected, wrong, run.stdout[-1200:]))
    print(name, len(batch), "refused", flush=True)
Path("mutations.json").write_text(json.dumps(dict(seeded=len(paths), refused=len(paths))))
