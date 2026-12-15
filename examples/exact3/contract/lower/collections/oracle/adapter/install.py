from pathlib import Path
adapter=Path(__file__).resolve().parent

def install(lower):
    f=lower/'collection.rs'
    s=f.read_text()
    def cut(start,end,body):
        nonlocal s
        i=s.index(start)
        j=s.index(end,i) if end else len(s)
        s=s[:i]+body+'\n'+s[j:]
    cut('fn is_virtual_list','impl Lowerer', (adapter/'flow.rs').read_text())
    cut('        let key = |t: &Ty|','        if !keys', '''        let item=list_kind(&ty);
        let keys=k::cl_bind_keep_mounted(item!=0,item).unwrap();''')
    cut('        // Reorder is','        let mut own = attrs.to_vec();',(adapter/'check.inc').read_text())
    cut('    /// `reorderdrop`','    // Component uses','')
    cut('    // Component uses','    /// Main-axis padding',(adapter/'nested.inc').read_text())
    cut('fn point_margin','fn window_margin',(adapter/'theme.rs').read_text())
    cut('        let (ends, sides) =', '    fn inset_value', '''        for a in attrs {
            let mask=k::cl_col_inset(a.name.as_bytes(),row).unwrap();
            if mask==0 {continue}
            let four=super::shorthands::sides(&a.name,&a.value)?;
            let order=k::cl_col_inset_order(mask,four.is_some()).unwrap();
            if order==0 {
                self.inset_value(a,&a.value,scope)?;
            } else {
                let four=four.unwrap();
                for side in [order&255,order>>8] {
                    self.inset_value(a,&four[side as usize-1],scope)?;
                }
            }
        }
        Ok(())
    }''')
    cut('        for a in attrs {\n            let allowed =',None,'''        let result=k::cl_col_flow(&words(attrs),container,horizontal).unwrap();
        if result==0{return Ok(())}
        let a=&attrs[(result>>32) as usize];
        if result as u32==15{
            return err("lower-collection-flow","a windowed row's root would stick only inside its own row: make a section one row, and its header `position: sticky` inside it",a.span);
        }
        err("lower-collection-flow",format!("`{}` is not supported on this virtual collection flow root; absolute/overlapping rows and alternate container layouts are not windowed",a.name),a.span)
    }
}''')
    cut('        if points < 0.0 {','    };\n    if let StyleValue::Number', '''        match k::cl_col_margin(0,points.to_bits()).unwrap(){
            0=>Ok(WindowMargin::Points(points as f32)),
            1=>Err("is negative"),
            2=>Err("is outside the range of layout lengths"),
            _=>unreachable!()
        }''')
    cut('                if sides.has(id)', '                let val_span', '''                let side=match id{
                    StyleId::MarginTop=>0,StyleId::MarginRight=>1,StyleId::MarginBottom=>2,StyleId::MarginLeft=>3,_=>unreachable!()
                };
                let claim=k::cl_col_margin_claim(a.name.as_bytes(),side,sides).unwrap();
                sides=claim&15;
                if claim&16==0{continue}''')
    s=s.replace('let mut sides = StyleMask::EMPTY;', 'let mut sides=0u32;').replace('StyleId, StyleMask, StyleProps','StyleId, StyleProps')
    cut('        let [Node::Each {','        // An unknown class', (adapter/'template.inc').read_text())
    cut('        match value {\n            Expr::Str(s, _) if s.contains', '    fn collection_flow', (adapter/'inset.inc').read_text())
    s=s.replace('let mut varies = false;', 'let mut modes=[0u32;3];')
    s=s.replace('let mut first = None;', 'let mut first=true;')
    s=s.replace('varies |= *first.get_or_insert(length) != length;', """
                let bits=match length{WindowMargin::Points(n)=>n.to_bits(),WindowMargin::Hairline=>0};
                k::cl_col_mode(&mut modes,first,matches!(length,WindowMargin::Hairline),bits).unwrap();
                first=false;
    """).replace('if varies {', 'if modes[2]!=0 {')
    f.write_text(s)
