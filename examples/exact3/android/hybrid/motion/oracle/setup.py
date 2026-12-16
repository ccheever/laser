import os
import subprocess
import sys
from pathlib import Path

TARGETS=["--lib","--test","defect_quiet_scroll_wake"]

def prepare(pkg,oracle):
    shared=oracle.parents[1]/"shared/oracle"
    live=(shared/"live.rs").read_text().replace("crate::ah_k", "k")
    rows=(shared/"rows.rs").read_text().replace("use crate::ah_k as k;", "use super::k;")
    styles=(oracle/"adapter/styles.rs").read_text().replace("crate::ah_rows::", "ah_rows::")
    tail=(oracle/"adapter/tail.rs").read_text()
    compare=(oracle/"compare_members.rs").read_text()
    (pkg/"src/ah_members.rs").write_text(live+"\nmod ah_rows {\n"+rows+"\n}\n"+styles+"""
fn replacement(buf:&mut Vec<u8>,whole:bool,removed:&[u32],gesture_updates:&[(u32,String)],
               removed_gestures:&[u32],gesture_nodes:&mut Live,prev_gesture_styles:&mut Styles,
               snapshot:&crate::Snapshot){
"""+tail+"\n}\n"+compare)
    (pkg/"src/ah_decode.rs").write_text((oracle/"adapter/decode.rs").read_text())
    p=pkg/"src/gestures.rs"
    s=p.read_text().replace("fn decode_reorder_sync(","pub(crate) fn decode_reorder_sync(")
    s=s.replace("let Some((lists, handles)) = decode_reorder_sync(bytes)", """#[cfg(test)] crate::ah_trace::emit(1,bytes,&crate::ah_native::canonical(&decode_reorder_sync(bytes)));
        let Some((lists, handles)) = decode_reorder_sync(bytes)""")
    controls=("binding_test.rs","cache_test.rs","commit_test.rs","haptic_test.rs","members_test.rs")
    p.write_text(observe(pkg,oracle,trace_tail(s))+"\n"+
                 "\n".join((oracle/file).read_text() for file in controls))
    return TARGETS

def cut(s,a,b,new):
    start=s.index(a)
    return s[:start]+new+s[s.index(b,start):]

def host(pkg):
    with (pkg/"tests/defect_quiet_scroll_wake.rs").open("a") as out:
        out.write("\n#[test] fn ah_host_quiet_band(){verify_virtualized_quiet_band()}\n")
    src=(pkg/"build.rs").read_text().replace("fn main() {",'fn main() {println!("cargo:rustc-cfg=exact_layout_motion");')
    (pkg/"layout_build.rs").write_text(src)
    manifest=pkg/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[package]",'[package]\nbuild = "layout_build.rs"'))

