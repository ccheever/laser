from pathlib import Path
here=Path(__file__).parent
p=Path("vector/src/record.rs")
s=p.read_text()
plans=(here.parent/"plans.rs").read_text()
errors=(here.parent/"fixture.rs").read_text()
p.write_text(s[:s.index("const KAPPA")]+s[s.index("/// Runtime ceilings"):s.index("/// Conservative upper")]+
             errors[errors.index("const ERRORS"):]+
             plans[plans.index("fn segments("):plans.index("fn measure(")].replace("fn record(","pub(crate) fn record(")+
             (here/"record.rs").read_text())
p=p.with_name("lib.rs")
s=p.read_text()
p.write_text(s[:s.index("pub fn bake(")]+(here/"bake.rs").read_text())
p=p.with_name("lower.rs")
s=p.read_text()
s=s[:s.index("fn view_box(")]+(here/"lower.rs").read_text()+s[s.index("fn num("):]
p.write_text(s[:s.index("/// A length in user units:")]+s[s.index("fn prop_name("):])
s=p.read_text()
s=s[:s.index("/// The paths of a one-colour icon")]+s[s.index("fn seg(s: &KSeg)"):]
s=s.replace("match svg::parse_d_whole(&d) {","let (parsed,good)=path_data(&d); match parsed {")
s=s.replace("path.0.len()", "path.len()").replace("path.0.iter().map(seg).collect()", "path")
s=s.replace("let good = svg::parse_d(&d).0.len();","")
p.write_text(s)
a=s.index("match TransformList::parse(t)")
b=s.index("_ => self.refuse(",a)
s=s[:a]+"match transform_words(t) { Some(m) => transform=m,\n"+s[b:]
a=s.index("        let len = |s: StyleId|")
s=s[:a]+s[s.index("        match ty {",a):]
a=s.index("            NodeType::SvgPolyline | NodeType::SvgPolygon =>")
b=s.index("                if segs.len() >",a)
c=s.index("                Some(Geometry::Path(segs.iter()",b)
end=s.index("            _ => None,",c)
s=s[:a]+"""            _ => {
                let g=shape(ty,text,lengths)?;
                if let Geometry::Path(segs)=&g {
"""+s[b:c]+"""
                }
                Some(g)
            }
"""+s[s.index("        }",end):]
s=s[:s.index("fn seg(s: &KSeg)")]+s[s.index("use port_vector::ffi;"):]
s=s.replace("Seg as KSeg, ","").replace("    TransformList,","")
p.write_text(s)
