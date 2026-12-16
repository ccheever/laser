"""Scratch-only body substitutions. Rust test text is checked byte for byte."""
from pathlib import Path
import os, re, shutil, subprocess, sys
from workspace import mirror, method
from gate import HERE,OUT,RUST,binding,run,rust

FILES=HERE/"oracle/adapter"
def install_lines(src):
    path=src/"lines.rs"
    original=path.read_text()
    table=original[original.index("pub(crate) trait LineTable"):original.index("struct Entry {")]
    text=original[:original.index("/// The hash a block")] + table + (FILES/"lines.rs").read_text()
    text+=original[original.index("/// Opaque session"):original.index("#[derive(Default)]\npub struct InlineCacheSlot")]
    assert text.count(", PartialEq, Eq, Hash)]")==4
    text=text.replace(", PartialEq, Eq, Hash)]",", Eq, Hash)]")
    text+=original[original.index("#[cfg(test)]"):]
    text=method(text,"bounds",body="bounds(self)")
    text=method(text,"words",body="""let mut dst=[0;6];
        assert!(k::la_text_line_value(1,&glyph_input(self),&mut dst).unwrap()); dst""")
    text=method(text,"eq",body="""let mut v=[0;24];
        v[..12].copy_from_slice(&glyph_input(self));v[12..].copy_from_slice(&glyph_input(other));
        k::la_text_line_value(2,&v,&mut []).unwrap()""")
    writes="""self.words().hash(hasher);
        self.source.hash(hasher);
        self.position.hash(hasher);"""
    assert text.count(writes)==1
    text=text.replace(writes,"hash_glyph(self,hasher);")
    assert text.split("#[cfg(test)]")[-1]==original.split("#[cfg(test)]")[-1]
    path.write_text(text)
    (src/"pack.rs").write_text((HERE/"oracle/pack.rs").read_text().replace("use exact_layout::*;","use crate::*;"))
    with (src/"lib.rs").open("a") as f: f.write("\nmod pack;\n")

def install_shape(src):
    path=src/"shaper.rs"
    text=path.read_text().replace("pub const fn","pub fn")
    text=text[:text.index("#[derive(Clone)]\nstruct ParagraphBytes")] + text[text.index("impl ShapeParagraph {"):]
    def patch(name,body,owner=""):
        nonlocal text
        text=method(text,name,body=body,start=text.index(owner) if owner else 0)
    patch("FontId","let d=font_cmd(index,false);FontInstance(d[0],d[1])")
    text=text.replace("    const CUSTOM_STACK_END: u32 = 0xFFFE_0000;", "")
    patch("generic","let d=font_cmd(family.into(),italic);Self(d[2],d[1])")
    patch("custom_stack","let d=font_cmd(stack.into(),italic);Self(d[3],d[1])")
    patch("generic_spec","let d=font_cmd(self.0,false);(d[4]!=0).then_some((d[5] as _,d[6]!=0))")
    patch("custom_stack_spec","let d=font_cmd(self.0,false);(d[7]!=0).then_some((d[8] as _,d[9]!=0))")
    patch("at_size","let x=text_k::la_text_defaults(4,self.0.into(),px.to_bits().into()).unwrap(); Self((x>>32) as _,x as _)")
    patch("size","f32::from_bits(text_k::la_text_defaults(7,self.0.into(),self.1.into()).unwrap().try_into().unwrap())")
    patch("default","let x=text_k::la_text_defaults(8,0,0).unwrap(); Self((x>>32) as _,x as _)")
    patch("collector","assert_eq!(text_k::la_text_defaults(0,0,0).unwrap(),0);None")
    patch("poll_shape","assert_eq!(call(&encode(14,req),req.paragraph)[0],1);core::task::Poll::Ready(self.shape(req))")
    patch("poll_text","assert_eq!(text_k::la_text_defaults(3,0,0).unwrap(),0);core::task::Poll::Ready(None)")
    patch("fallback_window_limit","text_k::la_text_defaults(1,0,0).unwrap().try_into().unwrap()")
    patch("fallback_is_edit_local","text_k::la_text_defaults(2,0,0).unwrap()!=0")
    patch("fallback_window", """let d=call(&[15,index(target.start),index(target.end)],text);
        assert_eq!(d[0],3,"invalid fallback window");
        self.fallback(&text[d[1] as usize..d[2] as usize],style,lang)""")
    patch("hash","text_k::la_text_defaults(14,0,self.0.store.borrow_mut().hash(0).unwrap()).unwrap()")
    text=text.replace("h.write_u64(self.0.hash)","h.write_u64(text_k::la_text_defaults(5,self.hash(),0).unwrap())")
    patch("with_capacity","reserve_paragraph(capacity,false)")
    patch("default","reserve_paragraph(0,true)","impl Default for ShapeParagraph")
    for op,name in enumerate(["as_str","as_ref","deref"],11):
        patch(name,f"paragraph_view(self,{op})")
    patch("ptr_eq","text_k::la_text_defaults(10,alloc::rc::Rc::as_ptr(&self.0) as usize as u64,alloc::rc::Rc::as_ptr(&other.0) as usize as u64).unwrap()!=0")
    patch("push","append(self,ch)")
    patch("from","paragraph(text)")
    patch("from","paragraph_owned(text)","impl From<String>")
    patch("eq","text_k::la_text_pair(16,&[],self.as_bytes(),other.as_bytes(),self.hash(),other.hash(),self.ptr_eq(other)).unwrap()!=0")
    patch("eq","text_k::la_text_pair(11,&[],self.as_bytes(),other.as_bytes(),0,0,false).unwrap()!=0","impl PartialEq<&str>")
    patch("fmt","debug_paragraph(self,f)")
    patch("cmp","compare(self,other,9)")
    patch("partial_cmp","Some(compare(self,other,17))")
    patch("request","request_view(self)")
    patch("is_valid","validate(self,5,self.font,&[])")
    patch("accepts","validate(self,6,run.font,&run.glyphs)")
    patch("accepts_font","validate(self,6,run.font,&[])")
    patch("accepts_glyph","accepted(self,glyph,previous)")
    patch("default",'Self{em:f32::from_bits(call(&[3,0,0],"")[12])}',"impl Default for DeterministicShaper")
    for name,body in {
        "fallback_is_edit_local":'call(&[3,0,0],"")[10]!=0',
        "shape":"shape_run(self.em,req)",
        "metrics":"metrics_for(self.em)",
        "fallback":'''let d=call(&[4,style.font.0,style.size.to_bits(),0,index(text.len())],text);
            if d[0]==0{vec![]}else{vec![(d[1] as usize..d[2] as usize,FontInstance(d[3],d[4]))]}''',
        "word_boundaries":'assert_eq!(call(&[3,0,0],"")[11],0);None',
        "capabilities":'''let d=call(&[3,0,0],"");
            ShaperCapabilities{range_in_context:d[7]!=0,unsafe_to_break:d[8]!=0,unsafe_to_concat:d[9]!=0}'''
    }.items(): patch(name,body,"impl Shaper for DeterministicShaper")
    path.write_text(text+"\n"+(FILES/"shaper.rs").read_text())