def install(pkg,oracle):
    out=Path(os.environ["TMPDIR"])/"motion-provider"
    for cmd in ["build",str(pkg.parents[1])]:
        subprocess.run([sys.executable,str(oracle/"provider.py"),str(out),cmd],check=True)
    adapt=lambda name:(oracle/"adapter"/(name+".rs")).read_text()
    p=pkg/"src/layout_motion.rs"
    p.write_text(cut(p.read_text(),"    if let Some(timing)",'\n}\n',adapt("layout")))
    p=pkg/"src/gestures.rs"
    s=p.read_text()
    s=s.replace("use exact_motion::gesture::{","use crate::ah_k as k;\nuse exact_motion::gesture::{",1)
    s=s.replace("let timing = match curve {","""let code=k::ah_android_transition(curve as u32).unwrap();
    let timing = match (code&255) as i32-1 {""").replace("-1 | 0 =>","0 =>")
    s=cut(s,"duration: if curve","        timing,", """duration: if code&256!=0{duration}else{0.},
        delay: if code&512!=0{delay}else{0.},
""")
    s=cut(s,"    pending_haptics:",'\n}',"""    state:Vec<u64>, commits:CommitBank,""")
    s=cut(s,"        if scaled_touch_slop_dp","        let mut runtime", """        feel.slop=f64::from_bits(k::ah_gestures_new(scaled_touch_slop_dp.to_bits(),feel.slop.to_bits()).unwrap());
""")
    s=cut(s,"            pending_haptics:",'\n        }',"""            state:vec![0;2],commits:CommitBank::default(),""")
    s=s.replace("self.height_handles.insert(node);","self.queue(1,node,0,&mut []);")
    s=cut(s,"        let mut bits = 0u32;","\n    }","""        k::ah_gestures_scroll_arbitration(d.allow_simultaneous,d.require_scroll_failure,d.block_scroll_intercept).unwrap()""")
    s=s.replace("let phase = match phase {","let phase = match k::ah_gestures_step_pointer(phase).unwrap() {").replace("_ => PointerPhase::Cancel,","3 => PointerPhase::Cancel, _=>unreachable!(),")
    s=cut(s,"        self.height_handles.remove","        let _ = self.record_events", """        self.engine.remove(node);
        for id in self.drain(2,node){self.commits.retire(id);}
""")
    s=cut(s,"        let tr = self","\n    }",adapt("sample"))
    s=cut(s,"        if !x.is_finite()", "        let t = now_s",adapt("style"))
    s=cut(s,"    pub fn take_commits","    pub fn sync_reorder_bytes",adapt("events"))
    s=cut(s,"        let mut bits = u32::from(claimed);","\n    }","""        k::ah_gestures_scroll_arbitration(claimed,self.runtime.reorder().is_active(),self.runtime.reorder().phase()==ReorderPhase::Dragging).unwrap()""")
    s=cut(s,"        match res {","\n    }","        self.pointer_result(res.ok())")
    s=cut(s,"        match self.runtime.advance(now_s,","\n    }","""        let events=self.runtime.advance(now_s,&mut self.engine);
        self.pointer_result(events.ok())""")
    s=cut(s,"        let slop = self","        let (claimed, evs)", "        let slop=self.reorder_slop();\n")
    s=cut(s,"            [\n                v.origin_row_node","            [\n                v.origin_rect[0]",
          "            Self::lift_ids(v.origin_row_node,v.origin_list_node,v.hidden_row_node,v.target_list_node),\n")
    s=cut(s,"        let axes = match scroller_axes", "        let Some(d) =", "        let axes=Self::scroll_axes(scroller_axes);\n")
    s=s.replace("self.runtime.next_deadline().unwrap_or(-1.0)", """let value=self.runtime.next_deadline();
        f64::from_bits(k::ah_gesture_deadline(value.is_some(),value.unwrap_or_default().to_bits()).unwrap())""")
    s=s.replace("Some([h.list_node as f64, f64::from(h.axis), h.velocity_dp_s])",
                "Some(Self::hint_values(h.list_node,h.axis.into(),h.velocity_dp_s))")
    s=cut(s,"        let rows = self.runtime.reorder().active_sibling_nodes();","\n    }",adapt("offsets"))
    s=cut(s,"        let action = match kind {","        let Some(ev) =", """        let Some(action)=Self::reorder_command(kind,target_list_node) else {return false;};
""")
    s=s.replace("    fn record_events",adapt("output")+"    fn record_events")
    s=cut(s,"    fn record_events","\n}",adapt("record")+(oracle/"sample.rs").read_text())
    assert s.count("let _ = self.engine.frame();")==5
    s=cut(s,"                let _ = self.engine.advance(now);","            }\n        }\n        let spring", """                self.drive_frame(1,now,node,None,Some(Change{node,property:prop,value:val,velocity:None}));
""")
    s=cut(s,"        let ok = self.engine.advance(now.max","\n    }","""        self.drive_frame(2,now.max(self.engine.now()),node,Some(transition),Some(Change{node,property:Property::Scale,value:Value::new(scale,0.0),velocity:None}))""")
    s=cut(s,"        if self.engine.advance(t).is_err()", "\n    }","""        self.drive_frame(3,t,node,None,Some(Change{node,property:prop,value,velocity:None}))""")
    s=s.replace("let _ = self.engine.advance(t);\n        let _ = self.engine.frame();","self.drive_frame(4,t,0,None,None);")
    assert "let _ = self.engine.frame();" not in s
    s=cut(s,"    fn seed_node(","    /// An ordinary scale occupies",adapt("binding"))
    s+="\n"+adapt("drive")+adapt("commits")
    for name in ("now","now_s"):
        s=s.replace(name+".max(self.engine.now())","f64::from_bits(k::ah_gestures_advance("+name+".to_bits(),self.engine.now().to_bits()).unwrap())")
    s=cut(s,"    let push_u32 = |b:","\n}",adapt("tail"))
    s=cut(s,"fn decode_reorder_sync(","#[cfg(test)]",adapt("decode"))
    lib=pkg/"src/lib.rs"
    text=lib.read_text().replace("prev_gesture_styles: HashMap<u32, (u8, [u32; 6])>", "prev_gesture_styles: gestures::Styles")
    text=text.replace("prev_gesture_styles: HashMap::new()", "prev_gesture_styles: gestures::Styles::default()")
    assert text.count("prev_gesture_styles: gestures::Styles")==2
    text=text.replace("gesture_nodes: BTreeSet<u32>", "gesture_nodes: gestures::Live")
    text=text.replace("gesture_nodes: BTreeSet::new()", "gesture_nodes: gestures::Live::new()")
    assert text.count("gesture_nodes: gestures::Live")==2
    s=s.replace("gesture_nodes: &mut std::collections::BTreeSet<u32>", "gesture_nodes: &mut Live")
    s+="\n"+(oracle.parents[1]/"shared/oracle/live.rs").read_text()
    lib.write_text(text+"\nmod ah_rows;\n")
    (pkg/"src/ah_rows.rs").write_text((oracle.parents[1]/"shared/oracle/rows.rs").read_text())
    s=s.replace("prev_gesture_styles: &mut std::collections::HashMap<u32, (u8, [u32; 6])>", "prev_gesture_styles: &mut Styles")
    assert s.count("prev_gesture_styles: &mut Styles")==1
    p.write_text(s+"\n"+adapt("styles"))
    return FAULTS

