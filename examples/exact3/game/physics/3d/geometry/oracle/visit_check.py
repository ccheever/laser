"""Exercise ordered deliveries with one-slot and multi-slot output loans."""
from pathlib import Path
import re
from seam_build import accepted,imported
from specialize import specialize

def program(source,extra=""):
    ctor=Path("vendor/game/physics/core/query/geometry.lsrk").read_text().split("fn pc_has(")[0]
    deps=set(re.findall(r"\b(pc_\w+)\(",ctor))-set(re.findall(r"fn (pc_\w+)\(",ctor))
    code=accepted(extra+" ".join(name+"(" for name in sorted(deps)))
    packet=Path("geometry/retained/packet.lsrk").read_text()
    return imported("\n".join((code,ctor,specialize(ctor),packet,"")),source)

def visits(source,probe):
    for marker,test in [
        ("if not p3_query_finite(xyz.as_slice().take(n)): return 309","if not p3_obs_visits(frame:, s:, pose:, area:): return 720"),
        ("let basis=p3_query_frame(frame: a, pose:)","if not p3_obs_visits(frame: a, s: sa.as_slice(), pose:, area:): return 721")]:
        assert probe.count(marker)==1
        probe=probe.replace(marker,marker+"\n\t"+test)
    probe=Path("geometry/oracle/seams/visits.lsrk").read_text()+"\n"+probe
    return program(source,probe)+"\n"+probe
