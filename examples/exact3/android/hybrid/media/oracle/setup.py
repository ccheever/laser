TARGETS=["--lib",*[x for name in ("symbols","video","vectors","transforms_href","image_placeholder") for x in ("--test",name)]]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=1048576"]
MODULES=[("video","Video","video"),("vectors","Vector","vector"),("transforms","Transform","transform")]

def module(pkg,name,s):
    (pkg/f"src/ah_{name}.rs").write_text(s)
    with (pkg/"src/lib.rs").open("a") as out:
        out.write(f"\nmod ah_{name};\n")

def prepare(pkg,oracle):
    # Extract the original float closure verbatim for exceptional column tests.
    source=(pkg/"src/transforms.rs").read_text()
    start=source.index("    let values = |tr: &Transform|")
    end=source.index("\n    };",start)+7
    module(pkg,"stock_columns","use exact_scene::Transform;\npub fn values(tr:&Transform)->[f32;6]{\n"+
           source[start:end]+"\n    values(tr)\n}\n")
    module(pkg,"answers",(oracle/"answers.rs").read_text()+"\n"+(oracle/"capture.rs").read_text())
    module(pkg,"loan",(oracle/"index_reference.rs").read_text()+(oracle/"adapter/loan.rs").read_text())
    # The benchmark pays the same owned return cost as the real adapter.
    adapter=(oracle/"adapter/vectors.rs").read_text().replace("crate::ah_k::","super::k::")
    (pkg/"src/ah_native").mkdir()
    (pkg/"src/ah_native/decoded.rs").write_text("use crate::vectors::{VectorTail,VectorTailRow,VectorPartOverride};\n"+adapter)
    for name,prefix in [("video","use crate::video::{VideoTail,VideoTailRow};"),
                        ("transforms","use crate::transforms::TransformTail;"),("symbols","")]:
        adapter=(oracle/"adapter"/(name+".rs")).read_text().partition("#[cfg(all(exact_native, exact_hrefs))]")[0]
        (pkg/"src/ah_native"/(name+".rs")).write_text(prefix+"\n"+adapter.replace("crate::ah_k::","super::k::"))
    (pkg/"src/ah_native/wide.rs").write_bytes((oracle/"wide.rs").read_bytes())
    extra(pkg,oracle)
    for i,(name,ty,stem) in enumerate(MODULES,1):
        p=pkg/f"src/{name}.rs"
        s=p.read_text()
        if i==3: s=observe_href(s)
        enc=f"encode_{stem}_tail"
        dec=f"decode_{stem}_tail"
        a=s.index("pub(crate) fn "+enc)
        sig=s[a:s.index("{",a)+1]
        args="host_dark,ignore_colour_scope," if i==2 else ""
        flags=args or "false,false,"
        live=f"live_{name}s" if i==1 else f"live_{name}"
        s=s.replace("fn "+enc+"(","fn orig_encode(").replace("fn "+dec+"(","fn orig_decode(")
        s+=f"""
{sig}
    let start=buf.len();
    let (x,src,_)=crate::ah_loan::loan({i},whole,rev,snapshot,node_entries,{flags}{live});
    orig_encode(buf,whole,rev,snapshot,node_entries,{args}{live});
    crate::ah_answers::capture({i},&x,&src,&buf[start..],{live});
}}
pub fn {dec}(s:&[u8])->Option<{ty}Tail>{{
    let result=orig_decode(s);
    let dst=result.as_ref().map(crate::ah_answers::{stem}).unwrap_or_default();
    crate::ah_trace::emit({i},s,&crate::ah_answers::words(&dst));
    result
}}
"""
        p.write_text(s)
    p=pkg/"src/symbols.rs"
    p.write_text(p.read_text().replace("fn encode_symbol(","fn orig_encode(")+"""
pub fn encode_symbol(source:&str)->Option<String>{
    let out=orig_encode(source);
    crate::ah_trace::emit(4,source.as_bytes(),out.as_deref().unwrap_or("").as_bytes());
    out
}
""")
    import sys
    if sys.argv[2:3]==["quick"]: return ["--lib","ah_generated"]
    return TARGETS

