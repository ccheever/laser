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
    path.write_text(s+"\nmod loan {\n"+(oracle/"adapter/loan.rs").read_text()+"\n}\n")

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
            tests=tests.replace('let mut b = vec![42];','let mut b=Frame::default(); b.extend(&[42]);')
        out.write("\n"+tests)

def install(pkg,oracle):
    change(pkg,oracle,False)
    boundary=("exact_android","ah_delta_low_level")
    compact=("exact_android","incremental_delta_omits")
    scroll=("regressions_1241","horizontal_scroll_container")
    value=("regressions_1241","wave3_accessibility_states")
    return {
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
