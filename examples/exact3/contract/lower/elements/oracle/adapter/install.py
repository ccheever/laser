"""Install the private ABI adapter in the disposable Cargo overlay only."""
from pathlib import Path
import hashlib,re

entries={'prepare_element':'cl_element_step'}

def install(crate):
    p=crate/'src/nodes.rs'
    assert hashlib.sha256(p.read_bytes()).hexdigest()=='b6c5f5e8f37c194245fe6958af655731964d3f51d2db14c988e0dcc7ca827d7d'
    src=p.read_text().splitlines(True)
    def replace(start,end,text):
        src[start-1:end]=[text+'\n']+['']*(end-start)
    replace(261,328,'''
        crate::images::check_tag(tag, expanded)?;
        check(0,tag,parent_tag,expanded,t.node_type,false,*span)?;
        let t=match cl_elements_svg(tag.as_bytes(),named(parent_tag),self.svg_depth>0,t.node_type as u32).unwrap(){
            22=>tags::Tag{node_type:NodeType::SvgViewport,..t},
            30=>tags::Tag{node_type:NodeType::SvgText,..t},
            _=>t
        };''')
    replace(394,410,'''
        let row_list=cl_elements_min_width(tag.as_bytes(),collection::row_list(expanded),&attr_ids(expanded)).unwrap().then(||{
            let mut rows=expanded.to_vec();
            rows.push(Attr{name:"min-width".into(),value:Expr::Number(0.0,*span),span:*span,written:IMPLIED});
            rows
        });
        let expanded=row_list.as_deref().unwrap_or(expanded);''')
    replace(426,426,'''
        let first=cl_elements_first(parent_tag.map_or(ABSENT,|_|0),arm.map_or(ABSENT,|x|x.0),order).unwrap();''')
    replace(430,437,'check(1,tag,parent_tag,expanded,t.node_type,first,*span)?;')
    replace(457,486,'''
        check(2,tag,parent_tag,expanded,t.node_type,first,*span)?;
        use crate::states::StateTarget::*;
        let target=match cl_elements_target(native_button,named(control),t.node_type as u32,self.row_depth.into()).unwrap(){
            1=>Some(NativeButton),2=>Some(NativeFocusOutline),3=>Some(NativeControl),4=>Some(ListRow),0=>None,_=>unreachable!()
        };''')
    replace(504,535,'check(3,tag,parent_tag,expanded,t.node_type,first,*span)?;')
    replace(558,593,'''
        let styled=states.as_ref().map_or_else(||disabled_look::styled(expanded),|s|s.disabled_look);
        let defaults=cl_elements_defaults(tag.as_bytes(),&attr_ids(expanded),cells,opt(acting),separated,native_button,styled).unwrap();
        use exact_kernel_style::PropId;
        for (mask,prop) in [(1,PropId::ListRows),(6,PropId::GroupedAction),(8,PropId::GroupedRowSeparator),(16,PropId::DisabledStyled)] {
            if defaults&mask!=0 {
                bindings.push(prop_row(prop,self.b.constant(&Value::Bool(defaults&mask!=2)),IMPLIED));
            }
        }''')
    replace(604,677,'''
        if defaults&32!=0 {
            bindings.push(style_row(StyleId::FontVariantNumeric,self.fixed(true,"tabular-nums"),IMPLIED));
        }
        if defaults&64!=0 {
            for (style,value) in controls::FULL_WIDTH {
                bindings.push(style_row(*style,self.fixed(true,value),IMPLIED));
            }
        }
        if defaults&128!=0 {
            bindings.push(prop_row(PropId::AccessibilityBusy,self.b.constant(&Value::Bool(true)),IMPLIED));
        }
        let count=word(positional.len());
        let word_bytes=match positional.first(){Some(Expr::Ident(s,_))=>s.as_bytes(),_=>&[][..]};
        let doc=cl_elements_find(&attr_ids(attrs),16).unwrap();
        let pos=|stage|cl_elements_positional(tag.as_bytes(),word_bytes,count,stage,t.positional.is_some(),doc!=ABSENT).unwrap();
        let mut op=pos(0);
        if op==2 {
            op=if self.control_word(tag,&positional[0],control,expanded,&mut bindings)?{0}else{pos(1)};
        }
        let positional=match op {
            0=>&[][..],
            1=>{bindings.push(prop_row(PropId::ScrollDocument,self.b.constant(&Value::Bool(true)),true));&[][..]},
            3=>{
                let prop=t.positional.unwrap();
                let first=&positional[0];
                let role=(values::prop_syntax(tag,prop)==values::PropSyntax::Symbol).then(||crate::symbols::roles(&mut self.cx,first)).flatten();
                let code=attrs::compile_positional_prop(self,tag,role.as_ref().unwrap_or(first),prop,scope,locals)?;
                bindings.push(prop_row(prop,code,true));
                if pos(2)==11{return Err(message(11,tag,"",positional[1].span()))}
                positional.as_slice()
            }
            8=>return Err(message(op,tag,"",attrs[doc as usize].span)),
            _=>return Err(message(op,tag,"",positional[0].span()))
        };''')
    replace(734,782,'''
                let (classes,base,pressed,early,by_class)=match &states{
                    Some(s)=>(word(s.class_len),word(s.base_len),word(s.pressed),s.early.contains(&index),
                        index.checked_sub(s.base_len).and_then(|i|s.by_class.get(i)).copied().unwrap_or(false)),
                    None=>(word(class_len),ABSENT,ABSENT,false,false)
                };
                let source=cl_elements_origin(word(index),word(sheet.len()),classes,base,pressed,early,by_class,
                    a.written,class_spans.contains(&a.span),class_label.is_some(),class_label.as_ref().is_some_and(|s|s.contains('/'))).unwrap();
                let pressed=source&16!=0;
                let written=(source&4!=0).then(||crate::Written{span:a.span,name:a.name.clone()});
                let origin=match source&3{
                    1=>Origin::Class(class_label.clone().unwrap(),written),
                    2=>Origin::Tag,_=>Origin::Own(written)
                };
                let fold=(source&8!=0).then(||&states.as_ref().unwrap().folds[index-base as usize]);''')
    replace(864,891,'''
            return Err(message(12,tag,"",a.span));
        }
        check(4,tag,parent_tag,expanded,t.node_type,first,*span)?;''')
    replace(906,1084,'''
        let events=handlers.iter().map(|(e,..)|*e as u32).collect::<Vec<_>>();
        let clauses=parsed_gesture.iter().flat_map(|d|d.clauses.iter().flat_map(gesture_row)).collect::<Vec<_>>();
        let errors=cl_elements_gestures(&events,&clauses,parsed_gesture.is_some()).unwrap();
        for bit in 0..11 {
            if errors&(1<<bit)!=0{
                let mut name=[0;32];
                let n=cl_elements_event(20+bit,&mut name).unwrap();
                let name=std::str::from_utf8(&name[..n as usize]).unwrap();
                let site=expanded.iter().find(|a|a.name==name).map_or(*span,|a|a.span);
                self.errors.push(message(20+bit,tag,name,site));
            }
        }''')
    replace(1109,1140,'''
        let mut projected=bindings.iter().enumerate().map(|(i,b)|ClElementsRow{
            kind:b.kind as u32,id:b.id.into(),offset:b.expr.offset,length:b.expr.len,written:b.written.into(),
            origin:ClOrigin{tag:match origins.as_ref().map(|v|&v[i]){
                Some(Origin::Class(..))=>1,Some(Origin::Tag)=>2,Some(Origin::State{..})=>3,
                Some(Origin::Folded{..})=>4,_=>0},payload:word(i)}
        }).collect::<Vec<_>>();
        let len=projected.len();
        let mut conflicts=vec![0;len];
        let mut pending=vec![ClPending::default();len];
        let ledger=cl_elements_resolve(&mut projected,&offers,self.authored_choices.is_some(),
            first,self.declared_routes.is_some(),self.route_entry_var.is_some(),PropId::NavigationKey as u32,
            PropId::NavigationBack as u32,PropId::NavigationScroll as u32,&mut vec![0;len],
            &mut vec![0;len],&mut vec![0;len],&mut conflicts,&mut pending).unwrap();
        assert_ne!(ledger.count,ABSENT);
        pending.truncate(ledger.pending as usize);
        projected.truncate(ledger.count as usize);
        bindings=projected.iter().map(|b|BindingsRow{
            kind:if b.kind==0{BindingKind::Prop}else{BindingKind::Style},id:b.id as u16,
            expr:Code{offset:b.offset,len:b.length},written:b.written!=0}).collect();
        if let Some(rows)=&mut origins{
            *rows=projected.iter().map(|b|rows[b.origin.payload as usize].clone()).collect();
        }
        let competing=conflicts[..ledger.conflicts as usize].iter().map(|&id|id as u16).collect();''')
    replace(1145,1205,'''
        let ids=attr_ids(expanded);
        let mut layout=vec![0;ids.len()];
        let fixed=t.fixed_styles.iter().any(|(id,v)|*id==StyleId::PositionType && *v!="static");
        let text_rows=cl_elements_style_rows(&ids,&attr_ids(attrs),parent_tag.is_none(),fixed,&mut layout).unwrap();
        let column=cl_elements_find(&ids,18).unwrap();
        let tree=if t.node_type.is_text_leaf(){view(children)}else{vec![13,word(children.len()),0]};
        let problem=cl_elements_children(t.node_type as u32,tag.as_bytes(),named(parent_tag),!positional.is_empty(),
            cl_elements_find(&ids,19).unwrap()!=ABSENT,column!=ABSENT,&tree).unwrap();
        match problem as u32 {
            0=>(),
            16=>{let a=&expanded[column as usize];return Err(message(16,tag,&a.name,a.span))}
            code=>return Err(message(code,tag,"",children[(problem>>32) as usize].span()))
        }''')
    replace(1210,1233,'''
                font:expanded.get(text_rows.font as usize).cloned(),
                layout:layout[..text_rows.layout as usize].iter().map(|&i|expanded[i as usize].clone()).collect(),''')
    replace(1313,1373,'''
        let nav=ledger.routes;
        if nav!=0 {
            let meta=self.declared_routes.clone().unwrap();
            if nav&1!=0{
                let e=if first{routes::top_id_expr(&meta.slot,*span)}else{routes::entry_id_expr(self.route_entry_var.as_deref().unwrap(),*span)};
                bindings.push(prop_row(PropId::NavigationKey,self.expr_code(&e,scope,locals)?,IMPLIED));
            }
            if nav&2!=0{bindings.push(prop_row(PropId::NavigationBack,self.b.constant(&Value::str(&meta.back)),IMPLIED));}
            if nav&4!=0{
                if let Some(e)=meta.scroll_expr(self.route_entry_var.as_deref().unwrap(),self.route_arm_name.as_deref(),*span){
                    bindings.push(prop_row(PropId::NavigationScroll,self.expr_code(&e,scope,locals)?,IMPLIED));
                }
            }
            if let Some(rows)=&mut origins{rows.resize(bindings.len(),Origin::Tag);}
        }''')
    replace(1443,1457,'''
        let mut lists=[sections,swiped,face,parted,None];
        let choices=|i:usize|if lists[i].is_some(){i as u32}else{ABSENT};
        let picked=cl_elements_list(5,choices(0),choices(1),choices(2),choices(3),4).unwrap();
        if picked==4{lists[4]=crate::tables::implied_bodies(tag,authored_children,*span,*instance);}
        let children=match lists[picked as usize].take(){
            Some(body)=>std::borrow::Cow::Owned(body),
            None=>std::borrow::Cow::Borrowed(authored_children.as_slice())
        };''')
    replace(1461,1498,'''
        let positioned=text_rows.positioned!=0;
        let s=cl_element_step(id.0,picked,0,tag.as_bytes(),positioned,button_context.map_or(ABSENT,|_|0),menu_parent.as_ref().map_or(ABSENT,|_|0),
            scroll_bounds::bounded_column(tag,expanded,self.parent_bounded_column),scroll_bounds::stacks(tag,t.fixed_styles,expanded),
            text_rows.conditional!=0,opt(warnings::horizontal_flex(t.fixed_styles,expanded)),0,grouped_list,cells,
            self.row_depth.into(),text_rows.swipe!=0).unwrap();
        Ok(ElementStep{id:NodesId(s.id),children,tag,enters:s.enters!=0,positioned:s.positioned!=0,
            button_context,menu_parent,bounded:s.bounded!=0,stacks:s.stacks!=0,
            horizontal_flex:(s.horizontal_flex!=ABSENT).then_some(s.horizontal_flex!=0),nav_place,rows:s.rows})
    }
}''')
    from .assembly import assembly
    assembly(replace,src)
    from .services import services
    services(replace,src)
    here=Path(__file__).parent
    code=''.join(src)+(here/'projection.rs').read_text()
    assert sorted(re.findall(r'\b(cl_\w+)\(',code))==(here/'operations.txt').read_text().split()
    assert all(f'fn {entry}<' in code or f'fn {entry}(' in code for entry in entries)
    p.write_text(code)
