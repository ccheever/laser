"""Exercise the session in the three mutually exclusive loader configurations."""
import os
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path.cwd()/"oracle"))


def trial(g, label, groups, features, targets, reference=False):
    c=g.c
    tree=c.workspace()
    pkg=tree/"android/hybrid"
    prefix="stock" if reference else "installed"
    if not reference:
        g.bridge.install(c.ROOT,pkg,groups,g.work)
    for name in ("apps","session","ibex_carrier"):
        rel=Path("android/hybrid/tests")/(name+".rs")
        assert (tree/rel).read_bytes()==(Path(os.environ["RUST_TREE"])/rel).read_bytes()
    cmd=["cargo","test","--offline","--locked","-p","exact-android",
         "--features",features,*targets]
    env=dict(os.environ,RUSTFLAGS=c.FLAGS,RUST_TEST_THREADS="1",
             AH_ABI=str(g.work/"abi"),AH_ADAPTER=str(g.work))
    if label=="tier2":
        env["RUSTFLAGS"]+=" --cfg exact_tier2_text"
    if label=="no_images":
        env["RUSTC_WRAPPER"]=str(g.oracle/"no_images.py")
    log=g.work/(prefix+"-"+label+".log")
    print("+",prefix,label,*cmd,flush=True)
    result=g.integration.suite(tree,cmd,env,log)
    result["command"]=" ".join(cmd)
    result["names"]=sorted(re.findall(r"^test (.+?) \.\.\. ok$",log.read_text(),re.M))
    if label=="no_images":
        result["config"]="omit exact_canvas_images for exact_android and apps via oracle/no_images.py"
        assert "shop_is_refused_by_name_without_the_image_selection" in result["names"]
    if label=="tier2":
        result["rustflags"]=env["RUSTFLAGS"]
        assert any(n.endswith("shop_boots_on_tier2_emitting_glyph_lines_on_balanced_headings_and_product_cards")
                   for n in result["names"])
    assert len(result["names"])==result["passed"]
    return result


def compare(g,label,groups,features,targets):
    a=trial(g,label,groups,features,targets,True)
    b=trial(g,label,groups,features,targets)
    assert a==b, (a,b)
    return dict(groups=groups,stock_and_adapter=a)


def variants(g):
    reports={label:compare(g,label,["session"],features,["--test","ibex_carrier"])
            for label,features in [("ibex","inline-text,ibex-carrier"),("plain","inline-text")]}
    reports["no_images"]=compare(g,"no_images",["session"],"inline-text",
        ["--test","apps","shop_is_refused_by_name_without_the_image_selection"])
    return reports


def tier2(g, groups):
    return compare(g,"tier2",groups,"ibex-carrier,inline-text,app-modules,tier2-text",
                   ["--test","apps","--test","session","--test","ibex_carrier"])


def joined(g):
    groups=["effects","text","flight","session"]
    assert [n for n in g.combined.groups() if n in groups]==groups
    inputs=g.combined.joined(g.work,groups)
    lean=g.build()
    result=compare(g,"joined",groups,"ibex-carrier,inline-text,app-modules",["--no-fail-fast"])
    result.update(inputs=inputs,lean=lean,tier2=tier2(g,groups))
    return result


if __name__=="__main__":
    import group as g
    import json
    for label,fn in [("variants",variants),("joined",joined)]:
        if g.mode!=label: continue
        if label=="variants": g.build()
        data=fn(g)
        (g.work/(label+".json")).write_text(json.dumps(data,indent=2)+"\n")
