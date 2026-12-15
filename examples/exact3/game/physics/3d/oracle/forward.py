"""Refuse an early return in each adapter entry that calls K."""
from pathlib import Path
import re
import shutil


def challenge(build, cmd, run, rows):
    src = Path("oracle")
    sources = list(sorted((src/"adapter").glob("*.rs")))
    for p in sources + [src/"forward.rs",src/"vectors.txt"]:
        shutil.copyfile(p,build/p.name)
    def compile_probe():
        run(*cmd,"--extern","p3_bridge=libp3_bridge.rlib","forward.rs","-o","forward")
        n = int(run("./forward"))
        assert n == sum(r.split()[0] not in {"canonical","tangent"} for r in rows)
        return n
    unmodified = compile_probe()
    entries = []
    def skip(match):
        name = match[1]
        entries.append(name)
        fallback = {"integrate_quat":'Err(StepError::Invalid("quaternion"))',
                    "finish":"()"}.get(name, "Default::default()")
        return match[0]+f'\nif std::env::args().nth(1).as_deref()==Some("{name}") {{ return {fallback}; }}'
    for p in sources:
        # Mutate only the scratch modules. No edits in the integration copy.
        code=re.sub(r"(?m)^ *(?:pub|pub\(super\)) fn (\w+)\([^\n]+?\) [^{]*\{",
                    lambda m: m[0] if m[1] in ("vec_in","vec_out","quat_in","matrix") else skip(m),
                    p.read_text())
        (build/p.name).write_text(code)
    assert set(entries)=={"integrate_quat","tangent_basis_3d","mul_vec","world_inv_inertia",
                          "solve_2x2_friction","of","normal_spin","speed_bound","straight","new","finish"}
    assert compile_probe() == unmodified
    rejected = {}
    for entry in entries:
        result=run("./forward",entry,reject=True).strip()
        assert result.startswith("mismatch "),entry
        rejected[entry]=result
    return dict(vectors=unmodified,early_returns=rejected)
