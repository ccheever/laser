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
a=s.index("fn value<'a>")
s=s[:a]+(here/"plan.rs").read_text()+s[s.index("/// Name the unresolved",a):]
s=s.replace("children: &'a BTreeMap<u32, Vec<u32>>", "children: &'a Children")
a=s.index("    let mut children:")
s=s[:a]+"    let (children,roots)=Children::index(plan);\n"+s[s.index("    let mut regions",a):]
a=s.index("    for i in 0..plan.nodes.len() as u32")
s=s[:a]+"    for i in roots {\n"+s[s.index("        let mut l = Lowering",a):]
s=s.replace("for child in self.children.get(&site).cloned().unwrap_or_default()", "for &child in self.children.at(site)")
s=s.replace("rows: BTreeMap<(u32, u8), u16>", "rows: Vec<u32>").replace("rows: BTreeMap::new()", "rows: vec![0;3*plan.nodes.len()]")
a=s.index("        if let Some(&i) = self.rows.get")
b=s.index("    fn color(",a)
s=s[:a]+"""        let result=ffi::vector_dynamic_row(site,what as u32,u32::try_from(self.record.rows.len()).expect("row count exceeds u32"),self.row_limit_refused,&mut self.rows).unwrap();
        match result >> 16 {
            0 => Paint::Row(u16::try_from(result & 65535).unwrap()),
            1 => { self.record.rows.push(Row{site,what}); Paint::Row(u16::try_from(result & 65535).unwrap()) }
            2 => {
                self.row_limit_refused=true;
                self.refuse(site, "svg has more than 65535 dynamic paint rows", "Reduce state-bound fill, stroke or color bindings to at most 65,535");
                Paint::None
            }
            3 => Paint::None,
            _ => unreachable!()
        }
    }

"""+s[b:]
p.write_text(s)

a=s.index("            let reason = match (r.kind,")
b=s.index("            regions.entry(",a)
s=s[:a]+"""            let key = match value(plan, r.key) { Value::Str(s) => Some(s), _ => None };
            let bytes = key.unwrap_or_default().as_bytes();
            let mut detail = None::<String>;
            let reason = loop {
                let arg = detail.as_deref().unwrap_or_default().as_bytes();
                let mut out = vec![0; bytes.len() + arg.len() + 32];
                let n = ffi::vector_region_reason(r.kind as u32, key.is_some(), bytes, detail.is_some(), arg, &mut out).unwrap();
                if n == u32::MAX {
                    assert!(detail.is_none());
                    detail = Some(operand(plan, r.subject));
                    continue;
                }
                assert!(n > 0);
                out.truncate((n-1) as usize);
                break String::from_utf8(out).unwrap();
            };
"""+s[b:]
p.write_text(s)
