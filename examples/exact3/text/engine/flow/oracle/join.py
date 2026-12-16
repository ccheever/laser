"""Link the lead's landed group adapters and audit their combined native calls."""
import json
from pathlib import Path
import sys

flow = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(flow.parent / "oracle"))
import groups
import runtime_calls
import run as engine
from workspace import prepare, scratch
from integrate import flags_for
from linked import supplemental


def main():
    pin = engine.compiler_pin()
    run = engine.run
    compiler = run(engine.laser, "--version").strip()
    assert "git="+pin in compiler
    rustc = run("rustc", "--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    joined = groups.build(run, groups.inventory())
    source = engine.assemble()
    engine.integrated()
    run(engine.laser, "build", "engine.lsrk", "--target=native64", "--lean",
        "--release", "--emit-abi", "native")
    groups.paragraph(run)
    engine.retire.build(run)
    engine.scan.build(run, source)
    stock = prepare("stock")
    suites = engine.integrate(run)
    probe = runtime_calls.extra(run, stock, scratch/"integrated", False)
    def invoke(*args, cwd, env):
        return run(*args, cwd=cwd, env=dict(env, **flags_for(False)))

    probe["flow_values"] = supplemental(scratch/"integrated", invoke)
    audit = runtime_calls.audit(["core", "flow", *groups.sections()])
    assert engine.compiler_pin() == pin
    result = dict(ok=True, compiler_pin=pin, compiler=compiler, rust_pin=engine.rust_pin,
                  rustc=rustc, joined=joined, suites=suites, probe=probe,
                  native=audit, commands=engine.commands)
    (flow/"joined.json").write_text(json.dumps(result, indent=2)+"\n")
    print(len(audit["successful"]), "native returns")


if __name__ == "__main__":
    main()
