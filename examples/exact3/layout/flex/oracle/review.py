"""Three-arm replay, negative controls and freestanding execution."""
from collections import Counter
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
        print(name, summary)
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
    (OUT / "probe.lsrk").write_text(code)
    exports = [arg for name in counts for arg in ["--wasm-export", "laser_fx_replay_" + name]]
    run(LASER, "build", "probe.lsrk", "--target=wasm32", "--release", "--lean",
        *exports, "--wasm-ld-arg", "--export=__heap_base", "-o", "probe.wasm", log="probe.log")
    print(run("node", HERE / "oracle/wasm.mjs", *(f"{k}={n}" for k, n in counts.items())).stdout)