def extra(pkg,oracle):
    tests=(pkg/"tests/transforms_href.rs").read_text()
    fixture=tests[tests.index("const TRANSFORM_HREF_APP"):tests.index("const FENCED_HREF_APP")]
    with (pkg/"src/lib.rs").open("a") as out:
        out.write("\n#[cfg(test)] "+fixture.replace("TRANSFORM_HREF_APP","AH_PRESS_FIXTURE"))
        out.write("\n"+(oracle/"press.rs").read_text())
        out.write("\n"+(oracle/"boundaries.rs").read_text())
        if (pkg/"src/ah_loan.rs").read_text().find("pub struct Live(")>=0:
            out.write("\n"+(oracle/"index_tests.rs").read_text())

def trace_counts(work):
    import sys
    if sys.argv[2:3]==["quick"]: return {}
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install(pkg,oracle):
    load=lambda n:(oracle/"adapter"/(n+".rs")).read_text()
    module(pkg,"loan",(oracle.parents[1]/"shared/oracle/live.rs").read_text()+load("loan")+"\n"+load("publish"))
    lib=pkg/"src/lib.rs"
    src=lib.read_text()
    for field in ("live_videos","live_vectors","live_transforms"):
        for old,new in (("BTreeSet<u32>","crate::ah_loan::Live"),("BTreeSet::new()","crate::ah_loan::Live::new()")):
            assert src.count(field+": "+old)==1
            src=src.replace(field+": "+old,field+": "+new)
    lib.write_text(src)
    p=pkg/"src/symbols.rs"
    s=p.read_text()
    p.write_text(s[:s.index("use exact_schema")]+s[s.index("pub const VECTOR_PREFIX"):s.index("/// Resolve a")]+load("symbols"))
    for i,(name,ty,stem) in enumerate(MODULES,1):
        p=pkg/f"src/{name}.rs"
        s=p.read_text()
        enc=f"pub(crate) fn encode_{stem}_tail"
        if i==2:
            start=s.index("fn find_svg_root")
            prefix=s[:start]+s[s.index("/// Decoded `EXVC` vector delta wire tail."):s.index("/// Decode an `EXVC`")]
        else:
            prefix=s[:s.index(enc)]
        sig=s[s.index(enc):s.index("{",s.index(enc))+1]
        flags="host_dark,ignore_colour_scope," if i==2 else "false,false,"
        live=f"live_{name}s" if i==1 else f"live_{name}"
        sig=sig.replace("&mut BTreeSet<u32>","&mut crate::ah_loan::Live")
        p.write_text(prefix+sig+f"""
    let (x,src,ids)=crate::ah_loan::loan({i},whole,rev,snapshot,node_entries,{flags}{live});
    crate::ah_loan::publish({i},&x,&src,&ids,buf,{live});
}}
"""+load(name))
    return {
        "ah_media_window":("u32::MAX","exact_android","ah_window_prefix"),
        "ah_media_reserve":("0","video","video_node_admits"),
        "ah_live_index":("0","video","video_node_admits"),
        "ah_live_publish":("true","video","video_node_admits"),
        "ah_live_reset":("true","exact_android","ah_node_set_owner"),
        "ah_live_has":("false","exact_android","ah_node_set_owner"),
        "ah_video_decode_video_tail":("0","video","video_node_admits"),
        "ah_video_encode_video_tail":("0","video","video_node_admits"),
        "ah_vectors_decode_vector_tail":("0","vectors","inline_svg_emits"),
        "ah_vectors_encode_vector_tail":("0","vectors","inline_svg_emits"),
        "ah_transforms_decode_transform_tail":("0","transforms_href","the_canvas_receives"),
        "ah_transforms_encode_transform_tail":("0","transforms_href","the_canvas_receives"),
        "ah_transforms_press_or_external_href":("0","transforms_href","translate_emits"),
        "ah_symbols_encode_symbol":("0","symbols","plant_life_symbols"),
    }

def focus(name,source,body,lines,root):
    # Rebuild the tail module and all of its comparisons without
    # compiling the independent icon parser on each mechanical edit.
    if name=="symbols":
        return source,body,lines
    assert name in {"tails","publish","transforms","vectors"}
    sources=['from "text.lsrk" import base_compare, base_validate',
             (root.parent/"vendor/scene/bytes.lsrk").read_text()]
    for path in ["vendor/base/libm/remainder","vendor/schema/types","vendor/schema/common",
                 "vendor/num/utf8","tails","transforms","vectors","publish"]:
        sources.append((root/(path+".lsrk")).read_text())
    body=body[:body.index("fn ah_media_icon")]+body[body.index("fn ah_media_published"):]
    body="\n".join(l for l in body.splitlines() if "return ah_media_icon(" not in l)
    body=body.partition("// Symbol loan checks")[0]
    joined="\n".join(sources).splitlines()
    joined.sort(key=lambda line: not line.startswith("from "))
    return "\n".join(joined),body,[l for l in lines if not l.startswith("4 ")]