def extra(pkg,oracle):
    host(pkg)
    with (pkg/"src/gestures.rs").open("a") as out:
        out.write((oracle/"output_test.rs").read_text())
        out.write((oracle/"haptic_test.rs").read_text())
        out.write((oracle/"commit_test.rs").read_text())
        out.write((oracle/"binding_test.rs").read_text())
        for file in ("cache_test.rs", "members_test.rs"):
            test=(oracle/file).read_text().replace(".copied()", "")
            test=test.replace("std::collections::BTreeSet::new()", "Live::new()")
            out.write(test.replace("live.contains(&","live.contains("))
        out.write((oracle/"extra.rs").read_text().replace("slop_trace!(slop, default, got);",""))

FAULTS={key:(val,"exact_android",test) for key,val,test in [
    ("ah_gesture_lifecycle","1","ah_motion_projection"),
    ("ah_gesture_lift","false","ah_motion_projection"),
    ("ah_gesture_slop","0","ah_motion_projection"),
    ("ah_gesture_hint","false","ah_motion_projection"),
    ("ah_gesture_offsets","0","ah_motion_projection"),
    ("ah_gesture_deadline","0","ah_motion_projection"),
    ("ah_gesture_axis","0","ah_motion_projection"),
    ("ah_gesture_action","0","ah_motion_projection"),
    ("ah_gesture_members","0","ah_gesture_membership"),
    ("ah_gesture_section","0","ah_gesture_membership"),
    ("ah_live_reset","false","ah_gesture_membership"),
    ("ah_live_index","u64::MAX","ah_gesture_membership"),
    ("ah_live_publish","false","ah_gesture_membership"),
    ("ah_live_has","false","ah_gesture_membership"),
    ("ah_event_space","2","ah_cue_detach_order"),
    ("ah_cue_post","true","ah_cue_detach_order"),
    ("ah_cue_take","0","ah_cue_detach_order"),
    ("ah_commit_keep","u64::MAX","ah_commit_release_order"),
    ("ah_commit_view","false","ah_commit_release_order"),
    ("ah_commit_retire","false","ah_commit_release_order"),
    ("ah_registration_start","0","named_height_uses"),
    ("ah_registration_reply","0","hybrid_gesture_session_drives"),
    ("ah_registration_value","7","ah_seed_registration_defaults"),
    ("ah_motion_begin","0","ordinary_scale_interrupts"),
    ("ah_motion_complete","0","ordinary_scale_interrupts"),
    ("ah_index_reset","true","ah_cached_styles_retire"),
    ("ah_index_get","u64::MAX","ah_cached_styles_retire"),
    ("ah_index_set","0","ah_cached_styles_retire"),
    ("ah_layout_motion_observe","0","layout_interrupts"),
    ("ah_android_transition","0","ordinary_scale_interrupts"),
    ("ah_gesture_tail","0","gesture_table_projects"),
    ("ah_gestures_scroll_arbitration","0","hybrid_gesture_session_drives"),
    ("ah_gestures_step_pointer","3","hybrid_gesture_session_drives"),
    ("ah_gestures_observe_style","false","named_height_uses"),
    ("ah_gestures_sample_transform","false","ordinary_scale_interrupts"),
    ("ah_gestures_new","0","ah_slop"),
    ("ah_gestures_advance","0","ordinary_scale_interrupts"),
    ("ah_gestures_record","0","named_height_uses"),
    ("ah_gestures_sync_reorder_bytes","0","hybrid_reorder_delta"),
]}

