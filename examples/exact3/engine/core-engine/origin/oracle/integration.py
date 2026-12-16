"""Keep a stock fixture failure distinct from regressions in the bridge."""
from workspace import tree, pkg, counts
from pathlib import Path as P

cargo=["cargo","test","--offline","--locked","-p","exact-core-engine"]
marker="error[E0063]: missing field `clipboard` in initializer of `Links`"

def contract(run,stage,kind):
    try:
        log=run(*cargo,"--test","contract",cwd=tree)
        stage[kind]=counts(log)
    except RuntimeError as err:
        message=str(err)
        if marker not in message or "core-link/tests/fixtures/body.expr:1:1" not in message:
            raise
        stage[kind]={"exit":101,"error":message[message.index(marker):].split("For more information")[0].strip()}
        print(stage[kind]["error"],flush=True)

def suites(run,stage):
    for test in ("origin_capture.rs","fixtures.in"):
        (tree/pkg/"tests"/test).unlink(missing_ok=True)
    contract(run,stage,"adapted_contract")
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
