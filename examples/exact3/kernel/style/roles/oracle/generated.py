from pathlib import Path
import json,shutil

def generated(cargo,ex,stage,env):
    p=ex/"roles_generated.rs"
    shutil.copy(Path(__file__).with_name("grammar.rs"),p)
    # Preserve the literal scanner unchanged, capture each call at its sink
    # so canonicalization, deduplication and saturation cannot hide a span.
    source=(ex.parent/"src/style/roles.rs").read_text()
    a=source.index("pub fn intern_literals(")
    (ex/"scan.inc").write_text(source[a:source.index("\n}",a)+2])
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,counts=data.split(' ',1)
    n=int(count)
    good=json.loads(counts)
    names=["role","native_name","platform","literal","web_accent","system","scheme_classes"]
    assert n>=1000000 and len(good)==len(names) and all(0<a<n for a in good)
    stage["roles_generated"]=dict(per_entry=n,seed="46213",accepted=dict(zip(names,good)),theme_property=n,split_native=n,split_property=n,session_seed="0x524f4c45",session_create=n,session_set=n,paint_seed="0x5041494e54",linked_fallback=n,linked_resolve=n,registry_roundtrips=good[2])
    print('roles',n,good,flush=True)
