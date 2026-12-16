"""Install only in the temporary integrated workspace."""
from pathlib import Path
here=Path(__file__).parent
def body(text,name,content,indent=''):
    start=text.index('fn '+name)
    i=text.index('{',start)+1
    j=text.index('\n'+indent+'}',i)
    return text[:i]+'\n'+indent+'    '+content+text[j:]

def apply(dest):
    src=dest/'kernel/style/src'
    home=src/'style'
    with (src/'lib.rs').open('a') as f:f.write('\nmod ln;\n')
    (src/'ln.rs').write_text((here/'bridge.inc').read_text().replace('exact_kernel_style::','crate::')+'\n'+(here/'map.inc').read_text())
    p=home/'metrics.rs'
    s=p.read_text().replace('length_in, named, number_in, value, Column','Column')
    s=body(s,'column()', '''let i=laser_style::ks_len_column(COLUMN.load(Ordering::Acquire) as u32,roles::column()==roles::Column::Neutral).unwrap();
    crate::ln::COLS[i as usize]''')
    s=body(s,'as_written(', 'crate::ln::written(id,value)')
    s=body(s,'set_column(', 'COLUMN.store(laser_style::ks_len_column(column as u32,false).unwrap() as u8,Ordering::Release);')
    s=body(s,'text(', '''let index=laser_style::ks_len_named(text.as_bytes()).unwrap();
    let col=column();
    let code=laser_style::ks_len_select(index,col as u32,u32::MAX,false,&mut [0.]).unwrap();
    (code==2).then(||borrowed(&crate::METRICS[index as usize],col))''')
    s=body(s,'of(', 'if let StyleValue::Text(s)=value {selected(id,s)} else {None}')
    p.write_text(s+'\n'+(here/'metrics.inc').read_text())
    p=home/'theme/typeface.rs'
    s=p.read_text()
    for name,forward in [
        ('part(', 'crate::ln::project(5,id,value)'),
        ('entry(', 'crate::ln::entry(kind as u32,value,stack)'),
        ('parts(', 'crate::ln::parts(text)'),
        ('admits_type(', 'laser_style::ks_len_admits(5,id.bit()).unwrap()'),
        ('family(','''let v=laser_style::ks_len_family(value.as_bytes()).unwrap();
    (v!=u32::MAX).then_some(super::super::StyleValue::Number(v as f64))'''),
        ('family_members(','crate::ln::members(text)'),
        ('family_key_of(', 'crate::ln::output(|b|laser_style::ks_len_family_key(text.as_bytes(),b).unwrap())'),
        ('family_key<', 'members.into_iter().enumerate().map(|(i,(f,s))|crate::ln::key(f,i!=0,s)).collect()')
    ]:s=body(s,name,forward)
    p.write_text(s)
    p=home/'scale.rs'
    s=p.read_text()
    for name,forward in [
        ('names()', '(0..laser_style::ks_len_names().unwrap()).map(|i| SCALE[i as usize].name)'),
        ('of(', 'crate::ln::scale_value(name,column)'),
        ('text(', 'crate::ln::scale_text(name,super::metrics::column())'),
        ('evaluate(', 'crate::ln::evaluate(expr,column,super::env::linked(),false).map(|v|v.0)'),
        ('source(', 'crate::ln::source(cell)'),
        ('fold(', 'crate::ln::folded(text,super::env::linked())'),
        ('row(', 'SCALE.get(laser_style::ks_len_row(name.as_bytes()).unwrap() as usize)'),
        ('cell(','''match laser_style::ks_len_cell(column as u32).unwrap(){
        1=>row.ios,2=>row.macos,3=>row.neutral,4=>row.material,5=>row.terminal,_=>unreachable!()
    }'''),
        ('css(','''let (t,n)=match value{ScaleValue::Px(v)=>(0,v),ScaleValue::Cells(v)=>(1,v),ScaleValue::Full=>(2,0.)};
    crate::ln::output(|b|laser_style::ks_len_css(t,n,b).unwrap())'''),
        ('named_in(', 'crate::ln::names(expr)'),
        ('substitute(', 'Some(crate::ln::output(|b|laser_style::ks_len_substitute(expr.as_bytes(),column as u32,b).unwrap()))'),
        ('substitute_with(', 'crate::ln::rewrite(expr,false,base)'),
        ('is_length_item(', 'laser_style::ks_len_item(item.as_bytes(),false).unwrap()'),
        ('fold_lengths(', 'crate::ln::fold(text,super::env::linked(),base)'),
        ('column_for(','''let i=laser_style::ks_len_target(target.as_bytes()).unwrap();
    i.checked_sub(1).map(|i|COLUMNS[i as usize].0)''')
    ]:s=body(s,name,forward)
    p.write_text(s)
    p=home/'theme.rs'
    s=body(p.read_text(),'of(code:', '''use Kind::*;
        [Color,Length,Number,BoxShadow,TextShadow,Type,Family].get(laser_style::ks_len_kind(code as u32).unwrap() as usize).copied()''','    ')
    s=body(s,'name_bit(', 'laser_style::ks_len_bit(name.as_bytes()).unwrap()')
    s=body(s,'math_with(', 'crate::ln::rewrite(text,true,token)')
    s=body(s,'measured(', '''let super::StyleValue::Text(text)=value else{return None};
    let (kind,word)=measure(text,|kind,varies|laser_style::ks_len_takes(kind as u32,id.bit(),varies,id.inherited()).unwrap())?;
    crate::ln::project(kind as u32,id,&word)''')
    s=body(s,'admits(', 'laser_style::ks_len_admits(kind as u32,id.bit()).unwrap()')
    s=s.replace('RefCell<Option<Table>>','RefCell<Option<Arc<Bound>>>')
    s=s.replace('previous: Option<Table>', 'previous: Option<Arc<Bound>>')
    s=s.replace('previous: Option<Arc<Bound>>,','previous: Option<Arc<Bound>>,\n    context:[u64;3], guard:[u64;4],')
    s=body(s,'bind(','''let table=Bound::new(table);
    ENTRIES.with(|e|{
        let mut guard=[0;4];
        let mut context=[if e.borrow().is_some(){0}else{u32::MAX as u64},0,0];
        assert!(laser_style::ks_len_scope(0,1,&mut context,&mut guard).unwrap());
        assert_eq!(context[0],1);
        ThemeScope {previous:e.replace(Some(table)),context,guard,thread:std::marker::PhantomData}
    })''')
    s=body(s,'drop(','''assert!(laser_style::ks_len_scope(0,u32::MAX,&mut self.context,&mut self.guard).unwrap());
        let next=match self.context[0] {0=>self.previous.take(),v if v==u32::MAX as u64=>None,_=>unreachable!()};
        ENTRIES.with(|e|{e.replace(next);});''','    ')
    a=s.index('    static NAMED:')
    b=s.index('\n}',a)
    s=s[:a]+'    static READS: RefCell<Log> = RefCell::new(Log::default());'+s[b:]
    s=body(s,'note(', 'READS.with(|r|r.borrow_mut().push(name));')
    s=body(s,'take_named(', 'READS.with(|r|laser_style::ks_len_take(&mut r.borrow_mut().state).unwrap())')
    s=body(s,'recorded<','''let old=READS.with(|r|{
        let mut state=[0;3];
        assert!(laser_style::ks_len_record(&r.borrow().state,&mut state).unwrap());
        r.replace(Log{state,active:true,..Default::default()})
    });
    let out=f();
    (out,READS.with(|r|r.replace(old).names()))''')
    s=body(s,'names(', 'lookup(0,text).is_some()')
    s=body(s,'bound(', 'ENTRIES.with(|e|e.borrow().as_ref().is_some_and(|t|t.seek(4,"",0,false)!=0))')
    s=body(s,'declared(','''let (table,i)=lookup(1,text)?;
    Some(table.values[i].value.clone())''')
    a=s.index('    let text = text.trim();',s.index('pub fn resolved<T>'))
    b=s.index('    note(name);',a)
    s=s[:a]+'''    let (table,i)=lookup(2,text)?;
    let Entry{name,value,..}=&table.values[i];
'''+s[b:]
    a=s.index('    let text = text.trim();',s.index('fn measure_at('))
    b=s.index('    let (found, defined)',a)
    s=s[:a]+'    '+(here/'query.inc').read_text()+s[b:]
    s=s.replace('if let Some((kind, name, value)) = found {','if let Some((kind, name, value, action, bounds)) = found {')
    s=s.replace('let alias = value.trim();','let alias=&value[bounds[0] as usize..bounds[1] as usize];')
    s=s.replace('    if depth >= 8 {\n        return None;\n    }\n','')
    a=s.index('        let found = table',s.index('fn measure_at('))
    b=s.index('\n    });',a)
    s=s[:a]+'''        let mut start=0;
        let mut defined=false;
        loop {
            let v=table.seek(3,text,start,false);
            defined |= v>>32!=0;
            let index=v as u32;
            if index==u32::MAX {return (None,defined)}
            assert!(index>=start);
            let e=&table.values[index as usize];
            if takes(e.kind,e.varies) {
                let mut bounds=[0;2];
                let action=laser_style::ks_len_measure(&table.rows,&table.pool,index,depth as u32,&mut bounds).unwrap();
                assert!(action<=4);
                return (Some((e.kind,e.name.clone(),e.value.clone(),action,bounds)),defined);
            }
            start=index+1;
        }'''+s[b:]
    s+='\n'+(here/'theme.inc').read_text()
    a=s.index('        if kind == Kind::Length && super::scale::is_base(alias)')
    b=s.index('            let length = |k:',a)
    s=s[:a]+'''        if action==1{return Some((Kind::Length,super::scale::text(alias)?.into()))}
        if action==2{return measure_at(alias,takes,depth+1)}
        if action==3{
            let text=super::scale::substitute_with(alias, |base|measure_at(base,takes,depth+1).map(|(_,t)|t.into()))?;
            let n=super::scale::fold(&text)?;
            return Some((Kind::Length,crate::ln::output(|b|laser_style::ks_len_css(3,n as f64,b).unwrap()).into()))
        }
        if action==4{
'''+s[b:]
    s=s.replace('defined || !super::scale::is_base(text) || !takes','!laser_style::ks_len_fallback(defined,text.as_bytes()).unwrap() || !takes')
    p.write_text(s)
    # The semantic digest names both original paths. Keep them intact.
    mod=src/'style.rs'
    mod.write_text(mod.read_text().replace('pub mod relative;', '#[path="style/k_relative.rs"] pub mod relative;'))
    s=(home/'relative.rs').read_text().replace('pub mod wire;', '#[path="relative/k_wire.rs"] pub mod wire;')
    for name,forward in [
        ('get(', 'crate::ln::lookup(&self.0,id)'),
        ('put(', 'crate::ln::update(&mut self.0,id,value)'),
        ('basis(','''let (tag,i)=crate::ln::components(self);
        let sample=match self{
            Unit::Viewport(v)=>v.basis(env),
            Unit::FontMath(expr)=>{
                let mut adjusted;
                let e=if env.root_font_size==root{env}else{adjusted=env.clone();adjusted.root_font_size=root;&adjusted};
                expr.value(e,Some(reference)).unwrap_or_default()
            },_=>0.
        };
        laser_style::ks_len_basis(tag,i,root,reference,device,sample).unwrap()'''),
        ('px(', 'laser_style::ks_len_px(crate::ln::components(self).0,self.basis(root,reference,device,env),n).unwrap()'),
        ('capped_css(','''let base=self.basis(MEDIUM,MEDIUM,1.,&crate::Env::default());
        crate::ln::output(|b|laser_style::ks_len_capped(base,n,b).unwrap())'''),
        ('encode(','''for (row,unit,n) in &self.0{
            let (t,i)=crate::ln::components(unit);
            out.extend(crate::ln::prefix(row.bit(),t,i,*n));
            if let Unit::FontMath(expr)=unit{
                let mut w=crate::wire::codec::Writer::new();expr.encode(&mut w);out.extend_from_slice(w.as_slice());
            }
        }''')
    ]:s=body(s,name,forward,'    ')
    for name,forward in [
        ('device_pixel(', 'laser_style::ks_len_pixel(scale).unwrap()'),
        ('named_length(', 'crate::ln::parse(name,2).map(|p|p.0)'),
        ('text_style(', 'crate::ln::parse(name,1).map(|p|crate::ln::components(&p.0).1 as u8)'),
        ('text_style_leading(','''let h=laser_style::ks_len_height(id as u32,column as u32,root).unwrap();
    match h.tag{0=>crate::LineHeight::Normal,1=>crate::LineHeight::Number(f32::from_bits(h.valueBits)),_=>unreachable!()}'''),
        ('parse(', 'crate::ln::parse(text,0)'),
        ('admits_relative(', 'laser_style::ks_len_policy(id.bit()).unwrap()&1!=0'),
        ('pixels_only(', 'laser_style::ks_len_policy(id.bit()).unwrap()&2!=0'),
        ('of(', 'if let StyleValue::Text(t)=value{crate::ln::relative(id,t)}else{Ok(None)}'),
        ('pixels_text(', 'if let StyleValue::Text(t)=value{crate::ln::plain(id,t,false)}else{Ok(None)}'),
        ('unitless_zero(', 'if let StyleValue::Text(t)=value{crate::ln::plain(id,t,true).unwrap()}else{None}'),
        ('provisional(','''let (tag,index)=crate::ln::components(unit);
    let sample=match unit {
        Unit::Viewport(v)=>v.basis(&crate::Env::default()),
        Unit::FontMath(c)=>c.value(&crate::Env::default(),Some(MEDIUM)).unwrap_or_default(),
        _=>0.,
    };
    let mut values=[0;3];
    let mut text=[0;96];
    let len=laser_style::ks_len_prepared(id.bit(),tag,index,*n,sample,&mut values,&mut text).unwrap();
    match values[0] as u32{
        0=>StyleValue::Number(f64::from_bits(values[1])),
        1=>StyleValue::Text(std::str::from_utf8(&text[..len as usize]).unwrap().to_owned().into()),
        _=>unreachable!()
    }'''),
        ('prepare(', (here/'prepare.inc').read_text().strip())
    ]:s=body(s,name,forward)
    (home/'k_relative.rs').write_text(s)
    s=(home/'relative/wire.rs').read_text()
    s=s.replace('w.u16(relative.0.len() as u16);','w.bytes(&crate::ln::prefix(u32::MAX,relative.0.len() as u32,0,0.));')
    s=body(s,'decode(', (here/'decode.inc').read_text().strip())
    (home/'relative/k_wire.rs').write_text(s)
