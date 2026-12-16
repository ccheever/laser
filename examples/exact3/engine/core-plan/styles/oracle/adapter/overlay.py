"""Replace only production bodies in an independent copy of the Rust pin."""
from pathlib import Path
import shutil

here=Path(__file__).parent


def replace(s,signature,body):
    assert s.count(signature)==1, signature
    i=s.index(signature)
    start=s.index("{",i)
    end=s.index("\n}",start)
    return s[:start]+"{\n"+body+s[end:]


def write(tree,rust,abi):
    rel=Path("engine/core-plan")
    src=tree/rel/"src"
    original=rust/rel/"src"
    def read(name): return (original/(name+".rs")).read_text()
    def put(name,body): (src/(name+".rs")).write_text(body)
    bindings=(abi/"styles.rs").read_text()
    put("styles",bindings)
    put("lib",read("lib")+"\nmod styles;\n")
    build=(rust/rel/"build.rs").read_text()
    (tree/rel/"build.rs").write_text(build.replace("fn main() {",'''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("CP_STYLES_LIB"));
        println!("cargo:rustc-link-lib=static=styles");
        println!("cargo:rerun-if-changed={}/libstyles.a",env!("CP_STYLES_LIB"));'''))
    t=read("theme")
    for name in ("colour","fixed_literal","fixed_scalar","any_token"):
        t=replace(t,"pub fn "+name+"<",f"    token(p,name,crate::styles::ffi::cp_{name})")
    put("theme",t+"\n"+(here/"theme.rs").read_text())
    t=replace(read("computed"),"pub fn math_px(",'''    let bits = crate::styles::ffi::cp_math_px(value.as_str()?.as_bytes(),prefix.as_bytes(),suffix.as_bytes(),subtract).unwrap();
    (bits!=0x7ff8000000000000).then(||bits.to_le_bytes())''')
    put("computed",t)
    t=replace(read("field"),"fn valid_level(","    crate::styles::ffi::cp_field_valid_level(n).unwrap()")
    t=replace(t,"fn whole(","    matches!(value, Value::Number(n) if crate::styles::ffi::cp_styles_whole(*n).unwrap())")
    put("field",t)
    t=replace(read("translate"),"fn href(","    crate::styles::ffi::cp_styles_href(s.as_bytes(),cfg!(exact_native)).unwrap()")
    put("translate",t)
    t=read("state/columns")
    before,tests=t.split("#[cfg(test)]",1)
    start=before.index("        if let Some(state)")
    before=before[:start]+'''        let state=self.state.as_mut();
        let mut column=[u32::MAX];
        if crate::styles::ffi::cp_session_relink_columns(state.is_some(),0,&mut column).unwrap() {
            state.unwrap().columns=Some(Box::leak(Box::new([link][column[0] as usize])));
        }
    }
}

'''
    put("state/columns",before+"#[cfg(test)]"+tests)
    t=read("state/splits")
    i=t.index("    plan.str(route.detents)")
    t=t[:i]+'''    crate::styles::ffi::cp_styles_fit_content(plan.str(route.detents).as_bytes()).unwrap()'''+t[t.index("\n}",i):]
    t=t.replace("i32::try_from(w.saturating_mul(64)).unwrap_or(i32::MAX)","crate::styles::ffi::cp_styles_column_units(w).unwrap()")
    t=t.replace("i32::try_from(r.width_px.saturating_mul(64)).unwrap_or(i32::MAX)","crate::styles::ffi::cp_styles_column_units(r.width_px).unwrap()")
    i=t.index("                if consumed {")
    j=t.index("            id = layout.parent?",i)
    t=t[:i]+'''                let gaps=[y,i64::from(owner.size.width)-x-width,i64::from(owner.size.height)-y-height,x];
                let mut result=[0;9];
                assert!(crate::styles::ffi::cp_session_port_observation(&gaps,&owner.band,owner.cover,consumed,&mut result).unwrap());
                return Some((core::array::from_fn(|i| result[i] as i32),
                    core::array::from_fn(|i| result[i+4] as i32), result[8],
                    if consumed { None } else { owner.keyboard }));
            }
'''+t[j:]
    put("state/splits",t)
    t=read("state/root_font")
    i=t.index("    let size = match args.as_slice()")
    j=t.index("                let mut shown",i)
    t=t[:i]+'''    let mut pending=[0;3];
            let mut decision=0;
            if let [v]=args.as_slice() {
                decision=crate::styles::ffi::cp_styles_stage(v.as_number().is_some(),
                    v.as_number().unwrap_or(0.).to_bits(),v.as_str().unwrap_or("").as_bytes(),
                    self.host.points().to_bits(),self.forward,&mut pending).unwrap();
            }
            if decision!=0 {
                let body=BodyFont::from_points(f32::from_bits(pending[2] as u32)).unwrap();
                next=Some((match pending[0] {
                    0=>Size::Host, 1=>Size::Fixed(body), 2=>Size::Share(f64::from_bits(pending[1])),
                    _=>unreachable!()
                },body));
                decision==2
            } else {
'''+t[j:]
    t=t[:t.index("    fn parse(value:")] + t[t.index("    fn resolve(self"):]
    put("state/root_font",t)
    assert (src/"state/columns.rs").read_text().split("#[cfg(test)]",1)[1]==tests
