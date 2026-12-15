from pathlib import Path
import os

here=Path(__file__).parent
style=Path("workspace/engine/core/src/style_ir")
for name,start in [("range.rs","pub fn font_size("),("face.rs","impl TextFace {")]:
    p=style/name
    source=p.read_text()
    assert source.count(start)==1
    p.write_text(source[:source.index(start)]+(here/name).read_text())

def body(text,signature,code):
    assert text.count(signature)==1,signature
    a=text.index("{",text.index(signature))
    depth=1
    end=a+1
    while depth:
        depth+=int(text[end]=="{")-int(text[end]=="}")
        end+=1
    return text[:a+1]+"\n"+code+"\n"+text[end-1:]

p=style/"named.rs"
s=body(p.read_text(),"pub fn size(","""    let v=core_k::core_named_size(id.into(),body.points().to_bits()).unwrap();
    (v!=1<<63).then_some(f32::from_bits(v as u32))""")
s=body(s,"pub fn line_height(","""        let v=core_k::core_font_start_line_height(self.leading_kind as u32,self.leading,font.to_bits()).unwrap();
        (v!=1<<63).then_some(f32::from_bits(v as u32))""")
s=s.replace("(valid(id) && cap.is_finite() && cap > 0.)","core_k::core_style_value_named_font(id.into(),cap.to_bits()).unwrap()")
s=body(s,"pub(super) fn length(","""        let link=self.1.map_or(0, |v| if v.lengths.is_empty() {4} else {6});
        match core_k::core_named_length(link,id.into(),body.points().to_bits()).unwrap() {
            v if v==1<<63 => Err(CoreFault::InvalidPlan),
            v => Ok(f32::from_bits(v as u32)),
        }""")
p.write_text(s)
p=style/"typography.rs"
s=body(p.read_text(),"pub fn apply_text_transform(",(here/"transform.rs").read_text())
s=body(s,"pub fn text_box_trim(","        core_k::core_text_box_trim(self.text_box).unwrap()")
s=body(s,"pub fn text_box_edge(","        core_k::core_text_box_edge(self.text_box).unwrap()")
s=body(s,"pub fn white_space(","        core_k::core_white_space(self.typography().whitespace).unwrap()")
s=body(s,"pub fn opacity(","        f32::from_bits(core_k::core_opacity(self.opacity_u8).unwrap())")
p.write_text(s)

# Carry the original link choice through the ABI. Addresses of
# independent promoted Rust constants need not agree.
p=style/"named.rs"
s=p.read_text().replace("pub struct Named {","pub struct Named {\n    pub(super) k_link: u32,")
for name,link in [("BODY_READERS",4),("NAMED_STYLES",5),("LENGTHS_ONLY",6),("WITH_LENGTHS",7)]:
    signature=f"pub const {name}: NamedStyles = &Named {{"
    assert s.count(signature)==1
    s=s.replace(signature,signature+f"\n    k_link: {link},")
s=s.replace("self.1.map_or(0, |v| if v.lengths.is_empty() {4} else {6})","self.1.map_or(0,|v| v.k_link)")
p.write_text(s)
p=style/"literal.rs"
s=p.read_text()
prefix=s[:s.index("/// Clear spellings")]
baked=s[s.index("/// The selected product"):s.index("/// Preserve the point")]
p.write_text(prefix+baked+(here/"literal.rs").read_text())
p=style/"named.rs"
s=body(p.read_text(),"fn start(style:",(here/"start.rs").read_text())
s=body(s,"pub fn from_index(","""        core_k::core_font_column_from_index(column as u64).unwrap().then_some(Self(column as u8, None))""")
s=body(s,"pub(super) fn heading(","        core_k::core_font_column_heading(self.0.into()).unwrap() as u16")
s=body(s,"pub(crate) fn leading_flags(","        core_k::core_leading_flags(self.leading_kind as u32).unwrap()")
s=body(s,"pub(super) fn set_leading(","""
        let (tag, bits) = match v {
            StyleValue::Length(n) => (1,n as u32),
            StyleValue::Points(n) => (17,n),
            StyleValue::Factor(n) => (13,n),
            StyleValue::Auto => (3,0),
            _ => (0,0),
        };
        let r = core_k::core_set_leading(tag,bits).unwrap();
        if r==1<<63 { return Err(MalformedStyle) }
        self.leading_kind=k_kind((r>>32) as u32);
        self.leading=r as u32;
        Ok(())""")
s+="""
fn k_kind(kind:u32) -> LeadingKind {
    [LeadingKind::Fallback,LeadingKind::Shorthand,LeadingKind::Number,
     LeadingKind::Points,LeadingKind::Normal][kind as usize]
}
"""
p.write_text(s)
