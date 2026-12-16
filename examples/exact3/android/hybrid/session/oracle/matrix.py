"""Exercise the session in the three mutually exclusive loader configurations."""
import os
from pathlib import Path
import re
import sys
import observed

sys.path.insert(0, str(Path.cwd()/"oracle"))


def trial(g, label, groups, features, targets, reference=False):
    c=g.c
    tree=c.workspace()
    pkg=tree/"android/hybrid"
    (pkg/"examples/harvest.rs").unlink()
    prefix="stock" if reference else "installed"
    if not reference:
        if "navigation" in groups:
            g.integration.navigation.install(c.ROOT,pkg)
        g.bridge.install(c.ROOT,pkg,groups,g.work)
        if "navigation" in groups:
            g.integration.navigation.install_visits(c.ROOT,pkg)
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
    hits=g.work/(label+"-seen.txt")
    if not reference:
        observed.mark(g,env,hits)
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
    if not reference:
        result["activity"]=observed.collect(hits,result["names"])
    return result


def compare(g,label,groups,features,targets):
    a=trial(g,label,groups,features,targets,True)
    b=trial(g,label,groups,features,targets)
    activity=b.pop("activity")
    from collections import Counter
    extras=sorted((Counter(b["names"])-Counter(a["names"])).elements())
    for name in extras:
        b["names"].remove(name)
        b["passed"]-=1
    assert a==b, (Counter(a["names"])-Counter(b["names"]),extras,a["ignored"],b["ignored"])
    return dict(groups=groups,stock_and_adapter=a,added_adapter_tests=extras,activity=activity)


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
    groups=g.combined.groups()
    assert [n for n in g.combined.groups() if n in groups]==groups
    inputs=g.combined.joined(g.work,groups)
    lean=g.build()
    import seams
    controls=seams.check(g.c.ROOT,g.work)
    assert not controls["gaps"],controls["gaps"]
    result=compare(g,"joined",groups,"ibex-carrier,inline-text,app-modules",["--no-fail-fast"])
    required=set("""ah_core_engine_boot ah_lib_pump_loader ah_session_route ah_session_target
        ah_live_index ah_buffer_finish ah_message_view ah_message_write ah_modal_view
        ah_accent_change ah_label_find ah_path_mark ah_popped_view ah_popped_publish
        ah_index_set ah_retained_update ah_alarm_post ah_clock_sample ah_packet_start
        ah_invoker_view ah_exchange_pending ah_slot_change ah_measure_start ah_measure_continue""".split())
    missing=required-set(result["activity"]["called"])
    assert not missing,missing
    result.update(inputs=inputs,lean=lean,shared=controls,tier2=tier2(g,groups))
    tier=result["tier2"]["activity"]["called"]
    assert {"ah_measure_start","ah_measure_continue","ah_face_commit"}.issubset(tier)
    return result


if __name__=="__main__":
    import group as g
    import json
    for label,fn in [("variants",variants),("joined",joined)]:
        if g.mode!=label: continue
        if label=="variants": g.build()
        data=fn(g)
        (g.work/(label+".json")).write_text(json.dumps(data,indent=2)+"\n")
