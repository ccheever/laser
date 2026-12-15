"""Observe playback and timeline rows at the unmodified Rust calculations."""
from pathlib import Path
import re


def probe(root,cargo):
    engine=root/"src/engine"
    test=root/"tests/it"
    main=(test/"main.rs").read_text()
    cases=main[main.index("pub fn keyframed"):]
    count=0
    for name in ("first_frame","clock","cadence","schedule","animation","culling_and_cause","paint","presence","height"):
        src=(test/(name+".rs")).read_text().replace("exact_motion::","crate::").replace("crate::keyframed","super::keyframed")
        src=src.replace(".set_scroll_offset(",".trace_scroll(").replace(".play_exit(",".trace_exit(")
        cases+="\nmod case_"+name+"{\n"+src+"\n}\n"
        count+=src.count("#[test]")
    with (root/"src/engine.rs").open("a") as f:
        f.write('\ninclude!("../players_probe.rs");\n')
    recorder=Path("oracle/players.rs").read_text()
    (root/"players_probe.rs").write_text(recorder.replace("// CASES",cases))

    def edit(needle,other):
        nonlocal text
        assert text.count(needle)==1,needle
        text=text.replace(needle,other)
    def before(needle,other):
        edit(needle,other+"\n"+needle)

    path=engine/"animate.rs"
    text=path.read_text()
    before("let play = match matched {","let unused=used.clone();")
    before("plays.push(play);","""
            let j=match joins.last().unwrap(){None=>0.,Some(Join::Started)=>1.,Some(Join::Resumed)=>2.};
            record(&old,&unused,matched,&play,now,self.start_on_frame,bound,on_clock,self.dark_of(node),j);""")
    before("if !resumed {","compare(&old,&plays,now,bound,resumed);")
    edit("if plays.iter().any(|p| {","let active=plays.iter().any(|p| {")
    edit("}) {\n            self.animating.insert(node);","""});
        tick(plays,now,forced,culled,&lowered,active,None);
        if active { self.animating.insert(node);""")
    before("let plays = &self.animations[node];","let prior=self.dirty.clone();")
    edit("if !plays.iter().any(|p| {","let active=plays.iter().any(|p| {")
    edit("}) {\n                ended.push(*node);","""});
            let pack=|s:&std::collections::HashSet<_,_>|s.iter().filter(|(n,_)|n==node).fold(0u32,|m,(_,p)|m|(1<<(*p as u32)));
            tick(plays,now,forced,culled,&lowered,active,Some((pack(&prior),pack(&self.dirty))));
            if !active { ended.push(*node);""")
    path.write_text(text+"\nuse super::players_probe::{record,compare,tick};\n")

    path=engine/"timeline.rs"
    text=path.read_text()
    before("if !play.animation.paused {","let prior=play.hold;")
    needle="play.pending = pending;\n                        }\n                    }"
    edit(needle,needle+"""
                    emit(6,&[bit(play.animation.paused),bit(prior.is_some()),prior.unwrap_or_default(),now,
                        if prior.is_some()&&play.hold.is_none(){play.start}else{f64::NAN}]);""")
    before("let Some(plays) = self.animations.get_mut(&node) else {","""
        let (kind,x,offset)=match timeline{
            NamedTimeline::Source(n)=>{
                let axis=self.timelines.sources.iter().find(|s|s.0==n).map(|s|s.1);
                (0.,axis.unwrap_or(false),axis.and_then(|_|self.value(n,Property::Translate)).map(|v|[v.x,v.y]))
            }
            NamedTimeline::Scroll{scroller,x}=>(1.,x,self.timelines.scrolls.iter().find(|s|s.0==scroller).map(|s|s.1)),
            NamedTimeline::Inactive=>(2.,false,None),
            NamedTimeline::Missing=>(3.,false,None),
        };
        let [px,py]=offset.unwrap_or_default();
        emit(4,&[kind,bit(offset.is_some()),bit(x),px,py,a,b,bit(progress.is_some()),progress.unwrap_or_default()]);""")
    edit("moved |= play.hold.replace(local)","let prior=play.hold;let updated=play.hold.replace(local)")
    needle="});\n        }\n        self.animating.remove(&node);"
    edit(needle,"""});
            moved|=updated;
            let a=&play.animation;
            emit(5,&[bit(progress.is_some()),progress.unwrap_or_default(),bit(prior.is_some()),prior.unwrap_or_default(),
                     a.delay,a.duration,a.iterations,bit(updated),local]);
        }
        self.animating.remove(&node);""")
    path.write_text(text+"\nuse super::players_probe::{emit,bit};\n"+"""
impl Engine{
    pub(super) fn trace_scroll_value(&self,node:u64)->Option<[f64;2]>{
        self.timelines.scrolls.iter().find(|s|s.0==node).map(|s|s.1)
    }
}
""")

    log=cargo("players","test","--lib","-p","exact-motion","players_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"PLAYER ([a-f0-9]+)",log)
    count+=recorder.count("#[test]")
    assert str(count)+" passed; 0 failed" in log and len(rows)>500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
