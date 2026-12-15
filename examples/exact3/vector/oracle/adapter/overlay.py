from pathlib import Path
here=Path(__file__).parent
p=Path("vector/src/record.rs")
s=p.read_text()
plans=(here.parent/"plans.rs").read_text()
errors=(here.parent/"fixture.rs").read_text()
p.write_text(s[:s.index("const KAPPA")]+s[s.index("/// Runtime ceilings"):s.index("/// Conservative upper")]+
             errors[errors.index("const ERRORS"):]+
             plans[plans.index("fn segments("):plans.index("fn record(")]+
             "fn node_words(r: &Record) -> Vec<u32> { let mut t=Vec::new();\n"+
             plans[plans.index("    for n in &r.nodes"):plans.index("    for row in &r.rows")]+
             "    t\n}\n"+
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

# One K index for bindings, diagnostic runs and geometry attributes.
s=s.replace("use std::collections::BTreeMap;", "")
s=s[:s.index("/// Every binding of a node,")]+(here/"table.rs").read_text()+s[s.index("/// The inherited paint state"):]
s=s.replace("regions: &'a BTreeMap<u32, Vec<String>>", "regions: &'a Strings")
s=s.replace("let mut regions = BTreeMap::new();","let mut regions = Strings::default();")
s=s.replace("regions.entry(p.0).or_insert_with(Vec::new).push(reason);", "regions.insert(p.0,reason);")
s=s.replace("let (mut out, mut refusals)", "regions.table.index(false);\n    let (mut out, mut refusals)")
s=s.replace("self.regions.get(&site).cloned().unwrap_or_default()", "self.regions.reasons(site)")
a=s.index("        let binding = self")
s=s[:a]+"""        let b=bindings(self.plan,site);
        let table=match kind { BindingKind::Prop=>b.props, BindingKind::Style=>b.styles };
        let binding=table.at(id.into()).next().map(|entry|exact_plan::BindingsId(entry.source));
"""+s[s.index("        self.refusals.push",a):]
for field in ("props","styles"):
    s=s.replace(f"for (&id, &v) in &b.{field} {{",f"for (id,v) in b.{field}.iter(self.plan) {{")
s=s.replace("b.props.get(&(PropId::AccessibilityElementsHidden as u16))","b.props.at(PropId::AccessibilityElementsHidden as u32).next().map(|r|unpack(self.plan,r))")
a=s.index("        if b.styles.contains_key")
s=s[:a]+s[s.index("        for what in self.regions",a):]
s=s.replace("let get = |s: StyleId| b.styles.get(&(s as u16)).copied();","let plan=self.plan; let get = |s: StyleId| b.styles.at(s as u32).next().map(|r|unpack(plan,r));")
s=s.replace("BTreeMap<PropId, String>", "Strings").replace("BTreeMap<StyleId, f32>", "Table")
s=s.replace("let mut text = BTreeMap::new();", "let mut text = Strings::default();")
s=s.replace("text.insert(p, n.to_string());", "text.insert(p as u32, number_text(n));")
s=s.replace("text.insert(p, s.to_string());", "text.insert(p as u32, s.to_owned());")
s=s.replace("let mut lengths = BTreeMap::new();", "text.table.index(true); let mut lengths = Table::default();")
s=s.replace("lengths.insert(g, n);","lengths.data.push(ffi::vector_Entry{key:g as u32,source:0,tag:1,payload:n.to_bits().into()});")
s=s.replace("let len = |id| lengths.get(&id).map(|x| x.to_bits()).unwrap_or(u32::MAX);","let len = |id: StyleId| lengths.at(id as u32).next().map(|x| x.payload as u32).unwrap_or(u32::MAX);")
a=s.index("        let mut lengths = Table::default();" if "        let mut lengths = Table::default();" in s else "let mut lengths = Table::default();")
b=s.rindex("\n",a,s.index("self.geometry(",a))
s=s[:b]+"\n        lengths.index(true);"+s[b:]
assert "BTreeMap" not in s
p.write_text(s)

s=s.replace('let Some(index) = u16::try_from(self.record.nodes.len()).ok().filter(|&i| i < u16::MAX) else {','let count=self.record.nodes.len(); if let Some(msg)=limit(0,count,"") {')
s=s.replace('format!("svg has more than {} nodes", u16::MAX)','msg')
s=s.replace('self.record.nodes.push(Node {','let index=count as u16; self.record.nodes.push(Node {')
a=s.index('                    Value::Str(s) if !s.trim().is_empty() &&')
s=s[:a]+"""                    Value::Str(s) if !s.trim().is_empty() => {
                        if let Some(msg)=limit(1,s.len(),"") {
                            self.refuse(site,msg,"Shorten the svg aria-label to at most 65,535 UTF-8 bytes");
                        } else { self.record.label=Some(s.into()); }
                    }
"""+s[s.index('                    Value::Str(_) => {}',a):]
a=s.index('                    Some(path) if path.len() >')
s=s[:a]+"""                    Some(path) => {
                        if let Some(msg)=limit(2,path.len(),"path") {
                            self.refuse(site,msg,"Simplify or split the path to at most 65,535 segments");
                            None
                        } else { Some(Geometry::Path(path)) }
                    }
"""+s[s.index('                    None if d.trim()',a):]
a=s.index("                if segs.len() > u16::MAX")
s=s[:a]+"""                if let Some(msg)=limit(2,segs.len(),ty.svg_tag().unwrap_or("polyline")) {
                    self.refuse(site,msg,
"""+s[s.index('                        "Simplify or split the shape',a):]
s+="""
fn limit(kind:u32,n:usize,tag:&str)->Option<String> {
    let mut buf=[0;96];
    let size=ffi::vector_lower_limit(kind,n.try_into().unwrap(),tag.as_bytes(),&mut buf).unwrap();
    (size!=0).then(||String::from_utf8(buf[..size as usize].to_vec()).unwrap())
}
"""
p.write_text(s)