def observe(pkg,oracle,s):
    host(pkg)
    # Copy only the host-independent portion of the ignored device test
    # to its own test entry. The original ignore and body stay intact.
    p=pkg/"src/layout_motion.rs"
    src=p.read_text()
    i=src.index("    if let Some(timing)")
    j=src.index("\n}",i)
    body=src[i:j]
    p.write_text(src[:i]+"""
    let mut trace=vec![u8::from(timing.is_some())];
    trace.extend(crate::ah_trace::words(&[x,y,width,height].map(f64::to_bits)));
    let result=(||{"""+body+"""
    })();
    crate::ah_trace::emit(3,&trace,&[result as u8]);
    result"""+src[j:])
    s=s.replace("let phase = match phase {","let raw=phase; let phase = match phase {").replace(
        "_ => PointerPhase::Cancel,\n        };","""_ => PointerPhase::Cancel,
        };
        #[cfg(test)] crate::ah_trace::emit(4,&raw.to_le_bytes(),&[match phase {
            PointerPhase::Down=>0,PointerPhase::Move=>1,PointerPhase::Up=>2,PointerPhase::LostCapture=>4,_=>3
        }]);""")
    s=s.replace("let t = now_s.max(self.engine.now());","""let t = now_s.max(self.engine.now());
        #[cfg(test)] crate::ah_trace::emit(5,&crate::ah_trace::words(&[now_s.to_bits(),self.engine.now().to_bits()]),&t.to_le_bytes());""")
    s=s.replace("        ([tr.x, tr.y, sc.x, rot.x, op.x, h], active)","""
        #[cfg(test)] {
            let (mask,inputs)=self.transform_inputs(node);
            let mut trace=mask.to_le_bytes().to_vec();
            trace.extend(crate::ah_trace::words(&inputs));
            let mut want=crate::ah_trace::words(&[tr.x,tr.y,sc.x,rot.x,op.x,h].map(f64::to_bits));
            want.push(active as u8);
            crate::ah_trace::emit(7,&trace,&want);
        }
        ([tr.x, tr.y, sc.x, rot.x, op.x, h], active)""")
    s=s.replace("        bits\n    }\n", """        #[cfg(test)] crate::ah_trace::emit(8,&[d.allow_simultaneous as u8,d.require_scroll_failure as u8,d.block_scroll_intercept as u8],&[bits as u8]);
        bits
    }
""",1)
    return s+"\nimpl HybridGestureSession {\n"+(oracle/"sample.rs").read_text()+"}\n"+(oracle/"observe.rs").read_text()+(oracle/"extra.rs").read_text()

def provider_evidence(work):
    import json
    return json.loads((work/"motion-provider/provider.json").read_text())

