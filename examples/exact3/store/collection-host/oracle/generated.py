"""Differential replay of generated frames against both stateful engines."""
import json
from pathlib import Path
from bypass import reject_bypasses
from native import dependencies


def compare(d,run,rustc,env,root,libs,rounds):
    src=root/"store/collection-host/src"
    env.update(SOURCE=str(src/"source.rs"), VIEW=str(src/"view.rs"),SCHEMA=str(src/"schema.rs"))
    run(*rustc,"oracle/generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
        "-Aexplicit_builtin_cfgs_in_flags","-L",d,"-lstatic=q","-lstatic=source","-o",d/"generated")
    counts=json.loads(run(d/"generated",rounds))
    assert len(counts)==13 and all(n==rounds for op,n in enumerate(counts) if op!=3)
    print("source and view",counts,flush=True)
    return dict(seed="5ca1ab1e519d1ff0",by_opcode=counts)


def differential(d,run,rustc,env,root,libs):
    rounds=1_000_000
    result=compare(d,run,rustc,env,root,libs,rounds)
    result["rejected_bypasses"]=reject_bypasses(d,run,rustc,env,root,libs)
    release=Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release"
    for name,file in [("canonical","exact_collection_host.wasm"),("slab","examples/projected_collection.wasm")]:
        stats=json.loads(run("node","oracle/generated.mjs",d/(name+".wasm"),release/file,rounds))
        assert stats["accepted"]+stats["refused"]==rounds
        print(name,stats,flush=True)
        result[name]=stats
    return result
