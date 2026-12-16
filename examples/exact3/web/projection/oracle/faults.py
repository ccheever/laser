"""Mutate disjoint operations and require their specific witnesses to fail."""
import json

def seeded(laser, run, work, source, fixtures):
    faults = [
        ("painted","if mounted[site]==0","if mounted[site]!=0"),
        ("waves","if op==6:\n\t\t\tif id>=seen_slots","if op==5:\n\t\t\tif id>=seen_slots"),
        ("route_rows","nested or load!=10","nested and load!=10"),
        ("shift","edits[2*i]>=end","edits[2*i]>end"),
        ("nested","data-submit","no-submit"),
        ("tail","not haptic or embedded","not haptic and embedded"),
        ("decisions","not live and not style_turn","not live or not style_turn"),
        ("controls","let choice=kind==1","let choice=kind==2"),
        ("control_cut","flags&3136","flags&3135"),
        ("local_href","defer and deferred_site","defer or deferred_site"),
    ]
    witnesses=set()
    for name,old,new in faults:
        assert source.count(old)==1, old
        source=source.replace(old,new)
        witnesses.add("test_web_projection_"+name)
    for name,old,new in [("amp","&amp;","&AMP;"),("path","href[i]==35","href[i]==36"),("reset","border:0;","border:1;")]:
        assert source.count(old)==1, old
        source=source.replace(old,new)
        witnesses.add("test_web_projection_seed_"+name)
    path=work/"seeded.lsrk"
    path.write_text(source+"\n"+fixtures)
    r=json.loads(run(laser,"test",path,"--native-timeout-ms","3600000","--json",reject=True))
    from entries import complete
    complete(r,path)
    failed={x["test"] for x in r["failures"]}
    assert not r["ok"] and not r["fuel_exhausted"] and witnesses<=failed, (witnesses-failed,r)
    return sorted(witnesses)
