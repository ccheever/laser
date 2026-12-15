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
    text+=original[original.index("/// Opaque session"):]
    text=method(text,"bounds",body="bounds(self)")
    text=method(text,"words",body="""let mut dst=[0;6];
        assert!(k::la_text_line_value(1,&glyph_input(self),&mut dst).unwrap()); dst""")
    text=method(text,"eq",body="""let mut v=[0;20];
        v[..10].copy_from_slice(&glyph_input(self));v[10..].copy_from_slice(&glyph_input(other));
        k::la_text_line_value(2,&v,&mut []).unwrap()""")
    text=text.replace('let table = slot.as_mut()?.as_any_mut().downcast_mut::<T>()?;', '''
        let matches=slot.as_mut().is_some_and(|e|e.as_any_mut().is::<T>());
        if !k::la_text_line_value(4,&[slot.is_some() as _, matches as _,0],&mut []).unwrap(){return None}
        let table=slot.as_mut()?.as_any_mut().downcast_mut::<T>()?;''').replace(
        'let entry = slot.get_or_insert_with', '''
        let matches=slot.as_mut().is_some_and(|e|e.as_any_mut().is::<T>());
        assert!(k::la_text_line_value(4,&[slot.is_some() as _, matches as _,1],&mut []).unwrap(),"mismatched inline cache table type");
        let entry = slot.get_or_insert_with''').replace(
        'if let Some(table) = self.0.get_mut().take() {','''if k::la_text_line_value(4,&[self.0.get_mut().is_some() as _,0,2],&mut []).unwrap() {
            let table=self.0.get_mut().take().unwrap();''')
    assert text.split("#[cfg(test)]")[-1]==original.split("#[cfg(test)]")[-1]
    path.write_text(text)
    (src/"pack.rs").write_text((HERE/"oracle/pack.rs").read_text().replace("use exact_layout::*;","use crate::*;"))
    with (src/"lib.rs").open("a") as f: f.write("\nmod pack;\n")

def install_shape(src):
    path=src/"shaper.rs"
    text=path.read_text().replace("pub const fn","pub fn")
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
    patch("collector","assert_eq!(text_k::la_text_defaults(0,0,0).unwrap(),0);None")
    patch("poll_text","assert_eq!(text_k::la_text_defaults(3,0,0).unwrap(),0);core::task::Poll::Ready(None)")
    patch("fallback_window_limit","text_k::la_text_defaults(1,0,0).unwrap() as usize")
    patch("fallback_is_edit_local","text_k::la_text_defaults(2,0,0).unwrap()!=0")
    patch("hash","text_k::la_text_defaults(5,self.0.hash,0).unwrap()")
    text=text.replace("h.write_u64(self.0.hash)","h.write_u64(self.hash())")
    patch("push","append(self,ch)")
    patch("from","Self(alloc::rc::Rc::new(ParagraphBytes{hash:digest(text),text:text.into()}))")
    patch("from","Self(alloc::rc::Rc::new(ParagraphBytes{hash:digest(&text),text}))","impl From<String>")
    patch("eq",'''if self.ptr_eq(other){return true}
        let mut bytes=self.as_str().to_owned();bytes.push_str(other);
        call(&[11,index(self.len())],&bytes)[0]==0''')
    patch("eq",'''let mut bytes=self.as_str().to_owned();bytes.push_str(other);
        call(&[11,index(self.len())],&bytes)[0]==0''',"impl PartialEq<&str>")
    patch("fmt",'''let mut dst=vec![0;self.len()*10+2];
        let n=text_k::la_text_call(&[12],self.as_bytes(),&mut [],&mut dst).unwrap();
        assert_ne!(n,0);f.write_str(core::str::from_utf8(&dst[..n as usize]).unwrap())''')
    patch("cmp","compare(self,other)")
    patch("is_valid","call(&encode(5,self),self.paragraph)[0]!=0")
    patch("accepts",'''let mut v=encode(6,self);v.extend([run.font.0,run.font.1]);
        for g in &run.glyphs {v.extend(glyph_words(g));}
        call(&v,self.paragraph)[0]!=0''')
    patch("accepts_font",'''let mut v=encode(6,self);v.extend([run.font.0,run.font.1]);
        call(&v,self.paragraph)[1]!=0''')
    patch("accepts_glyph",'''let mut v=encode(7,self);v.extend([previous.is_some() as _,previous.unwrap_or(0)]);
        v.extend(glyph_words(glyph));call(&v,self.paragraph)[0]!=0''')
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

def integrated():
    work=mirror("text-ffi")
    src=work/"layout/api/src"
    install_lines(src)
    install_shape(src)
    for folder in ["tests","examples"]:
        for ref in (RUST/"layout/api"/folder).rglob("*.rs"):
            assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    flags="\x1f".join(binding())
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
    results={}
    for package in ["exact-layout","exact-text-typeset"]:
        control=suite(RUST,package,{**os.environ,"CARGO_NET_OFFLINE":"true"},"stock")
        adapted=suite(work,package,env,"adapted")
        assert control==adapted
        print(package,adapted,flush=True)
        results[package]=adapted
    # Exercise public bodies that the stock suites do not call.
    flags=rust(work,env)
    run("rustc",*flags,f"-Ldependency={OUT}",HERE/"oracle/check.rs","-o",OUT/"adapted",cwd=RUST,env=env)
    data=run(OUT/"adapted")
    assert data==(HERE/"oracle/vectors.jsonl").read_text()
    results["adapted_vectors"]=len(data.splitlines())
    return results
