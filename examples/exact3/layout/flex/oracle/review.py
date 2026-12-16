"""Three-arm replay, negative controls and freestanding execution."""
from pathlib import Path
import json
from workspace import HERE, LASER, OUT, run


def block(name, kind, chunk, count):
    literal = "".join(f"\\x{x:02x}" for x in chunk)
    return (f'fn test_fx_{kind}_{name}() -> u32:\n\tfacets no_gc, fuel\n'
            f'\treturn fx_replay_{kind}(data: b"{literal}", count: {count})\n')


def axes_blocks(data):
    assert len(data) % 48 == 0
    return [block(i, "axes", data[i:i+48*128], len(data[i:i+48*128])//48)
            for i in range(0, len(data), 48*128)]


def test(code, funcs, name, negative=False):
    path = name + ".lsrk"
    (OUT / path).write_text(code + "\n" + "\n".join(funcs))
    result = run(LASER, "test", path, "--target=native64", "--json",
                 log=name + ".json", success=not negative)
    summary = json.loads(result.stdout)
    assert summary["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    if negative:
        assert result.returncode and not summary["ok"] and summary["failed"] > 0, name
    else:
        assert summary["ok"] and summary["passed"] == len(funcs)
        print(name, {k:v for k,v in summary.items() if k!="entries"})
    return summary


AXIS_SEEDS = [
    (0, "if reverse: return free-%fx_prefix", "if not reverse: return free-%fx_prefix"),
    (0, "remainder>=half", "remainder>half"),
    (0, "whole!=0 and remainder<half", "whole!=0 and remainder>=half"),
    (1, "keyword==2 or (keyword==3", "keyword==1 or (keyword==3"),
    (2, "keyword==3 or keyword==11", "keyword==3 or keyword==10"),
    (3, "keyword==3 or keyword==8", "keyword==3 or keyword==7"),
    (4, "if reverse: return free-%half", "if reverse: return half"),
    (4, "if count<=1: return 0", "if count<=1: return free"),
    (4, "if reverse and rule!=FX_BETWEEN", "if not reverse and rule!=FX_BETWEEN"),
    (4, "buckets=buckets+1", "buckets=buckets+2"),
    (4, "if reverse: logical=count-1-index", "if not reverse: logical=count-1-index"),
    (5, "if end!=flex_reverse", "if end==flex_reverse"),
    (6, "return fx_before(pack:, index: 0", "return fx_before(pack: FX_START, index: 0"),
]


def mutate_axes(code, data):
    names = []
    for i, (tag, old, new) in enumerate(AXIS_SEEDS):
        assert code.count(old) == 1, old
        group = b"".join(data[j:j+48] for j in range(0, len(data), 48) if data[j] == tag)
        test(code.replace(old, new), axes_blocks(group), f"axis_seed_{i}", True)
        names.append(old)
    return names


def wasm(code, counts):
    work = OUT
    log = "probe.log"
    if len(counts)==1:
        name = next(iter(counts))
        work = OUT/(name+"-probe")
        log = name+"-probe.log"
        work.mkdir(exist_ok=True)
        (work/(name+".bin")).write_bytes((OUT/(name+".bin")).read_bytes())
    (work / "probe.lsrk").write_text(code)
    exports = [arg for name in counts for arg in ["--wasm-export", "laser_fx_replay_" + name]]
    if "frame" in counts:
        for name in ("f_run","f_open","f_commit","edges_accept","edges_moved","edges_table","edges_differing","edges_read"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "simple" in counts:
        for name in ("i_gate","i_metrics","i_child","i_natural","i_line","i_accumulate","i_cross","i_place","i_reuse","i_include","i_publish"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "patch" in counts:
        for name in ("p_rule","p_min","p_width","p_head","p_clean","p_rollback","p_step"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "support" in counts:
        for name in ("s_display","s_empty_item","s_empty_line","s_last","s_recurse","s_abs","s_abs_root","s_width","s_percent","compact","s_distribute","s_scan","s_admit","s_loan","s_leaf"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "layout" in counts:
        for name in ("layout_route","layout_order","layout_positioned","layout_position","layout_cold","layout_inline","layout_dispatch","layout_advance","layout_choice","resume_step","resume_index","layout_start","layout_line","layout_place","layout_finish"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "measure" in counts:
        for name in ("intrinsic_new","intrinsic_step"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "fast" in counts:
        for name in ("admit_parent","admit_item","admit_finish","bases_add","bases_exit","stack_step","stack_index",
                     "diagnose_start","diagnose_child","diagnose_fast_path_exit"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "item" in counts:
        for name in ("item_new","item_value","item_question","natural_step","fragment_matches","child_answer"):
            exports.extend(["--wasm-export","laser_fx_"+name])
    if "geometry" in counts:
        for name in ("axis_sides", "sides", "sides_contract", "physical", "cross_style"):
            exports.extend(["--wasm-export", "laser_fx_" + name])
    run(LASER, "build", "probe.lsrk", "--target=wasm32", "--release", "--lean",
        *exports, "--wasm-ld-arg", "--export=__heap_base", "-o", "probe.wasm", cwd=work,log=log)
    print(run("node", HERE / "oracle/wasm.mjs", *(f"{k}={n}" for k, n in counts.items()),cwd=work).stdout)


def line_blocks(data):
    at = begin = n = steps = 0
    blocks = []
    while at < len(data):
        count = int.from_bytes(data[at+12:at+16], "little")
        assert count <= 128
        steps += int.from_bytes(data[at+16:at+20], "little")
        at += 32 + count*40
        n += 1
        if steps >= 1000 or at == len(data):
            blocks.append(block(begin, "lines", data[begin:at], n))
            begin = at
            n = steps = 0
    assert at == len(data)
    return blocks


def weight_blocks(data):
    assert len(data) % 40 == 0
    return [block(i, "weights", data[i:i+40*256], len(data[i:i+40*256])//40)
            for i in range(0, len(data), 40*256)]


ROUND_SEEDS = [
    ("weights", "if not (n>0.0)", "if not (n>1.0)"),
    ("weights", "if n>limit: return limit", "if n>limit: return n"),
    ("weights", "f64_from_bits(base_round(f64_to_bits(i64_to_f64(remaining)*ratio)))", "i64_to_f64(remaining)*ratio"),
    ("weights", "shares.remaining=shares.remaining-n", "shares.remaining=shares.remaining"),
    ("weights", "if n<as_i64(low)", "if n>as_i64(low)"),
    ("weights", "if n>as_i64(high)", "if n<as_i64(high)"),
    ("weights", "if n<0: return 0", "if n<0: return 1"),
    ("lines", "s.index=count-1", "s.index=0"),
    ("lines", "s.active==0 or count==0", "s.active==1 or count==0"),
    ("lines", "f64_from_bits(s.factors)<1.0", "f64_from_bits(s.factors)<0.0"),
    ("lines", "s.violations==0", "s.violations!=0"),
    ("lines", "s.phase=FX_FREEZE", "s.phase=FX_DONE"),
    ("lines", "v>0 and s.violations>0", "v<0 and s.violations>0"),
    ("lines", "v<0 and s.violations<0", "v>0 and s.violations<0"),
    ("lines", "if t.base<=0", "if t.base<=1000000"),
    ("lines", "if f==0.0 or", "if f==1.0 or"),
    ("lines", "growing!=0 and t.base>hyp", "growing!=0 and t.base>=hyp"),
    ("lines", "growing==0 and t.base<hyp", "growing==0 and t.base<=hyp"),
    ("lines", "t.through=s.weights", "t.through=s.factors"),
    ("lines", "raw=as_i64(t.base)+%share", "raw=as_i64(t.base)-%share"),
    ("lines", "s.initial=next_free", "s.initial=s.initial"),
    ("lines", "if s.growing!=0: value=t.grow", "if s.growing==0: value=t.grow"),
]
OFFER_SEEDS = [
    ("progress.paid=i+1", "progress.paid=i"),
    ("progress.paid=0", "progress.paid=1"),
    ("rows[next]=row", "rows[next]=rows[next]"),
    ("s.phase==FX_DONE and s.index==0", "s.phase==FX_DONE and s.index!=0"),
    ("if s.phase>FX_FREEZE: return 0", "if s.phase>FX_FREEZE: return 2"),
    ("if s.index>count or s.active>count or s.growing>1", "if s.index>count or s.active>count"),
    ("if s.index>count or s.active>count or s.growing>1", "if s.index>count or s.growing>1"),
    ("if s.index>count or s.active>count or s.growing>1", "if s.active>count or s.growing>1"),
    ("if s.active>=count: return 0", "if s.active>count: return 0"),
    ("if fx_bad_sub(left: s.initial, right: as_i64(size), result: next_free): return 3", "if false: return 3"),
    ("if fx_bad_sub(left: s.free, right: as_i64(t.size), result: next_free): return 3", "if false: return 3"),
    ("if fx_bad_sub(left: s.free, right: as_i64(t.base), result: next_free): return 3", "if false: return 3"),
    ("if fx_bad_add(left: as_i64(t.base), right: share, result: raw): return 3", "if false: return 3"),
    ("if fx_bad_sub(left: as_i64(size), right: raw, result: diff): return 3", "if false: return 3"),
    ("if fx_bad_add(left: s.violations, right: diff, result: total): return 3", "if false: return 3"),
    ("if fx_bad_sub(left: s.remaining, right: share, result: remaining): return 3", "if false: return 3"),
]


CONTRACT_SEEDS = [
    ("requires index<count", "requires index<=count"),
    ("requires count>0 and index<=count", "requires count>0"),
]
for index_guard in ("s.index!=count", "s.index>=count"):
    conditions = [index_guard, "s.phase>FX_FREEZE", "s.growing>1", "s.active>count"]
    for condition in conditions:
        OFFER_SEEDS.append((" or ".join(conditions),
                            " or ".join(c for c in conditions if c != condition)))


def check_offers(code, seed=None):
    (OUT / "offer.lsrk").write_text(code)
    flags = [arg for name in ("target", "start", "run", "advance", "boundary", "before", "share_prefix") for arg in ("--wasm-export", "laser_fx_" + name)]
    run(LASER, "build", "offer.lsrk", "--target=wasm32", "--release", "--lean", *flags,
        "--wasm-ld-arg", "--export=__heap_base", "-o", "offer.wasm")
    p = run("node", HERE / "oracle/offers.mjs", success=seed is None)
    return p.returncode and "AssertionError" in p.stdout and "offer " in p.stdout


def mutate_rounds(code, counts):
    harness = Path("oracle/rounds.lsrk").read_text()
    check_offers(code)
    contracts = []
    for old, new in CONTRACT_SEEDS:
        assert code.count(old) == 1 and check_offers(code.replace(old, new), seed=old), old
        contracts.append(old)
    refused, survivors = [], []
    for kind, old, new in ROUND_SEEDS + [("offers", *pair) for pair in OFFER_SEEDS]:
        assert code.count(old) == 1, old
        mutant = code.replace(old, new)
        if kind == "offers":
            caught = check_offers(mutant, seed=old)
        else:
            (OUT / "probe.lsrk").write_text(mutant + "\n" + harness)
            run(LASER, "build", "probe.lsrk", "--target=wasm32", "--release", "--lean",
                "--wasm-export", "laser_fx_replay_" + kind,
                "--wasm-ld-arg", "--export=__heap_base", "-o", "probe.wasm")
            p = run("node", HERE / "oracle/wasm.mjs", f"{kind}={counts[kind]}", success=False)
            caught = p.returncode and "AssertionError" in p.stdout and kind + " mismatch" in p.stdout
        (refused if caught else survivors).append([old, new])
        if not caught:
            print("survivor", old, new)
    assert not survivors, survivors
    return contracts, refused
