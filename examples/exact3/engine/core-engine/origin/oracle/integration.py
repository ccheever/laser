"""Keep a stock fixture failure distinct from regressions in the bridge."""
import hashlib, re, shutil
from workspace import tree, pkg, counts, rust
from pathlib import Path as P

cargo=["cargo","test","--offline","--locked","-p","exact-core-engine"]
marker="error[E0063]: missing field `clipboard` in initializer of `Links`"

def contract(run,stage,kind):
    try:
        log=run(*cargo,"--test","contract",cwd=tree)
        stage[kind]=counts(log)
    except RuntimeError as err:
        message=str(err)
        if ("returned 101" not in message or re.findall(r"error\[E\d+\]",message)!=["error[E0063]"]
            or marker not in message or "core-link/tests/fixtures/body.expr:1:1" not in message):
            raise
        stage[kind]={"exit":101,"error":message[message.index(marker):].split("For more information")[0].strip()}
        print(stage[kind]["error"],flush=True)
        diagnostic(run,stage,kind)

def diagnostic(run,stage,kind):
    # The stock E0063 is still a blocker. Exercise the same test bodies
    # separately with only the external Links expression regenerated.
    rel=P("engine/core-link/tests/fixtures/body.expr")
    fixture=tree/rel
    original=(rust/rel).read_bytes()
    assert fixture.read_bytes()==original
    example=tree/pkg/"examples/ce_origin_regen.rs"
    example.parent.mkdir(exist_ok=True)
    shutil.copyfile("../oracle/regen.rs",example)
    try:
        emitted=run("cargo","run","--offline","--locked","-p","exact-core-engine",
                    "--example","ce_origin_regen",cwd=tree,stdout_only=True)
        assert emitted.startswith("exact_core_plan::Links {") and "clipboard:" in emitted
        fixture.write_text(emitted)
        assert (tree/pkg/"tests/contract.rs").read_bytes()==(rust/pkg/"tests/contract.rs").read_bytes()
        log=run(*cargo,"--test","contract",cwd=tree)
        row=counts(log)
        cases=sorted(re.findall(r"^test (.+?) \.\.\. (ok|ignored)",log,re.M))
        assert len(cases)==row["passed"]+row["ignored"]
        row["cases_sha256"]=hashlib.sha256(repr(cases).encode()).hexdigest()
        row["fixture_sha256"]=hashlib.sha256(fixture.read_bytes()).hexdigest()
        stage[kind+"_regenerated"]=row
        print(kind,"regenerated diagnostic",row,flush=True)
    finally:
        fixture.write_bytes(original)
        example.unlink(missing_ok=True)


def suites(run,stage):
    for test in ("origin_capture.rs","fixtures.in"):
        (tree/pkg/"tests"/test).unlink(missing_ok=True)
    contract(run,stage,"adapted_contract")
    assert stage["stock_contract"]==stage["adapted_contract"]
    if "error" in stage["stock_contract"]:
        assert stage["stock_contract_regenerated"]==stage["adapted_contract_regenerated"]
    targets=sorted(path.stem for path in (tree/pkg/"tests").glob("*.rs") if path.stem!="contract")
    args=[opt for name in targets for opt in ("--test",name)]
    stage["engine_tests"]=counts(run(*cargo,*args,cwd=tree))
    stage["dependent"]=counts(run(*cargo[:-1],"exact-engine-origin",cwd=tree))
    native(run,stage)
    stage["passed"]=all("error" not in stage[k] for k in ("stock_contract","adapted_contract"))

def native(run,stage):
    flags="RUSTFLAGS=--cfg exact_native --cfg exact_dialogs --cfg exact_typography"
    run("env",flags,"cargo","check","--offline","--locked","-p","exact-core-engine",
        "--lib","--features","development",cwd=tree)
    stage["native_development_build"]=True
