TARGETS=["--lib","--test","regressions_1241","--test","defect_pointer_occlusion"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=2097152"]
NAMES=["wire_role","rgba_to_argb","child_authored_inert","scroll_extent","push_str","encode_motion"]
PAINT="""loan::paint(self,dark,n.kind,vec![bg,top.to_bits(),right.to_bits(),bottom.to_bits(),left.to_bits(),
 bt,br,bb,bl,tl_x.to_bits(),tr_x.to_bits(),br_x.to_bits(),bl_x.to_bits()])"""
BLOCKS=[
 ("        let mut node_entries:","        #[allow(unused_mut)]\n        let mut gesture_updates",7,
  "loan::candidates(self,whole,&ah_events)","""let mut work=vec![0;args.len()];
 let mut rows=vec![0;args.len()];
 let n=k::ah_delta_encode_delta(&args,&mut work,&mut rows).unwrap();
 let node_entries:Vec<(u32,u8)>=rows[..n as usize].chunks_exact(2).map(|p|(p[0],p[1] as u8)).collect();"""),
 ("        let writes_ids = (node_entries","        if writes_ids {",8,
  "loan::pairs(node_entries)","let writes_ids=k::ah_delta_writes_ids(&args,!self.dialogs.hidden_roots.is_empty()).unwrap();"),
 ("        push_u64(&mut buf, revision);","        let mut valued_entries",9,
  "loan::header(revision,generation,whole,&self.roots,removed,renewed,node_entries.len())","put(&mut buf,args.len()*4,|b|k::ah_delta_header(&args,b).unwrap());"),
 ("            push_u32(&mut buf, id);\n            buf.push(mask);","            let dark =",10,
  "vec![id,mask as u32]","put(&mut buf,5,|b|k::ah_delta_node(args[0],args[1],b).unwrap());"),
 ("                let role = wire_role(","            }\n\n            if mask & MASK_PAINT",11,
  "loan::geometry(self,id)","""let mut bytes=[0;35];
 let n=k::ah_delta_geometry(&args,&mut bytes).unwrap();
 assert!(n==31||n==35);buf.extend(&bytes[..31]);
 if n==35{valued_entries.push((id,u32::from_le_bytes(bytes[31..].try_into().unwrap())));}"""),
 ("                if (bg & 0xFF) == 0","            }\n\n            if mask & MASK_TEXT_STYLE",12,
  PAINT,"put(&mut buf,52,|b|k::ah_delta_paint(&args,b).unwrap());"),
 ("                if let Some((ts, _))","            }\n\n            if mask & MASK_CLIP",13,
  "loan::style(self,id,dark,text_color_opt)","put(&mut buf,23,|b|k::ah_delta_style(&args,b).unwrap());"),
 ("                if let Some((clip, _))","            }\n\n            if mask & MASK_SCROLL",14,
  "loan::clip(&self.snapshot,id)","put(&mut buf,17,|b|k::ah_delta_clip(&args,b).unwrap());"),
 ("                let (content_w, content_h, quiet_lo, quiet_hi)","            }\n\n            if mask & MASK_CHILDREN",15,
  "loan::scroll(self,id,scroll_extent)","put(&mut buf,16,|b|k::ah_delta_scroll(&args,b).unwrap());"),
 ("                push_u32(&mut buf, item.children.len()","            }\n\n            if mask & MASK_TEXT_STR",16,
  "item.children.clone()","put(&mut buf,4+4*args.len(),|b|k::ah_delta_children(&args,b).unwrap());"),
 ("        if !valued_entries.is_empty()","        #[cfg(all(feature = \"tier2-text\"",17,
  "valued_entries.iter().flat_map(|&(id,v)|[id,v]).collect::<Vec<u32>>()","put(&mut buf,8+4*args.len(),|b|k::ah_delta_values(&args,b).unwrap());"),
]

def block(s,left,right,tag,x,body,capture):
    a=s.index(left)
    b=s.index(right,a)
    original=s[a:b]
    if capture:
        if tag==7:
            replace=f"let args={x};\n"+original+"trace(7,&args,&words(&loan::pairs(&node_entries)));"
        elif tag==8:
            replace=original+f"let mut args={x};args.push((!self.dialogs.hidden_roots.is_empty()) as u32);trace(8,&args,&[writes_ids as u8]);"
        else:
            record=f"trace({tag},&args,&buf[pos..]);"
            if tag==11:
                record="""let mut bytes=buf[pos..].to_vec(); if valued_entries.len()!=old{bytes.extend(valued_entries.last().unwrap().1.to_le_bytes());} trace(11,&args,&bytes);"""
            if tag==15:
                x=x.replace(",scroll_extent)",",orig_scroll_extent)")
            pre="let old=valued_entries.len();" if tag==11 else ""
            replace=f"{pre} let args={x};let pos=buf.len();\n"+original+record
    else:
        replace=f"let args={x};\n"+body
    return s[:a]+replace+"\n"+s[b:]

def change(pkg,oracle,capture):
    path=pkg/"src/delta.rs"
    s=path.read_text()
    a=s.index("        let whole = rev.header.whole")
    b=s.index("        let mut inert_toggled",a)
    c=s.index("        let mut masks:")
    cut=s.index("        if !whole {",c)
    d=s.index("                let bit = match r.table")
    end=s.index("                if bit != 0",d)
    if capture:
        s=s[:end]+"""let mut t=loan::tables().to_vec(); t.push(r.table); trace(19,&t,&[bit]);
"""+s[end:]
        s=s[:c]+"let mut ah_events=Vec::new();\n"+s[c:]
        s=s.replace("let mut add_mask = |id: u32, bit: u8| {","let mut add_mask = |id: u32, bit: u8| {ah_events.push((id,bit));")
        s=s[:b]+"""let mut result=vec![whole as u32,(!rev.entries.is_empty()||rev.removals.iter().any(|r|r.table==Table::Entry as u32)) as u32];
result.extend(&removed);trace(18,&loan::revision(rev,force_whole),&words(&result));
"""+s[b:]
    else:
        s=s[:d]+"let bit=k::ah_delta_removed_mask(&loan::tables(),r.table).unwrap();\n"+s[end:]
        s=s[:c]+"""let mut ah_events=Vec::new();
let mut add_mask=|id:u32,bit:u8|{ah_events.push((id,bit));};
"""+s[cut:]
        s=s[:a]+"""let x=loan::revision(rev,force_whole);let mut data=vec![0;x.len()];
let len=k::ah_delta_revision(&x,&mut data).unwrap() as usize;
let whole=data[0]!=0;let removed=data[2..len].to_vec();
"""+s[b:]
        start=s.index("                let entries_touched =")
        s=s[:start]+"let entries_touched=data[1]!=0;\n"+s[s.index("                if entries_touched",start):]
    for spec in BLOCKS:
        s=block(s,*spec,capture)
    if capture:
        for name in NAMES:
            assert s.count("fn "+name+"(")==1
            s=s.replace("fn "+name+"(","fn orig_"+name+"(")
        s=s.replace("= scroll_extent(snap,","= orig_scroll_extent(snap,")
        s=s.replace("fn orig_push_str(","pub(crate) fn orig_push_str(")
        s+="\n"+(oracle/"trace.rs").read_text()
    else:
        s=s[:s.index("#[inline]\nfn child_authored_inert")]+s[s.index("impl Session {"):]
        s=s[:s.index("fn scroll_extent(")]+(oracle/"adapter/delta.rs").read_text()
        a=s.index("                let font_size =")
        b=s.index("                #[cfg(exact_canvas_images)]\n                let object_fit",a)
        s=s[:a]+s[b:]
        import re
        # The external writer receives a temporary section. The session
        # owns the frame store across deltas and never lends a mutable
        # pointer to its header or to an earlier section.
        pat=r"(crate::[a-z0-9_]+::encode_[a-z_]+\()\s*&mut buf,(.*?)\);"
        s,n=re.subn(pat,r"buf.section(|draft| \1draft,\2));",s,flags=re.S)
        assert n==9,n
        lib=pkg/"src/lib.rs"
        text=lib.read_text().replace("delta_buf: Vec<u8>", "delta_buf: delta::Frame")
        text=text.replace("delta_buf: Vec::with_capacity(16 * 1024)", "delta_buf: delta::Frame::new()")
        lib.write_text(text)
        s=s.replace("let object_fit = self.snapshot","let _ = self.snapshot")
        s=s.replace("s.fit.saturating_sub(1) as u8","0u8")
    s=retained_source(pkg,oracle,s,capture)
    s=updates(pkg,oracle,s,capture)
    s=project(s,oracle,capture)
    loan=(oracle/"adapter/loan.rs").read_text()
    if not capture:
        loan=loan.replace("entries: &BTreeSet<u32>", "entries: &Rows")
    path.write_text(s+"\nmod loan {\n"+loan+"\n}\n")

def prepare(pkg,oracle):
    change(pkg,oracle,True)
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def extra(pkg,oracle):
    with (pkg/"src/delta.rs").open("a") as out:
        tests=(oracle/"boundaries.rs").read_text()
        if 'pub(crate) struct Frame {' in (pkg/"src/delta.rs").read_text():
            tests=tests.replace("&BTreeSet::new()","&Rows::default()")
            tests+="\n"+(oracle/"banks.rs").read_text()
            tests=tests.replace('let mut b = vec![42];','let mut b=Frame::default(); b.extend(&[42]);')
        out.write("\n"+tests)

def install(pkg,oracle):
    change(pkg,oracle,False)
    boundary=("exact_android","ah_delta_low_level")
    compact=("exact_android","incremental_delta_omits")
    scroll=("regressions_1241","horizontal_scroll_container")
    value=("regressions_1241","wave3_accessibility_states")
    bank=("exact_android","ah_delta_retained")
    moved=("exact_android","ah_delta_move_loan")
    events=("exact_android","ah_delta_walk_and_events")
    controls={
        "ah_delta_channels":("false",*events),
        "ah_delta_ink":("0",*events),
        "ah_delta_scheme":("false",*events),
        "ah_delta_symbol_fallback":("false",*events),
        "ah_delta_image":("false",*events),
        "ah_delta_entry_flags":("0",*events),
        "ah_delta_sections":("0",*events),
        "ah_walk_append":("0",*events),
        "ah_walk_next":("0",*events),
        "ah_delta_gesture_plan":("false",*events),
        "ah_delta_touch":("0",*events),
        "ah_delta_retire":("0",*events),
        "ah_delta_inert_tasks":("0",*events),
        "ah_delta_surface":("0",*events),
        "ah_retained_update":("0",*bank),
        "ah_delta_set_scan":("0","exact_android","ah_delta_merge"),
        "ah_index_count":("1",*bank),
        "ah_index_get":("u64::MAX",*bank),
        "ah_index_set":("0",*bank),
        "ah_index_reset":("true",*bank),
        "ah_label_reset":("false",*bank),
        "ah_label_put":("1",*bank),
        "ah_label_find":("u64::MAX",*bank),
        "ah_delta_track_moves":("false",*moved),
        "ah_delta_quiet":("false",*moved),
        "ah_delta_moves":("0",*moved),
        "ah_delta_root_count":("0",*moved),
        "ah_buffer_begin":("true",*compact),
        "ah_buffer_reserve":("0",*compact),
        "ah_buffer_finish":("true",*compact),
        "ah_buffer_view":("0",*compact),
        "ah_buffer_write":("true",*value),
        "ah_delta_revision":("0",*compact),
        "ah_delta_removed_mask":("0","exact_android","ah_delta_removal"),
        "ah_delta_wire_role":("255",*boundary),
        "ah_delta_rgba_to_argb":("0",*boundary),
        "ah_delta_child_inert":("true",*boundary),
        "ah_delta_extent":("0",*scroll),
        "ah_delta_string":("0",*boundary),
        "ah_delta_motion":("0","exact_android","named_motion_survives"),
        "ah_delta_encode_delta":("0",*compact),
        "ah_delta_writes_ids":("false",*compact),
        "ah_delta_header":("0",*compact),
        "ah_delta_node":("0",*value),
        "ah_delta_geometry":("0",*value),
        "ah_delta_paint":("0",*value),
        "ah_delta_style":("0",*value),
        "ah_delta_clip":("0",*value),
        "ah_delta_scroll":("0",*scroll),
        "ah_delta_children":("0",*value),
        "ah_delta_values":("0",*value),
    }
    import re
    calls=set(re.findall(r"\bk::(ah_\w+)\(",(pkg/"src/delta.rs").read_text()))
    assert calls==set(controls),(calls-set(controls),set(controls)-calls)
    return controls

CHANGES=[
    ("((rgba&255)<<24)|(rgba>>8)","((rgba&255)<<16)|(rgba>>8)"),
    ("if not images and raw>=6","if not images and raw>6"),
    ("if dialogs: return true","if dialogs: return false"),
    ("dst[12]=as_u8(x[3])","dst[12]=0"),
    ("dst[4]=as_u8(mask)","dst[4]=0"),
    ("0x4c565841","0x4c565842"),
    ("dst[4+i]=s[i]","dst[4+i]=0"),
    ("if (state&x[33])!=0","if (state&x[33])==0"),
    ("if value>1000000: value=1000000","if value>1000000: value=999999"),
    ("scene_put32(edit dst:,i:0,v:ah_delta_rgba_to_argb(bg))","scene_put32(edit dst:,i:0,v:bg)"),
    ("if family>65535: family=65535","if family>65535: family=0"),
    ("if x[0]!=0: value=x[i+1]","if x[0]==0: value=x[i+1]"),
    ("if table==t[14]: return 132","if table==t[14]: return 128"),
    ("if t!=x[4]: continue","if t==x[4]: continue"),
    ("if x[at]==6:","if x[at]==7:"),
    ("if work[i]==0 or x[a+1]==0","if work[i]==1 or x[a+1]==0"),
    ("work[j]=work[j]|x[start+i*2+1]|256","work[j]=x[start+i*2+1]|256"),
    ("mask=mask&(223)","mask=mask&(255)"),
    ("if (x[a+3]&x[2])!=0: continue","if (x[a+3]&x[2])==0: continue"),
    ("if x[5]!=0:\n\t\t\tlo=x[6]","if x[5]==0:\n\t\t\tlo=x[6]"),
]

def retained_source(pkg,oracle,src,capture):
    src+="\n"+(oracle/"changes.rs").read_text()
    def sub(a,b):
        nonlocal src
        assert src.count(a)==1,(a,src.count(a))
        src=src.replace(a,b)
    start="if !self.sent_nodes.is_empty() && (track_scopes || has_accent_text) {"
    quiet="if !removed.is_empty() || quiet_changed || touched_scrolls.contains(&id) {"
    if capture:
        union="for &id in self.sent_entry_nodes.union(&cur_entries) {"
        sub(union,"record_sets(&self.sent_entry_nodes,&cur_entries,false);"+union)
        xor="for &id in self.cover_roots.symmetric_difference(&covered) {"
        sub(xor,"record_sets(&self.cover_roots,&covered,true);"+xor)
        sub(start, """trace(21,&[(!self.sent_nodes.is_empty()) as u32, track_scopes as u32, has_accent_text as u32],
            &[(!self.sent_nodes.is_empty() && (track_scopes || has_accent_text)) as u8]);
                """+start)
        mark="let prev_roots_set: Option<std::collections::HashSet<u32>> ="
        sub(mark,"let before=moved.len();"+mark)
        sub("                    for n in &rev.nodes {\n                        let Some(item) = snapshot.item(n.node) else {",
            """                    record_moves(self,&self.roots,&rev.children[..root_count],&moved[before..]);
                    for n in &rev.nodes {
                        let before=moved.len();
                        let Some(item) = snapshot.item(n.node) else {""")
        mark="if prev == Some(item.children.as_slice()) {"
        sub(mark,mark+"record_moves(self, prev.unwrap(), &item.children, &[]);")
        mark="                    }\n                }\n                moved\n"
        sub(mark,"                        record_moves(self,prev.unwrap_or_default(), &item.children, &moved[before..]);\n"+mark)
        sub(quiet,"trace(22,&[(!removed.is_empty()) as u32,quiet_changed as u32,touched_scrolls.contains(&id) as u32],&[(!removed.is_empty()||quiet_changed||touched_scrolls.contains(&id)) as u8]);"+quiet)
        mark="self.roots.extend_from_slice(&rev.children[..root_count]);"
        sub(mark,mark+"trace(23,&[rev.header.roots as u32,rev.children.len() as u32],&words(&[root_count as u32]));")
        return src
    lib=pkg/"src/lib.rs"
    text=lib.read_text()
    for field,t,initial,store in [
        ("roots","Vec<u32>","Vec::new()","Roots"),
        ("prev_quiet","HashMap<u32, (u32, u32)>","HashMap::new()","Rows"),
        ("sent_nodes","HashMap<u32, u32>","HashMap::with_capacity(512)","Generations"),
        ("sent_children","HashMap<u32, Vec<u32>>","HashMap::with_capacity(256)","Rows"),
        ("cover_roots","BTreeSet<u32>","BTreeSet::new()","Rows"),
        ("scrollables","BTreeSet<u32>","BTreeSet::new()","Rows"),
        ("sent_entry_nodes","BTreeSet<u32>","BTreeSet::new()","Rows"),
        ("sent_inert","BTreeSet<u32>","BTreeSet::new()","Rows"),
        ("test_ids","HashMap<u32, String>","HashMap::with_capacity(256)","Labels")]:
        for before,after in [(t,"delta::"+store),(initial,"delta::"+store+"::default()")]:
            key=" "+field+": "+before+","
            assert text.count(key)==1,key
            text=text.replace(key," "+field+": "+after+",")
    lib.write_text(text)
    sub("let cur_entries: BTreeSet<u32> =", "let cur_entries: Rows =")
    sub("for &id in self.sent_entry_nodes.union(&cur_entries)", "for id in self.sent_entry_nodes.scan(&cur_entries,false)")
    sub("let covered = self.snapshot.cover_roots().collect();","let covered: Rows = self.snapshot.cover_roots().collect();")
    sub("for &id in self.cover_roots.symmetric_difference(&covered) {","let cover_changes=self.cover_roots.scan(&covered,true);for &id in &cover_changes {")
    sub("self.cover_roots != covered","!cover_changes.is_empty()")
    sub("self.scrollables.iter().copied().collect()","self.scrollables.keys()")
    sub("entries: &BTreeSet<u32>", "entries: &Rows")
    for filename in ["native_views.rs", "ah_nv_loan.rs"]:
        source=pkg/"src"/filename
        if source.exists():
            t=source.read_text().replace("cover_roots: &BTreeSet<u32>", "cover_roots: &crate::delta::Rows")
            source.write_text(t.replace("cover: &BTreeSet<u32>", "cover: &crate::delta::Rows"))
    sub("self.prev_quiet.insert(id, qbits) != Some(qbits)", "self.prev_quiet.put(id,&[qbits.0,qbits.1])")
    sub(quiet,"if k::ah_delta_quiet(!removed.is_empty(),quiet_changed,touched_scrolls.contains(&id)).unwrap() {")
    a=src.index(start)
    b=src.index("                moved\n",a)
    src=src[:a]+"""if k::ah_delta_track_moves(!self.sent_nodes.is_empty(),track_scopes,has_accent_text).unwrap() {
                    moved_children(self,&self.roots,root_prefix(rev),&mut moved);
                    for n in &rev.nodes {
                        if let Some(item) = snapshot.item(n.node) {
                            let old=self.sent_children.get(&n.node).unwrap_or_default();
                            moved_children(self,old,&item.children,&mut moved);
                        }
                    }
                }
"""+src[b:]
    a=src.index("        self.roots.clear();")
    b=src.index("self.roots.extend_from_slice(&rev.children[..root_count]);",a)
    src=src[:a]+"        self.roots.0.put(0,root_prefix(rev));"+src[b+len("self.roots.extend_from_slice(&rev.children[..root_count]);"):]
    sub("self.sent_children.insert(id, item.children.clone());","self.sent_children.put(id, &item.children);")
    sub("let mut fresh = HashMap::new();","let mut fresh = Labels::default();")
    sub("fresh.insert(id, name.to_owned());","fresh.put(id, name);")
    sub('self.test_ids.get(&id).map_or("", String::as_str)','self.test_ids.get(&id).unwrap_or("")')
    # Both the original dialog helper and its K replacement read
    # directly from the published UTF-8 loan in the disposable package.
    path=pkg/"src/dialogs.rs"
    s=path.read_text().replace("&std::collections::HashMap<u32, String>","&crate::delta::Labels")
    s=s.replace("Option<&HashMap<u32, String>>","Option<&crate::delta::Labels>")
    s=s.replace("test_ids.get(&id).cloned()","test_ids.get(&id).map(str::to_owned)")
    s=s.replace('map.get(&id).map_or("", |v| v.as_str())','map.get(&id).unwrap_or("")')
    path.write_text(s)
    return src+"\n"+(oracle/"adapter/retained.rs").read_text()

CHANGES.extend([
    ("if roots<children: return roots","if roots>children: return roots"),
    ("sent and (scopes or accent)","sent and (scopes and accent)"),
    ("removed or changed or touched","removed or changed"),
    ("if rows.len%5!=0 or dst.len<rows.len/5", "if rows.len%5!=0 or dst.len<=rows.len/5"),
    ("if rows[at+1]==0 or rows[at+3]==0", "if rows[at+1]==0 and rows[at+3]==0"),
    ("if rows[at+2]!=rows[at+4]", "if rows[at+2]==rows[at+4]"),
    ("previous[order[j]]==id","previous[order[j]]!=id"),
])
def provider_evidence(work):
    from pathlib import Path
    import runpy
    root=Path(__file__).resolve().parents[2]
    control=runpy.run_path(str(root/"delta/oracle/sweep.py"))
    return {"sweeps":control["verify"](root)}

CHANGES.extend([
    ("if dst.len<a+b: return 0xffffffff","if dst.len<=a+b: return 0xffffffff"),
    ("if exclusive: continue","if not exclusive: continue"),
    ("left[l]<right[r]","left[l]<=right[r]"),
])

def updates(pkg,oracle,src,capture):
    import re
    # In the stock program each call supplies its mask. Associate
    # that result with its stream before replacing the decision.
    streams=[]
    def visit(m):
        code=len(streams)
        id,mask=m.groups()
        streams.append(mask)
        if capture:
            return f"trace(25,&[{code}],&[{mask}]);"+m.group()
        return f"add_mask({id}, k::ah_delta_touch({code}).unwrap());"
    src=re.sub(r"add_mask\(([\w.]+), (MASK_[A-Z_ |]+)\);",visit,src)
    assert len(streams)==25,streams
    def before(at,text):
        nonlocal src
        assert src.count(at)==1,at
        src=src.replace(at,text+at)
    if capture:
        before("        self.encode_nodes(\n            revision,", "        record_gestures(true,&self.snapshot,None,&node_ids,&gestures,&[]);\n")
        before("        self.encode_nodes(\n            rev.header.revision,", "        record_gestures(whole,&self.snapshot,Some(rev),&node_entries,&gesture_updates,&removed_gestures);\n")
        return src
    return update_adapter(src,oracle)

def update_adapter(src,oracle):
    def sub(a,b):
        nonlocal src
        assert src.count(a)==1,(a,src.count(a))
        src=src.replace(a,b)
    def replace(first,after,body):
        a=src.index(first)
        sub(src[a:src.index(after,a)],body)
    replace("        let mut stack: Vec<(u32, bool)>", "        while let Some((id, parent_inert))", """        let mut stack=Walk::default();
        for &id in self.snapshot.roots().iter().rev() {stack.push(id,false);}
""")
    sub("stack.push((cid, eff));","stack.push(cid,eff);")
    replace("        #[cfg(exact_dynamic_colours)]\n        if let Some(p) = self.dynamic_colours.palette",
            "    #[inline]\n    fn placeholder_role_argb", """        let palette=self.dynamic_colours.palette;
        let colour=palette.map_or(0,|p|p.role(dynamic_colours::MaterialRole::OnSurface,dark));
        k::ah_delta_surface(palette.is_some(),dark,colour).unwrap()
    }

""")
    replace("        #[allow(unused_mut)]\n        let mut gestures:", "        #[cfg(all(exact_native, exact_dialogs))]",
            "        let (gestures,_) = selected_gestures(&self.snapshot,true,None,&node_ids);\n")
    replace("        #[allow(unused_mut)]\n        let mut gesture_updates:",
            "        self.encode_nodes(\n            rev.header.revision,", """        let (gesture_updates,removed_gestures)=selected_gestures(&self.snapshot,whole,Some(rev),&node_entries);
""")
    sub("let mut inert_toggled: BTreeMap<u32, bool> = BTreeMap::new();","let mut inert_toggled=Rows::default();")
    sub("self.sent_nodes.remove(&id);\n                self.sent_children.remove(&id);", """let retire=k::ah_delta_retire(self.snapshot.item(id).is_some()).unwrap();
                if retire&1!=0 {self.sent_nodes.remove(&id);self.sent_children.remove(&id);}""")
    sub("if self.snapshot.item(id).is_none() {","if retire&2!=0 {")
    replace("            let inert_active =", "                    let cur_entries: Rows =", """            let tasks=k::ah_delta_inert_tasks(was_inert,self.snapshot.has_authored_inert(),data[1]!=0).unwrap();
            if tasks&1!=0 {
                if tasks&2!=0 {
""")
    sub("if was_inert {","if tasks&4!=0 {")
    for item in ("id","n.node"):
        sub(f"inert_toggled.insert({item}, is_inert);", f"inert_toggled.put({item}, &[is_inert as u32]);")
    sub("let mut touched_scrolls: BTreeSet<u32> = BTreeSet::new();","let mut touched_scrolls=Rows::default();")
    replace("                let mut visited: BTreeSet<u32> = inert_toggled", "                    add_mask(root,", """                let ids=inert_toggled.keys();
                let mut visited: Rows=ids.iter().copied().collect();
                for root in ids {
                    let root_inert=inert_toggled.get(&root).unwrap()[0]!=0;
""")
    sub("let mut stack = vec![(root, root_inert)];","let mut stack=Walk::default();stack.push(root,root_inert);")
    sub("stack.push((cid, cid_inert));","stack.push(cid,cid_inert);")
    return src+"\n"+(oracle/"adapter/updates.rs").read_text()

CHANGES.extend([
    ("if stream==5: return 33","if stream==5: return 32"),
    ("if stream==16: return 134","if stream==16: return 6"),
    ("if stream==19: return 132","if stream==19: return 4"),
    ("if kind==1 and present and x[at+4]!=0","if kind==1 and present and x[at+4]==0"),
    ("keys[row]!=keys[order[i-1]]","keys[row]==keys[order[i-1]]"),
    ("if not present: marks[row]=2","if present: marks[row]=2"),
    ("if present: return 1\n\treturn 3","if present: return 3\n\treturn 3"),
    ("if not was: return 3","if not was: return 1"),
    ("if present: return colour","if present: return 0"),
])

def project(src,oracle,capture):
    src+="\n"+(oracle/"projection.rs").read_text()
    def sub(a,b):
        nonlocal src
        assert src.count(a)==1,(a,src.count(a))
        src=src.replace(a,b)
    def replace(first,after,body):
        a=src.index(first)
        sub(src[a:src.index(after,a)],body)
    paint="                #[cfg(exact_dynamic_colours)]\n                {\n                    let mut channels"
    ink="                #[cfg(exact_dynamic_colours)]\n                dynamic_colours::apply_text_roles("
    if capture:
        sub(paint,"""                trace(27,&delta_channels(&self.snapshot,id,dark),&words(&[bg,top.to_bits(),right.to_bits(),bottom.to_bits(),left.to_bits(),bt,br,bb,bl,tl_x.to_bits(),tr_x.to_bits(),br_x.to_bits(),bl_x.to_bits()]));
"""+paint)
        sub(ink,"""                trace(28,&delta_ink(&self.snapshot,id,dark,n.kind),&words(&[text_color_opt.unwrap_or_default(),text_color_opt.is_some() as u32 + 2 * is_symbol as u32]));
"""+ink)
    else:
        replace("                #[allow(unused_mut)]\n                let (\n                    mut bg,",paint,"""                let p=delta_channels(&self.snapshot,id,dark);
                let mut row=[0;13];
                assert!(k::ah_delta_channels(&p[1..],dark,&mut row).unwrap());
                let [mut bg,top,right,bottom,left,mut bt,mut br,mut bb,mut bl,tl_x,tr_x,br_x,bl_x]=row;
                let [mut top,mut right,mut bottom,mut left]=[top,right,bottom,left].map(f32::from_bits);
                let [tl_x,tr_x,br_x,bl_x]=[tl_x,tr_x,br_x,bl_x].map(f32::from_bits);
""")
        replace("                #[cfg(exact_canvas_images)]\n                let (is_symbol, is_raster_image)",ink,"""                let intent=k::ah_delta_ink(&delta_ink(&self.snapshot,id,dark,n.kind)).unwrap();
                assert_ne!(intent,u64::MAX);
                let is_symbol=intent & (1<<33)!=0;
                let mut text_color_opt=(intent&(1<<32)!=0).then_some(intent as u32);
""")
        sub("if text_color_opt.is_none() && is_symbol {","if k::ah_delta_symbol_fallback(is_symbol,text_color_opt.is_some()).unwrap() {")
        sub("if mask & (MASK_PAINT | MASK_TEXT_STYLE | MASK_META_STR) != 0 {","if k::ah_delta_scheme(mask as u32).unwrap() {")
        sub("if src.kind == 2 {","if k::ah_delta_image(src.kind).unwrap() {")
    left=src.index("        #[cfg(exact_native)]\n        encode_motion(")
    right=src.index("        self.delta_buf = buf;",left)
    body=src[left:right]
    import re
    # Keep each original build selection on its own callback arm.
    marks=[0,body.index("        crate::gestures::" if capture else "        buf.section(|draft| crate::gestures::"),
           body.index("        #[cfg(any(exact_back_fence"), body.index("let args=valued_entries.iter()")]
    marks.extend(m.start() for m in re.finditer(r"^        #\[cfg\(",body,re.M) if m.start()>marks[3])
    assert len(marks)==10 and sorted(marks)==marks
    parts=[]
    for op,(a,b) in enumerate(zip(marks,marks[1:]+[len(body)]),1):
        block=body[a:b].strip()
        cfg=""
        if block.startswith("#[cfg"):
            cfg,block=block.split("\n",1)
        if capture:
            note="if whole {11} else {1}" if op==1 else str(op)
            if op==3:
                block=block.replace("if !self.snapshot.entries().is_empty() {","if !self.snapshot.entries().is_empty() {observed.push(3);")
            else:
                block="{ observed.push("+note+");\n"+block+"\n}"
            parts.append(cfg+"\n"+block)
        else:
            parts.append(tail_arm(op,cfg,block))
    if capture:
        result="let mut observed:Vec<u32>=Vec::new();\n"+"\n".join(parts)+"\ntrace(29,&[delta_features(),whole as u32,(!self.snapshot.entries().is_empty()) as u32],&words(&observed));\n"
    else:
        result="""let mut actions=[0;10];
        let count=k::ah_delta_sections(delta_features(),whole,!self.snapshot.entries().is_empty(),&mut actions).unwrap();
        for &op in &actions[..count as usize] {
            match op {
"""+'\n'.join(parts)+"""
                _=>unreachable!(),
            }
        }
"""
    return src[:left]+result+src[right:]

def tail_arm(op,cfg,block):
    tag=str(op)
    if op==1:
        tag="1 | 11"
        block=block.replace("if whole { None } else { _rev }","if op==11 { None } else { _rev }")
    if op==3:
        block=block.strip().removeprefix("if !self.snapshot.entries().is_empty()")
        a=block.index("            #[cfg(all(exact_native, exact_dialogs))]")
        b=block.index("            #[cfg(exact_native)]\n            let tabbed",a)
        block=block[:a]+"""            let mut first=true;
            for r in &mut entry_rows {
                let action=k::ah_delta_entry_flags(r.node_id,self.dialogs.hidden_roots.contains(&r.node_id),r.is_back_top,first,self.snapshot_back_guarded).unwrap();
                if action&1!=0 {r.is_back_top=false;}
                if action&2!=0 {
                    r.back_guarded=action&4!=0;
                    first=false;
                }
            }
"""+block[b:]
        block=block.replace("r.node_id != 0 && self.dialogs.hidden_roots.contains(&r.node_id)",
          "k::ah_delta_entry_flags(r.node_id,self.dialogs.hidden_roots.contains(&r.node_id),false,false,false).unwrap()&1!=0")
    return f"{cfg}\n{tag}=>{{\n{block}\n}},"

CHANGES.extend([
    ("row[5+i]=paint[6+2*i+side]","row[5+i]=paint[6+2*i]"),
    ("row[9+i]=paint[14+i]","row[9+i]=paint[13+i]"),
    ("let symbol=image and x[2]==2","let symbol=image and x[2]!=2"),
    ("if x[7]!=0:\n\t\treturn result|","if x[7]==0:\n\t\treturn result|"),
    ("if x[4]!=0 and (symbol or not image)","if x[4]!=0 and symbol"),
    ("return symbol and not present","return symbol and present"),
    ("return (mask&134)!=0","return (mask&6)!=0"),
    ("return kind==2","return kind==1"),
    ("if id!=0 and hidden: return 1","if id==0 and hidden: return 1"),
    ("if top and first:","if top or first:"),
    ("if whole: dst[n]=11","if whole: dst[n]=1"),
    ("if (features&2)!=0 and entries","if (features&2)!=0 or entries"),
    ("dst[n]=5+i","dst[n]=4+i"),
])