def suite(work,package,env,label):
    cmd=["cargo","test","--offline","--locked","-p",package,"--","--include-ignored"]
    log=OUT/f"{label}-{package}.log"
    with log.open("w") as f:
        p=subprocess.run(cmd,cwd=work,env=env,stdout=f,stderr=subprocess.STDOUT)
    data=log.read_text()
    if p.returncode:
        print(data[-3500:])
        p.check_returncode()
    rows=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",data)
    assert rows and not any(int(f)+int(i) for _,f,i in rows)
    return dict(command=" ".join(cmd),passed=sum(int(n) for n,_,_ in rows),failed=0,ignored=0)

def refusals(work,env,label):
    binary=OUT/f"{label}-refusals"
    extra=[f"-Ldependency={OUT}"]
    run("rustc","--test",*rust(work,env,debug=True),*extra, HERE/"oracle/refusals.rs",
        "-o",binary,cwd=RUST,env=env)
    proc=subprocess.run([binary],text=True,stdout=subprocess.PIPE)
    print(proc.stdout,flush=True)
    proc.check_returncode()
    return int(re.search(r"test result: ok. (\d+) passed",proc.stdout)[1])

def probes(work,env,label,link):
    flags=rust(work,env,debug=True)
    for name in ("wide","dispatch"):
        path=OUT/f"{label}-{name}"
        run("rustc",*flags,*link,HERE/f"oracle/{name}.rs","-o",path,cwd=RUST,env=env)
        data=run(path)
        path.with_suffix(".txt").write_text(data)
        if name=="wide":
            assert data==(HERE/"oracle/wide.txt").read_text(),label
            count=sum(not line.startswith("endpoint ") for line in data.splitlines())
    return [line.split("\t",2) for line in data.splitlines()],count

