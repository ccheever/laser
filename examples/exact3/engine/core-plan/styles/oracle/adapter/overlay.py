"""Replace only production bodies in an independent copy of the Rust pin."""
from pathlib import Path
from .trace import traced
import re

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
    put("styles",traced(bindings))
    put("lib",read("lib")+"\nmod styles;\n")
    build=(rust/rel/"build.rs").read_text()
    (tree/rel/"build.rs").write_text(build.replace("fn main() {",'''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("CP_STYLES_LIB"));
        println!("cargo:rustc-link-lib=static=styles");
        println!("cargo:rerun-if-changed={}/libstyles.a",env!("CP_STYLES_LIB"));'''))
    t=read("theme")
    for name in ("colour","fixed_literal","fixed_scalar","any_token"):
        t=replace(t,"pub fn "+name+"<",f"    token(p,name,crate::styles::ffi::cp_{name})")
    t=replace(t,"pub fn family<","""    let (mut pool,rows)=tokens(p);
    let (families,ends,members)=stacks(p,&mut pool);
    let span=crate::styles::ffi::cp_family(&pool,&rows,name.as_bytes(),&families,&ends,&members).unwrap();
    loan(p,&rows,span)""")
    t=replace(t,"pub(crate) fn font_family_stack(","""    let mut pool=Vec::new();
    let (families,ends,members)=stacks(plan,&mut pool);
    let answer=crate::styles::ffi::cp_styles_stack(text.as_bytes(),&pool,&families,&ends,&members).unwrap();
    (answer!=u32::MAX).then_some(answer as u16)""")
    t=replace(t,"pub(crate) fn skips_table(","    crate::styles::ffi::cp_styles_skips_table(key.as_bytes(),contextual(links)).unwrap()")
    for name,full in [("themed","false"),("themed_full","true")]:
        t=replace(t,"pub fn "+name+"(",f"    themed_input(p,field,v,{full})")
    put("theme",t+"\n"+(here/"theme.rs").read_text())
    t=replace(read("computed"),"pub fn math_px(",'''    let bits = crate::styles::ffi::cp_math_px(value.as_str()?.as_bytes(),prefix.as_bytes(),suffix.as_bytes(),subtract).unwrap();
    (bits!=0x7ff8000000000000).then(||bits.to_le_bytes())''')
    t=replace(t,"pub fn open_style_supported(","    crate::styles::ffi::cp_open_style_supported(u32::from(p.0)).unwrap()")
    t=replace(t,"pub(crate) fn parse_translate_parts_open(","""    let mut bits=[0;5];
    if !crate::styles::ffi::cp_styles_translate_parts(text.as_bytes(),&mut bits).unwrap() {return None}
    let [x,y,p,q,z]=bits.map(f32::from_bits);
    Some(([x,y],[p,q],z))""")
    t=replace(t,"pub(super) fn declared_solvers<","""    let mut words = Vec::new();
    let known = each_display::<SELECT>(p, |word| {
        words.push(crate::styles::ffi::cp_styles_display_word(word.as_bytes()).unwrap());
    });
    if known.is_none() {words.push(3);}
    let table=p.nodes.iter().any(|n| crate::sites::table_part(p,&n).is_some());
    let flags=crate::styles::ffi::cp_solvers(&words,table,false).unwrap();
    (flags&1!=0,flags&2!=0)""")
    i=t.index("        match value {",t.index("    pub(crate) fn missing_environment("))
    t=t[:i]+"""        match crate::styles::ffi::cp_styles_environment(
            matches!(value, StyleValue::Inset(_)),matches!(value,StyleValue::Math(_)),
            prop.font_math(),self.insets.is_some(),self.font_math.is_some()).unwrap() {
            0 => None,
            1 => Some("style.inset-unlinked"),
            2 => Some("style.font-calculation-unlinked"),
            _ => unreachable!(),
        }"""+t[t.index("\n    }",i):]
    i=t.index("        (if paint { self.paint?.bind }")
    t=t[:i]+"""        let binding=b.expr.offset;
        let kind=if paint {2} else {1};
        let request=crate::styles::ffi::cp_styles_prepare_request(binding,kind).unwrap();
        let bind=match request {
            1=>self.bind, 2=>self.paint.and_then(|unit|unit.bind), _=>unreachable!()
        };
        let loan=bind.and_then(|f|f(p,b,self.parse));
        let status=crate::styles::ffi::cp_bind_selected_style(binding,kind,true,false,true,loan.is_some()).unwrap();
        match status {
            3=>Some(Box::new(PreparedStyle{binding,kind,status,loan:loan.unwrap()})),
            9=>None,
            _=>unreachable!()
        }"""+t[t.index("\n    }",i):]
    put("computed",t+(here/"bound.rs").read_text())
    put("field",read("field").split("/// Publish")[0]+(here/"field.rs").read_text())
    t=replace(read("translate"),"fn href(","    crate::styles::ffi::cp_styles_href(s.as_bytes(),cfg!(exact_native)).unwrap()")
    t=t.replace("    vm::LayoutProgram,","")
    t=t.replace("    let mut program = LayoutProgram::new(space);","""    let mut pool=Vec::new();
    let mut encoded=Vec::new();
    let mut kinds=Vec::new();
    let mut descriptors=Vec::new();""")
    i=t.index("        program\n            .push(kind")
    t=t[:i]+(here/"scene.rs").read_text()+t[t.index("\n}",i):]
    put("translate",replace(t,"pub(super) fn schedule(",(here/"schedule.rs").read_text()))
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
    i=t.index("        let next = self.overrides();")
    t=t[:i]+(here/"pane.rs").read_text()+t[t.index("\n    }",i):]
    put("state/splits",t)
    t=read("state/root_font")
    t=replace(t,"pub(super) fn readers<","""    let named=links.styles.and_then(|unit|unit.named);
    match crate::styles::ffi::cp_styles_readers(links.styles.is_some(),named.is_some(),
        SELECT & crate::ROOT_FONT!=0,crate::sets_root_font(used)).unwrap() {
        0=>None, 1=>named, 2=>Some(exact_core::style_ir::named::BODY_READERS), _=>unreachable!()
    }""")
    i=t.index("    fn parse(value:")
    j=t.index("\n}",i)
    t=t[:i]+"""    fn resolve(self,host:BodyFont) -> Result<BodyFont, CoreFault> {
        let (tag,payload)=match self {
            Self::Host=>(0,0),
            Self::Fixed(b)=>(1,b.points().to_bits() as u64),
            Self::Share(n)=>(2,n.to_bits()),
        };
        match crate::styles::ffi::cp_styles_effective(tag,payload,host.points().to_bits()).unwrap() {
            0x100000000=>Err(CoreFault::InvalidPlan),
            0x200000000=>Err(CoreFault::LayoutRefused(exact_core::layout_seam::LayoutRefusalKey::FontRange)),
            bits=>Ok(BodyFont::from_points(f32::from_bits(bits as u32)).unwrap()),
        }
    }"""+t[j:]
    i=t.index("        let roots = order")
    j=t.index("        Self {",i)
    t=t[:i]+"""        let parents=plan.nodes.iter().map(|n|n.parent.map_or(u32::MAX,|p|p.0)).collect::<Vec<_>>();
        let ids=order.iter().map(|id|id.0).collect::<Vec<_>>();
        let mut roots=vec![0;ids.len()];
        let len=crate::styles::ffi::cp_styles_font_new(&ids,&parents,&mut roots).unwrap();
        assert!(len<=roots.len() as u64);
        roots.truncate(len as usize);
        let roots=roots.into_iter().map(SlotId::initial).collect();
"""+t[j:]
    i=t.index("        let mut next = None;")
    j=t.index("\n    }",i)
    t=t[:i]+(here/"font.rs").read_text()+t[j:]
    put("state/root_font",t)
    assert (src/"state/columns.rs").read_text().split("#[cfg(test)]",1)[1]==tests
    names=set()
    for path in ["theme","translate","computed","field","state/columns","state/root_font","state/splits"]:
        names.update(re.findall(r'ffi::(cp_\w+)',(src/(path+".rs")).read_text()))
    assert names and all(f"pub fn {name}(" in bindings for name in names)
    return sorted(names)