def trace_tail(s):
    # Capture the actual span appended by the Rust writer for each row.
    i=s.index("    let push_u32 = |b:")
    j=s.index("fn decode_reorder_sync",i)
    body=s[i:j].replace("    let push_u32 =", """
    let trace=|op:u8,row:&[u32],text:&[u8],written:&[u8]|{
        let thread=std::thread::current();
        let name=thread.name().unwrap_or("");
        if !(name.starts_with("gestures::")||name.contains("gesture_table_projects")){return}
        let mut bytes=vec![op,row.len() as u8];
        bytes.extend(row.iter().flat_map(|x|x.to_le_bytes()));
        bytes.extend_from_slice(text);
        crate::ah_trace::emit(9,&bytes,written);
    };
    let mut keys=std::collections::BTreeMap::new();
    let push_u32 =""")
    body=body.replace("        push_u32(buf, *id);","        let start=buf.len(); push_u32(buf, *id);")
    body=body.replace("        if spec.is_empty()", "        trace(1,&[*id],bytes,&buf[start..]); if spec.is_empty()")
    body=body.replace("        push_u32(buf, id);","        push_u32(buf, id); trace(2,&[id],&[],&buf[buf.len()-4..]);")
    body=body.replace("        let smask =", """        let prev=prev_gesture_styles.get(&gid).copied().unwrap_or_default();
        let mut input=vec![gid,g.style_mask as u32];
        input.extend([g.tx,g.ty,g.scale,g.rotate,g.opacity,g.height].map(f32::to_bits));
        input.extend([whole as u32,prev.0 as u32]); input.extend(prev.1);
        let smask =""").replace("if smask == 0 {","if smask == 0 { trace(3,&input,&[],&[]);")
    body=body.replace("            style_updates.push((gid, smask, vals));\n        }","""            style_updates.push((gid, smask, vals));
            keys.insert(gid,input);
        } else { trace(3,&input,&[],&[]); }""")
    body=body.replace("        push_u32(buf, gid);","        let start=buf.len(); push_u32(buf, gid);")
    body=body.replace("            push_f32(buf, v);\n        }","""            push_f32(buf, v);
        }
        trace(3,&keys[&gid],&[],&buf[start..]);""")
    body=body.replace("            push_u32(buf, row.node);","            let start=buf.len(); push_u32(buf, row.node);")
    body=body.replace("            buf.extend_from_slice(bytes);","""            buf.extend_from_slice(bytes);
            trace(4,&[row.node,row.role as u32,row.flags as u32,row.parent_list,row.row_node,row.index,row.id_len],bytes,&buf[start..]);""")
    return s[:i]+body+s[j:]

CHANGES=[
    ("if accepted: return state", "if not accepted: return state"),
    ("if present: dst[2]=hidden", "if not present: dst[2]=hidden"),
    ("if present: return current", "if not present: return current"),
    ("if running or settling:", "if running and settling:"),
    ("if kind>2: return 0","if kind>=2: return 0"),
    ("if code>3: return 0","if code>=3: return 0"),
    ("if present: return seconds","if not present: return seconds"),
    ("dst[2]=speed","dst[2]=0"),
    ("if not whole: flags[at]=2","if not whole: flags[at]=0"),
    ("if last==6 and wrote:","if last==6 and not wrote:"),
    ("if timed: return 1","if timed: return 2"),
    ("if op!=2 and (op!=1 or not ok)","if op!=2 and op!=1"),
    ("if curve==5: return 518","if curve==5: return 774"),
    ("if phase>4: return 3","if phase>4: return 4"),
    ("op==13 and tag==3","op==13 and tag==2"),
    ("(prop==4 and not height)","(prop==4 and height)"),
    ("if i==2 or i==4:", "if i==2 and i==4:"),
    ("rows[first+b*6+1]<rows[first+a*6+1]","rows[first+b*6+1]<=rows[first+a*6+1]"),
    ("if wire[p+12]!=0","if wire[p+12]==1"),
    ("let mask=row[1]&31","let mask=row[1]&63"),
    ("if not changed: return 0","if changed: return 0"),
    ("scene_put32(edit dst:,i: 22,v: text.len)","scene_put32(edit dst:,i: 22,v: row[6])")
]

def trace_counts(work):
    text=(work/"capture.log").read_text()
    keys=["layout_motion::canvas::gated_leaf","ah_host_quiet_band"]
    entries=[line for line in text.splitlines() if line.endswith(" ... ok") and any(k in line for k in keys)]
    assert all(any(k in item for item in entries) for k in keys),entries
    return entries
