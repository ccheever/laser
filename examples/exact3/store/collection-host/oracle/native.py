from pathlib import Path


def dependencies(libs):
    flags=[]
    for name,p in sorted(libs.items()):
        flags+=["-L","dependency="+str(p.parent)]
        if name.startswith("exact_"):
            flags+=["--extern",name+"="+str(p)]
    return flags


def native(d, run, rustc, env, root, libs):
    path=root/"store/collection-host"
    env.update(K_SOURCE=str(d/"so/source.rs"),SCHEMA=str(path/"src/schema.rs"),SOURCE_CASES=str(path/"tests/native/source.rs"))
    run(*rustc,"--test","oracle/adapter/native.rs",*dependencies(libs),"-L",d,"-lstatic=q","-lstatic=source","-o",d/"native")
    out=run(d/"native")
    print(out[-600:],flush=True)
    assert "5 passed" in out


def schedules(d,run,rustc,env,root,libs,raw):
    import json,struct
    def u32(x):
        return struct.pack(">I",x)
    def blob(x):
        return u32(0xffffffff) if x is None else u32(len(x))+bytes(x)
    data=b""
    count=0
    for name,n,steps in json.loads(raw):
        count+=len(steps)
        data+=u32(len(steps))+b"".join(blob(op.encode())+blob(b)+blob(r) for op,b,r in steps)
    (d/"plan").write_bytes(data)
    path=root/"store/collection-host/src"
    env.update(SOURCE=str(path/"source.rs"), VIEW=str(path/"view.rs"),CONSUMER=str(root/"store/collection/tests/model/consumer.rs"))
    for cfg in [['--cfg','target_arch="wasm32"','-Aexplicit_builtin_cfgs_in_flags'],["--cfg","adapted","-L",d,"-lstatic=q","-lstatic=source"]]:
        run(*rustc,"oracle/adapter/schedules.rs",*dependencies(libs),*cfg,"-o",d/"schedule")
        out=run(d/"schedule",d/"plan")
        print(out,flush=True)
        assert f"{count} steps" in out
    return count
