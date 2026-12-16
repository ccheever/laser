"""Instrument the generated bindings after native status validation."""
import re
from run import run,scratch

hook="""
type Pick=extern "C" fn(u32,u64,u64)->u64;
static ARMED:std::sync::OnceLock<(u32,u64,Pick)>=std::sync::OnceLock::new();
pub fn arm(id:u32,rust:u64,selector:Pick) { assert!(ARMED.set((id,rust,selector)).is_ok()); }
fn challenge_word(id:u32,word:u64)->u64 {
    if let Some(&(target,rust,selector))=ARMED.get() {
        static DONE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
        if id==target && !DONE.swap(true,std::sync::atomic::Ordering::Relaxed) {
            assert_eq!(word,rust,"reference for {id}");
            let selected=selector(id,word^1,rust);
            eprintln!("word {id} {word} {rust} {selected}");
            return selected;
        }
    }
    word
}
"""
def build(names):
    dest=scratch/"selectors"
    dest.mkdir(exist_ok=True)
    fields={"TeSelectionHyphen":("end","u32"),"TeSelectionExtension":("present","u32"),
            "TeSelectionWidth":("raw","i32"),"TeSelectionBand":("width","f64"),
            "TeSelectionRefit":("index","u32"),"TeSettings":("tab_size_bits","u64"),
            "LuResult":("raw","i32"),"TeSelectionSeek":("index","u32")}
    wired=set()
    flags=f"-L native={scratch} -L dependency={dest}"
    for crate,lib,source,prefix in (("engine_k","engine","native/engine.rs",""),
            ("te_selection","te_selection","te_selection/te_selection.rs","te_selection_"),
            ("te_payload","te_payload","te_payload/te_payload.rs","te_payload_")):
        code=(scratch/source).read_text()
        for m in list(re.finditer(r'(?m)^( *)pub fn (?:r#)?(\w+)\([^\n]+ -> Result<(\w+), [^\n]+\{\n',code))[::-1]:
            key=prefix+m[2]
            if key not in names: continue
            i=names.index(key)+1
            wired.add(key)
            stop=code.index("\n"+m[1]+"}",m.end())
            start=code.rindex("\n",m.end(),stop)+1
            expr=code[start:stop].strip()
            ty=m[3]
            if prefix:
                assert expr.startswith(("Ok(","match pair")),expr
                expr=expr.replace("Ok(pair as u32)","Ok::<_,Error>(pair as u32)")
            else:
                assert expr=="Ok(out_ret)",(expr,key)
                expr="Ok::<_,LaserError>(out_ret)"
            field,t=fields.get(ty,("",ty))
            value="result"+("."+field if field else "")
            encode=value+".to_bits()" if t=="f64" else value+" as u64"
            decode={"bool":"selected!=0","f64":"f64::from_bits(selected)"}.get(t,"selected as "+t)
            code=code[:start]+f"""
        let mut result=({expr})?;
        let selected=crate::challenge_word({i},{encode});
        {value}={decode};
        Ok(result)"""+code[stop:]
        (dest/(crate+".rs")).write_text(code+hook)
        path=dest/("lib"+crate+".rlib")
        run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name",crate,"-L","native=.",
            "-l","static="+lib,dest/(crate+".rs"),"-o",path)
        flags+=f" --extern {crate}={path}"
    assert wired==set(names),set(names)-wired
    return flags,dest
