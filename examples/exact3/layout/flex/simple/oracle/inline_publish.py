from rules import change

def wire(src,s,replace,base):
    def read(name):return (base/f"adapter/{name}.rs").read_text()
    i=s.index("    let packing = Packing::justify")
    if replace:
        j=s.index("let data=i_place(",i)
        s=s[:i]+read("initial")+s[j:]
        i=s.index("                let reused = if cold.has_patched")
        j=s.index("                record_flex_child_obs(",i)
        s=s[:i]+read("reuse")+"if head[4]!=0{"+s[j:]
        s=change(s,"            proved &= child_proof != HeightProof::Unproved;","")
        i=s.index("            if let Some(port) = scroll_port")
        j=s.index("\n        }\n    }",i)
        s=s[:i]+read("include")+s[j:]
        s=change(s,"    if m.abs_count > 0 {","    if head[5]!=0{")
        return s[:s.index("    let total_children = n +")] + read("finish")+"\n}"
    api=src.parents[1]/"api/src/scroll.rs"
    assert api.resolve().is_relative_to(src.resolve().parents[1])
    with api.open("a") as f:f.write("\n"+(base.parents[1]/"layout/oracle/adapter/scroll_view.rs").read_text())
    t=s[i:]
    t=change(t,"                let reused = if cold.has_patched(it.node) {","""                let mut reuse=[cold.has_patched(it.node) as u32,prev.is_some() as u32,cold.recording_obs() as u32,0];
                let mut tries=0;let mut fresh=0;
                let reused = if cold.has_patched(it.node) {""")
    t=change(t,"prev.and_then(|pf| {","prev.and_then(|pf| {tries=1;")
    t=change(t,"                let cid = if let Some(id) = reused {","                reuse[3]=reused.is_some() as u32;let cid = if let Some(id) = reused {")
    t=change(t,"                        cold.alloc_serial()","                        fresh=1;cold.alloc_serial()")
    t=change(t,"                (cid, cov, bls, cproof)","""                save_i(18,&reuse,&[tries,it.obs_reused_prev() as u32,fresh]);
                (cid, cov, bls, cproof)""")
    t=change(t,"            proved &=", """            let inc=i_include(s,calc,m,size,&bounds,it,child_overflow,offset,w,h,flow_offset.y,child_bl,
                li,num_lines,baselines,first_aligned,last_aligned,proved,child_proof);
            proved &=""")
    t=change(t,"                last_aligned = aligned;\n            }","""                last_aligned = aligned;
            }
            let mut answer=i_bounds(&bounds).to_vec();
            answer.extend(i_bl(baselines));answer.extend([first_aligned as u32,last_aligned as u32,proved as u32]);
            save_i(19,&inc,&answer);""")
    t=change(t,"    let total_children = n + m.abs_count;","""    let pubrow=i_publish(s,calc,m,inner,n,cold.recording_obs(),prev_keep_serial,key.is_some(),proved,can_bookmark,kids.len(),&bounds);
    let total_children = n + m.abs_count;""")
    t=change(t,"    budget.charge((total_children as u32).saturating_mul(3).saturating_add(3));","""    let charge=(total_children as u32).saturating_mul(3).saturating_add(3);budget.charge(charge);""")
    t=change(t,"    let frag = Fragment {","""    let mut q=[0;24];
    q[..9].copy_from_slice(&[size.width.raw() as u32,size.height.raw() as u32,total_children as u32,
        if !cold.recording_obs(){0}else if prev_keep_serial.is_some(){2}else{1},cold.recording_obs() as u32,
        (m.abs_count>0) as u32,charge,proof as u32,scroll.is_some() as u32]);
    if let Some(sc)=&scroll{q[9..13].copy_from_slice(&i_rect(sc.port));q[13..17].copy_from_slice(&i_rect(sc.overflow));}
    q[17..21].copy_from_slice(&i_rect(overflow));q[21]=key.is_some() as u32;q[23]=n as u32;
    let frag = Fragment {""")
    t=change(t,"cold.record_bookmark(node, id, my_serial);","q[22]=1;cold.record_bookmark(node, id, my_serial);")
    t=change(t,"    Some(id)\n}","    save_i(20,&pubrow,&q);Some(id)\n}")
    return s[:i]+t
