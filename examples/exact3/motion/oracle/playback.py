"""Observe the pinned playback decisions without substituting any answer."""
from pathlib import Path
import re


def probe(root, cargo):
    engine=root/"src/engine"
    test=root/"tests/it"
    main=(test/"main.rs").read_text()
    cases=main[main.index("pub fn keyframed"):]
    count=0
    for name in ("first_frame","clock","cadence","schedule","animation"):
        src=(test/(name+".rs")).read_text().replace("exact_motion::","crate::").replace("crate::keyframed","super::keyframed")
        for op in ("set_start_on_frame","present_frame","curve_start","exit_end","set_animation_clock"):
            src=src.replace("."+op+"(",".capture_"+op+"(")
        src=src.replace(".next_change()",".capture_next_change()")
        cases+="\nmod case_"+name+"{\n"+src+"\n}\n"
        count+=src.count("#[test]")
    with (root/"src/engine.rs").open("a") as f:
        f.write('\ninclude!("../playback_probe.rs");\n')
    recorder=Path("oracle/playback.rs").read_text()
    (root/"playback_probe.rs").write_text(recorder.replace("// CASES",cases))
    # Wrap a boolean expression or record the values at a Rust branch.
    # The branch body and the stock arithmetic still run in this scratch copy.
    clock=engine/"clock.rs"
    text=clock.read_text()
    def watch(needle, replacement):
        nonlocal text
        assert text.count(needle)==1,needle
        text=text.replace(needle,replacement)
    watch("!joins(*n, i)", "let busy= !joins(*n, i)")
    expr="&& (p.hold.is_some() || p.local(now) < p.animation.end_time())"
    watch(expr,expr+""";
                            super::playback_probe::emit(4,&[
                                yes(joins(*n,i)),yes(p.pending.is_some()),yes(p.hold.is_some()),
                                p.local(now),p.animation.end_time(),yes(busy)]);
                            busy""")
    needle="if self.clocks.pending.contains_key(&name) {"
    watch(needle,"""let report=|result:f64|super::playback_probe::emit(5,&[
                   yes(busy),yes(self.clocks.origins.contains_key(&name)),
                   yes(self.clocks.pending.contains_key(&name)),yes(self.start_on_frame),result]);
               """+needle+" report(0.);")
    needle="if !busy || !self.clocks.origins.contains_key(&name) {"
    watch(needle,needle+" report(if self.start_on_frame {2.}else{1.});")
    watch("self.clocks.origins.insert(name, now);\n            }",
          "self.clocks.origins.insert(name, now);\n            }else{report(0.);}")
    needle="if !picked || play.hold.is_some() || play.local(now) >= play.animation.end_time() {"
    watch(needle,"""let args=[yes(picked),yes(play.hold.is_some()),yes(waits.is_some()),play.local(now),
                      play.animation.end_time(),play.animation.duration,play.animation.direction as u8 as f64,now,origin];
                let log=|result:f64|super::playback_probe::emit(6,&[&args[..],&[result]].concat());
                """+needle+" log(f64::NAN);")
    watch("play.pending = waits.map(|_| now);","log(play.start); play.pending = waits.map(|_| now);")
    needle="if *begin > frame && !all {"
    watch(needle,"""let old=origins[name];
            let record=|v:f64|super::playback_probe::emit(7,&[frame,yes(all),*begin,old,v]);
            """+needle+" record(f64::NAN);")
    watch("*origin += (frame - *begin).max(0.0);","*origin += (frame - *begin).max(0.0); record(*origin);")
    clock.write_text(text+"\nuse super::playback_probe::yes;\n")
    log=cargo("playback","test","--lib","-p","exact-motion","playback_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"PLAYBACK ([a-f0-9]+)",log)
    count+=recorder.count("#[test]")
    assert str(count)+" passed; 0 failed" in log and len(rows)>500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