def routes(work,env,link):
    stock,n=probes(RUST,os.environ,"stock",link)
    adapted,m=probes(work,env,"adapted",link)
    assert n==m and len(stock)==len(adapted)>0
    def missing(rows):
        return [name for name,hit,_ in rows if hit!="true"]
    assert not missing(adapted),missing(adapted)
    rejected=[]
    for i,((name,hit,value),(other,_,result)) in enumerate(zip(stock,adapted)):
        assert hit=="false" and (name,value)==(other,result), (name,value,other,result)
        # Substitute the real unmodified Rust answer and its execution
        # trace for each individual operation. The same guard must reject it.
        mutant=adapted.copy()
        mutant[i]=stock[i]
        assert missing(mutant)==[name]
        # Run the operation again with a bad answer, in isolation.
        # Prior observations must agree. Any signal or unarmed panic fails.
        trial=run(OUT/"adapted-dispatch",name).splitlines()
        observed=[line.split("\t",2) for line in trial]
        assert len(observed)==i+1 and observed[:-1]==adapted[:i],name
        assert observed[i][:2]==[name,"true"] and observed[i][2]!=value,("discarded K answer",name)
        rejected.append(name)
    entries=[name.split("@")[0] for name in rejected if name.endswith("@0")]
    assert len(set(entries))==len(entries)
    assert rejected==[f"{name}@{case}" for case in range(4) for name in entries]
    print("Rust-only substitutions rejected",len(rejected),flush=True)
    return dict(wide_cases=n,skips_rejected=len(rejected),answers_rejected=len(rejected),entries=entries,scenarios=len(rejected)//len(entries))

def runtime_metrics(work,env,link):
    import struct
    seed,count=20261216,1_000_000
    def measure(tree,opts,label):
        binary=OUT/f"{label}-metrics"
        run("rustc",*rust(tree,opts,debug=True),*link,"-Copt-level=3",
            HERE/"oracle/runtime_metrics.rs","-o",binary,cwd=RUST,env=opts)
        data=subprocess.check_output([binary,str(seed),str(count),label])
        assert len(data)==32*(count+1)
        return data
    control=measure(RUST,os.environ,"stock")
    overlay=measure(work,env,"adapted")
    if control!=overlay:
        offset=next(i for i,(a,b) in enumerate(zip(control,overlay)) if a!=b)//32*32
        raise AssertionError([hex(n) for n in struct.unpack_from("<8I",control,offset)]+
                             [hex(n) for n in struct.unpack_from("<8I",overlay,offset)])
    assert struct.unpack_from("<I",control)[0]==0x7fc12345
    nans=sum((n&0x7fffffff)>0x7f800000 for n, in struct.iter_unpack("<I28x",memoryview(control)[32:]))
    assert 0<nans<count
    return dict(seed=seed,random=count,random_nan=nans,explicit="0x7fc12345",
                traced=len(overlay)//32,fields=7,bit_exact=True)

def integrated():
    work=mirror("text-ffi")
    src=work/"layout/api/src"
    install_lines(src)
    install_shape(src)
    # Force Cargo to notice a restored (older mtime) stock file in a reused mirror.
    for module in ("lines.rs","shaper.rs"):
        (src/module).touch()
    for folder in ["tests","examples"]:
        for ref in (RUST/"layout/api"/folder).rglob("*.rs"):
            assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    link=binding(trace=True)
    flags="\x1f".join(link)
    if sys.platform=="darwin":
        # The unchanged paid_by_use test asks for GNU-style nm flags.
        nm=shutil.which("llvm-nm")
        if not nm:
            nm=run("xcrun","--find","llvm-nm").strip()
        tools=OUT/"bin"
        tools.mkdir(exist_ok=True)
        (tools/"nm").unlink(missing_ok=True)
        (tools/"nm").symlink_to(nm)
        os.environ["PATH"]=str(tools)+os.pathsep+os.environ["PATH"]
    env={**os.environ,"CARGO_NET_OFFLINE":"true","CARGO_TARGET_DIR":str(OUT/"cargo-k"),
         "CARGO_ENCODED_RUSTFLAGS":flags,"CARGO_ENCODED_RUSTDOCFLAGS":flags}
    results={"routes":routes(work,env,link),"runtime_metrics":runtime_metrics(work,env,link)}
    for package in ["exact-layout","exact-text-typeset"]:
        control=suite(RUST,package,{**os.environ,"CARGO_NET_OFFLINE":"true"},"stock")
        adapted=suite(work,package,env,"adapted")
        assert control==adapted
        print(package,adapted,flush=True)
        results[package]=adapted
    results["stock_refusals"]=refusals(RUST,os.environ,"stock")
    results["adapted_refusals"]=refusals(work,env,"adapted")
    assert results["stock_refusals"]==results["adapted_refusals"]>0
    # Exercise public bodies that the stock suites do not call.
    flags=rust(work,env)
    run("rustc",*flags,f"-Ldependency={OUT}",HERE/"oracle/check.rs","-o",OUT/"adapted",cwd=RUST,env=env)
    data=run(OUT/"adapted")
    assert data==(HERE/"oracle/vectors.jsonl").read_text()
    for label,opts,build in [("stock",os.environ,rust()),("adapted",env,flags)]:
        path=OUT/f"{label}-large"
        run("rustc",*build,f"-Ldependency={OUT}",HERE/"oracle/large.rs","-o",path,cwd=RUST,env=opts)
        output=run(path)
        assert output==(HERE/"oracle/large.txt").read_text(),label
        results[label+"_large"]={k:int(n) for k,n in (line.split() for line in output.splitlines())}
    results["adapted_vectors"]=len(data.splitlines())
    return results
