from pathlib import Path
import shutil
here = Path(__file__).parent
folder = Path("workspace/engine/core/src/style_ir")
shutil.copyfile(here.parent/"values.rs", folder/"k_values.rs")
wire = folder/"wire.rs"
s = wire.read_text()
wire.write_text((here/"wire.rs").read_text()+"\n"+s[s.index("#[test]"):])

def body(text, signature, code):
    assert text.count(signature)==1,signature
    a = text.index("{",text.index(signature))
    b = text.index("\n    }",a)
    return text[:a+1]+"\n"+code+text[b:]

p = folder.with_suffix(".rs")
s = p.read_text()+"\nmod k_values;\n"
s = body(s,"fn accepts(self, v:",'''        let [tag,a,b,c] = k_values::words(v);
        core_k::core_style_validate_operand(self.0.into(),0,0,tag,a,b,c).unwrap()''')
s = body(s,"fn validate_operand(",'''        let [form,token,tag,a,b,c] = wire::operand_words(operand);
        core_k::core_style_validate_operand(self.0.into(),form,token,tag,a,b,c)
            .unwrap().then_some(()).ok_or(MalformedStyle)''')
s = body(s,"pub fn length(self, basis:",'''        let [tag,a,b,_] = k_values::words(self);
        let x=core_k::core_style_length(tag,a,b,basis).unwrap();
        if x==1<<63 { return Ok(None); }
        wire::result(x).map(|v|Some(v as i32))''')
s = body(s,"pub fn evaluate(self, basis:",'''        StyleValue::Calc(self).length(basis)?.ok_or(MalformedStyle)''')
s = body(s,"pub fn compile(rules:",'''        let src=wire::words(rules)?;
        wire::translate(true, &src, &[], rules.len(),0,0)''')
p.write_text(s)
shutil.copyfile(here/"tokens.rs", folder/"tokens.rs")
(folder/"admitted.rs").write_text("""
use super::*;
pub fn layout_values() -> Vec<(StylePropId, StyleValue)> {
    let n=core_k::core_style_admitted(cfg!(exact_native), &mut []).unwrap() as usize;
    let mut dst=alloc::vec![0u32;n];
    assert_eq!(core_k::core_style_admitted(cfg!(exact_native), &mut dst).unwrap() as usize,n);
    dst.chunks_exact(5).map(|r|(StylePropId(r[0] as u16),k_values::value(r[1..].try_into().unwrap()))).collect()
}
""")
c = folder/"compute.rs"
c.write_text(body(c.read_text(),"pub fn new(scale:",'''        fn resolve(scale: f32, value: StyleValue) -> StyleValue {
            match value {
                StyleValue::Hairline | StyleValue::Factor(_) => {
                    let [t,a,..] = super::k_values::words(value);
                    StyleValue::Factor(core_k::core_style_grid_resolve(scale.to_bits(),t,a).unwrap())
                }
                _ => value,
            }
        }
        core_k::core_style_grid_valid(scale.to_bits()).unwrap().then_some(Self {scale, resolve})'''))
s = body(s,"pub fn painted_border(&self)",'''        core::array::from_fn(|i| f32::from_bits(core_k::core_style_painted_width(
            self.border_style[i].into(), self.border_width[i]).unwrap()))''')
s = body(s,"pub fn border_paint(&self)",'''        let mut paint=BorderPaint::default();
        for (i,w) in self.painted_border().into_iter().enumerate() {
            let mut ink=[0u64;1];
            let role=core_k::core_style_side(i as u32,self.border_style[i].into(),self.border_width[i],
                self.text.presence.into(),self.color,self.dark,&mut ink).unwrap();
            if w!=0. { paint.widths[i]=w.to_bits(); }
            paint.colours[i]=(ink[0] as u32,(ink[0]>>32) as u32);
            paint.roles|=(role as u8)<<i;
        }
        paint''')
p.write_text(s)
shutil.copyfile(here/"compute.rs",folder/"k_compute.rs")
p.write_text(s+"\nmod k_compute;\n")
c.write_text(body(c.read_text(),"pub(crate) fn compute(",'''        super::k_compute::draft(self,state,inline,parent,column,kind,body,work,
            environment,borders.map_or(0, |g|g.scale.to_bits()))'''))
named=folder/"named.rs"
s=named.read_text()
# The fonts group's adapter adds the same link field; add it once when both
# adapters run on one tree.
if "pub(super) k_link: u32," not in s:
    s=s.replace("pub struct Named {","pub struct Named {\n    pub(super) k_link: u32,")
    for name,link in [("BODY_READERS",4),("NAMED_STYLES",5),("LENGTHS_ONLY",6),("WITH_LENGTHS",7)]:
        signature=f"pub const {name}: NamedStyles = &Named {{"
        assert s.count(signature)==1
        s=s.replace(signature,signature+f"\n    k_link: {link},")
named.write_text(s+"\nimpl FontColumn {pub(super) fn k_link(self)->u32{self.1.map_or(0,|v| v.k_link)}}\n")
s=p.read_text()
s=body(s,"pub fn alignment(self, direction:",'''        core_k::core_style_alignment(self.presence.into(),self.alignment.into(),direction as u32).unwrap()''')
s=body(s,"pub fn scene_weight(self, heading:",'''        core_k::core_style_scene_weight(self.weight.into(),self.start.weight.into(),heading).unwrap() as u16''')
p.write_text(s)