def observe_href(s):
    # Wrap individual provider reads in the reference body, preserving
    # short circuiting. Record only the operations actually performed.
    start=s.index("        if self.sync_auth_fence_at(now_ms)")
    end=s.index("\n    }",start)
    body=s[start:end]
    def observe(old,new):
        nonlocal body
        assert body.count(old)==1,old
        body=body.replace(old,new)
    observe("self.sync_auth_fence_at(now_ms)",
            "{ops.push(1); x[6]=self.sync_auth_fence_at(now_ms) as u64; x[6]!=0}")
    observe("self.engine.seen_auth_epoch() != self.snapshot_auth_epoch",
            "{ops.push(2); x[7]=self.engine.seen_auth_epoch(); x[8]=self.snapshot_auth_epoch; x[7]!=x[8]}")
    observe("self.dialogs.blocks_background_node(&self.snapshot, node)",
            "{ops.push(3); x[9]=self.dialogs.blocks_background_node(&self.snapshot,node) as u64; x[9]!=0}")
    observe("match self.engine.live_external_href(target)", "ops.push(4); match self.engine.live_external_href(target)")
    observe("External(dest) => Some(dest)", "External(dest) => {x[10]=1; payload.extend_from_slice(dest.as_bytes()); Some(dest)}")
    observe("Blocked => None", "Blocked => {x[10]=2; None}")
    observe("let _ = self.press(", "x[10]=3; ops.push(5); x[11]=self.press(")
    observe("generation, now_ms);", "generation, now_ms) as u64;")
    return s[:start]+"""
        let mut x=[self.snapshot.header.session, revision, node as u64, generation as u64,
                   now_ms, cfg!(exact_dialogs) as u64, 0,0,0,0,0,0];
        let mut ops=Vec::new();
        let mut payload=Vec::new();
        let result=(||{
""" + body + """
        })();
        let mut input=crate::ah_trace::words(&x);
        input.extend(payload);
        let mut output=vec![ops.len() as u8];
        output.extend(ops);
        output.push(if result.is_some(){6}else{0});
        output.extend(result.as_deref().unwrap_or("").as_bytes());
        crate::ah_trace::emit(8,&input,&output);
        result
""" +s[end:]

CHANGES=[
    ("if not num_utf8(src.tail(lo).take(len)): return SC_NONE","if not num_utf8(src.tail(lo).take(len)): return SC_SHORT"),
    ("if n>0x7fffffff: return 0xffffffff","if n>=0x7fffffff: return 0xffffffff"),
    ("0x45585644","0x45585645"),
    ("magic==AH_VIDEO_TAIL_MAGIC and p!=s.len","magic==AH_VIDEO_TAIL_MAGIC and p>s.len"),
    ("if flags>=2: width=6","if flags>3: width=6"),
    ("if not scene_finite(bits): return 0","if not scene_finite(bits): return 1"),
    ("if count>(s.len-p)/17","if count>=(s.len-p)/17"),
    ("let scale: f32=1000.0","let scale: f32=100.0"),
    ("if kind==2: c=76","if kind==2: c=77"),
    ("if reply==3: return 5","if reply==3: return 0"),
    ("r.op==2 and reply==epoch","r.op==2 and reply!=epoch"),
    ("if r.flags!=0: return 3","if r.flags!=0: return 4"),
    ("a=a^0x80000000","a=a^0x00000000"),
    ("if x[p+4]==2: return 1","if x[p+4]==2: return 0"),
    ("let site=x[first+8]","let site=x[first+8]+1"),
    ("work[j]=4","work[j]=0"),
    ("if work[i]==4: removed+=1","if work[i]==4: removed+=2"),
    ("dst[at+8]=as_u8(x[p+9])","dst[at+8]=as_u8(x[p+9]+1)"),
]
