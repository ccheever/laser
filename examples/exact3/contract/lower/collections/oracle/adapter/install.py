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
    cut('                        if inner {','                        // Resolve','')
    cut('                        let resolved_bound','                        self.check_nested(children, true)', '''                        match k::cl_col_nested(&words(&expanded),inner).unwrap(){
                            0=>{},
                            1=>return err("lower-collection-depth","virtualized lists nest one level deep: this list is inside a virtualized list that is itself in a virtualized list's row",opt.span),
                            2=>return err("lower-collection-reorder","reordering is not built for a virtualized list in another's row (LLP 1070 §4.7)",literal(attrs,"reorderdrop").unwrap().span),
                            3=>return err("lower-collection-unbounded","a virtualized list in a virtualized list's row needs a literal `height` or `max-height`: the row's height is its content's, so `flex` bounds nothing there",*span),
                            _=>unreachable!()
                        }''')
    cut('        let main_axis =','        for a in attrs.iter().filter(|a| main_axis', '''        let main_axis=|name:&str|k::cl_col_inset(name.as_bytes(),row).unwrap()!=0;''')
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
