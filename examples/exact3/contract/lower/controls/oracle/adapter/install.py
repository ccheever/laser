import os
from pathlib import Path
import re, shutil
here=Path(__file__).resolve().parent
def install(lower,capture=False,probes=False):
    wire=(here/'wire.rs').read_text()+(here/('capture.rs' if capture else 'call.rs')).read_text()
    def replace(module,name,body):
        path=lower/(module+'.rs')
        s=path.read_text()
        start=s.index('fn '+name+'(') if 'fn '+name+'(' in s else s.index('fn '+name+'<')
        start=s.index('{',start)+1
        indent='    ' if s[s.rfind('\n',0,s.rfind('fn ',0,start))+1:start].startswith('    ') else ''
        end=s.index('\n'+indent+'}',start)
        path.write_text(s[:start]+'\n'+body.replace('ORIGINAL_BODY',s[start:end]) +s[end:])
    def wrap(m,name,op,setup,expect='vec![]',decode='p.call(OP).map(|_|())',plain=False):
        if capture:
            expr='Ok('+expect+')' if plain else 'answer.as_ref().map(|value|'+expect+').map_err(Clone::clone)'
            body='let answer=(||{ORIGINAL_BODY})();\np.record(OP,'+expr+');\nanswer'
            if op in [29,30]: body=body.replace("let answer=","let answer:Option<Vec<contract_syntax::Attr>>=")
            if op==37: body=body.replace("let answer=","let answer:Result<Option<ButtonSite>,LowerError>=")
            if op==38: body=body.replace("let answer=","let answer:Result<Option<Attr>,LowerError>=")
            if op==8:
                body=body.replace('let answer=(||{ORIGINAL_BODY})();',"""let answer=match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{ORIGINAL_BODY})){
                    Ok(v)=>v,Err(e)=>{p.record(8,Ok(vec![4]));std::panic::resume_unwind(e)}
                };""")
        else: body=decode
        replace(m,name,('use crate::controls_wire::{Packet,u,text};\n'+setup+'\n'+body).replace('OP',str(op)))
    def packet(tag='""',flags='0',arg='""',attrs='attrs',span='Default::default()'):
        return f'let mut p=Packet::new({tag},{flags},{arg},{attrs},{span});'
    wrap('menus','check_menu_placement',1,packet('tag',attrs='std::slice::from_ref(attr)'))
    for i,fn in enumerate(['check_menu_remove','check_menu_keys']):
        wrap('menus',fn,2+i,packet(flags='root as u8'))
    wrap('menus','check_invoker',4,packet('tag'))
    wrap('menus','implied_closedby',5,packet('tag','alert as u8',span='span'),
         'vec![match &answer{None=>0,Some(a)=>if matches!(&a.last().unwrap().value,Expr::Str(s,_) if s=="closerequest"){1}else{2}}]',
         '''let b=p.call(OP).unwrap();if b[0]==0{return None}
         let mut a=attrs.to_vec();
         a.push(Attr{name:"closedby".into(),value:Expr::Str(if b[0]==1{"closerequest"}else{"any"}.into(),span),span,written:crate::IMPLIED});
         Some(a)''',True)
    wrap('popover_surface','check_authored',6,packet())
    wrap('alert_parts','check_authored',7,packet())
    wrap('popover_surface','implied',8,packet(span='span')+'''
        let i=p.open(0,"",span);
        if let Some(c)=attrs.iter().find(|a|a.name=="class"){
            let mut add=|v:&Expr| if let Expr::Ident(n,_)=v{p.attrs(style(n).unwrap_or_default(),&[])};
            match &c.value{Expr::Ternary(_,a,b,_)=>{add(a);add(b)},v=>add(v)}
        }
        p.close(i);''',
        '''vec![match answer.as_ref().map(|a|&a.value){None=>0,Some(Expr::Bool(true,_))=>3,
        Some(Expr::Ternary(_,a,_,_))=>if matches!(**a,Expr::Bool(true,_)){1}else{2},_=>panic!()}]''',
        '''let mask=p.call(OP).unwrap()[0];if mask==0{return None} if mask==4{unreachable!("class rows checked before default surface")}
        let value=if mask==3{Expr::Bool(true,span)}else{
        let Expr::Ternary(c,..)=&attrs.iter().find(|a|a.name=="class").unwrap().value else{unreachable!()};
        Expr::Ternary(c.clone(),Box::new(Expr::Bool(mask==1,span)),Box::new(Expr::Bool(mask==2,span)),span)};
        Some(Attr{name:"defaultSurface".into(),value,span,written:crate::IMPLIED})''',True)
    # The symbol service belongs to graphics. A request preserves its original attribute handle.
    if capture:
        replace('tips','check',packet(span='span').replace('Packet::','crate::controls_wire::Packet::')+'''
        let answer=(||{ORIGINAL_BODY})();
        let req=attrs.iter().find(|a|a.name=="tipImage").map(|a|{
            let i=p.spans.iter().find(|(_,s)|*s==a.span).unwrap().0;
            u32::try_from(i).unwrap().to_le_bytes().to_vec()}).unwrap_or_default();
        p.record(9,match &answer{Err(e) if e.id.starts_with("lower-tip-")=>Err(e.clone()),_=>Ok(req)});
        answer''')
    else:
        replace('tips','check',packet(span='span').replace('Packet::','crate::controls_wire::Packet::')+'''
        let req=p.call(9)?;
        if req.is_empty(){return Ok(())}
        let image=&attrs[p.attr_index(crate::controls_wire::u(&req))];
        let roles=crate::symbols::roles(cx,&image.value);
        crate::symbols::check(cx,roles.as_ref().unwrap_or(&image.value),image.span)''')

    # Capture producer outputs only where the reference actually requested them.
    setup=packet('tag','(context.is_some() as u8)+2*(self.sites.is_some() as u8)','context.unwrap_or("")','&[]','span')+'''
        p.data.truncate(18+tag.len()+context.unwrap_or("").len());
        p.spans.truncate(2);
        p.attrs(own,class);'''
    compose='''
        p.attrs(checked,&[]);
        p.native(self,checked,children);
        p.atom(self.button_context.is_some() as u8,self.button_context.unwrap_or(""),span);'''
    if capture:
        file=lower/'buttons.rs'
        file.write_text(file.read_text().replace('let disabled = attrs.','let start_checked=p.data.len();'+compose+'let disabled = attrs.')
            .replace('self.check_native_button(checked, children, span)?;', 'p.blame_from=start_checked;self.check_native_button(checked, children, span)?;')
            .replace('if !self.paints_a_radio(children)?','p.nodes(children,Some(self),true); if !self.paints_a_radio(children)?'))
    wrap('buttons','button_appearance',37,setup,
        '''{let mut b=vec![];if let Some(row)=value{
         b.push(if row.native{1+2*row.migrate as u8}else if row.bare_reason.is_some(){2}else{0});
         if let Some(reason)=&row.bare_reason{b.extend(reason.as_bytes())}
        }b}''',
        '''let mut b=p.call(OP)?;
        if b.is_empty(){return Ok(None)}
        if b[0]==4{
          let attrs:Vec<_>=class.iter().chain(own).cloned().collect();
          let face=crate::grouped::unsheet(children);
          let children=face.as_deref().unwrap_or(children);
          let timed=crate::motion::attrs(&attrs,crate::theme::motion_tokens(&self.cx));
          let timed=timed.as_deref().unwrap_or(&attrs);
          let composed=self.compose_animation(timed)?;
          let checked=composed.as_deref().unwrap_or(timed);'''+compose+'''
          b=p.call(OP)?;
        }
        Ok(Some(ButtonSite{native:b[0]&1!=0,bare_reason:(b[0]==2).then(||text(&b[1..])),migrate:b[0]==3}))''')
    wrap('buttons','painted_radio_group',38,packet(span='span')+'p.attrs(class,&[]);',
        'vec![value.is_some() as u8]',
        '''let mut b=p.call(OP)?;
        if b[0]==4{p.nodes(children,Some(self),true);b=p.call(OP)?;}
        Ok((b[0]!=0).then(||Attr{name:"appearance".into(),value:Expr::Str("none".into(),span),span,written:true}))''')
    wrap('controls','check_native_button',35,packet('"button"','self.button_context.is_some() as u8','self.button_context.unwrap_or("")',span='span')+'p.native(self,attrs,children);')
    wrap('controls','is_badge',36,packet(attrs='&[]')+'p.nodes(std::slice::from_ref(node),None,false);','vec![answer as u8]','p.call(OP).unwrap()[0]!=0',True)
    wrap('controls','canonical_type_attrs',29,packet('tag'),
      '''{let mut b=vec![];if let Some(rows)=&answer{crate::controls_wire::canonical(&rows.iter().find(|a|a.name=="type").unwrap().value,&mut b)}b}''',
      '''let b=p.call(OP).unwrap();if b.is_empty(){return None}
         let mut rows=attrs.to_vec();
         let mut value=attrs.iter().find(|a|a.name=="type").unwrap().value.clone();
         crate::controls_wire::canonical(&mut value,&mut b.as_slice());
         for a in rows.iter_mut().filter(|a|a.name=="type"){a.value=value.clone()}Some(rows)''',True)
    wrap('controls','range_attrs',30,packet('tag','control.is_some() as u8','control.unwrap_or("")'),
      '''{let mut b=vec![];if let Some(rows)=&answer{
      for (i,(a,r)) in attrs.iter().zip(rows).enumerate(){if !matches!(a.value,Expr::Str(..)) && (a.value!=r.value || matches!(&r.value,Expr::Template(x,_) if matches!(&x[..],[contract_syntax::TemplatePart::Expr(e)] if e==&a.value))){
      b.extend(u32::try_from(i).unwrap().to_le_bytes());match &r.value{Expr::Str(s,_)=>{b.push(u8::try_from(s.len()).unwrap());b.extend(s.as_bytes())},Expr::Template(..)=>b.push(0),_=>unreachable!()}}}}b}''',
      '''let b=p.call(OP).unwrap();if b.is_empty(){return None}
      let mut rows=attrs.to_vec();let mut i=0;
      while i<b.len(){let a=&mut rows[u(&b[i..])];let n=b[i+4] as usize;i+=5;let span=a.value.span();
      a.value=if n==0{Expr::Template(vec![contract_syntax::TemplatePart::Expr(a.value.clone())],span)}else{Expr::Str(text(&b[i..i+n]),span)};i+=n;}
      Some(rows)''',True)
    wrap('controls','control_word',31,packet('tag',arg='control.unwrap_or("")')+'p.expr(word);',
        'vec![if *value{bindings.last().unwrap().id as u8}else{0}]',
        '''let code=p.call(OP)?[0];let (id,expr)=match code{
        0=>return Ok(false),21=>(PropId::AccessibilityRole,self.fixed(false,"switch")),
        210=>(PropId::Multiple,self.b.constant(&Value::Bool(true))),_=>unreachable!()};
        bindings.push(crate::prop_row(id,expr,true));Ok(true)''')
    wrap('controls','derived_rows',32,packet(attrs='&[]')+'''
        let at=p.open(0,"",Default::default());
        for b in bindings.iter(){p.atom(b.kind as u8,&b.id.to_string(),Default::default());}p.close(at);let before=bindings.len();''',
        '''{let mut b=vec![];if answer{
        let last=bindings.last().unwrap();b.push(last.id as u8);
        let i=bindings[..before].iter().rposition(|r|r.kind==BindingKind::Prop&&r.id==PropId::Checked as u16&&r.expr==last.expr).unwrap();
        b.extend(u32::try_from(i).unwrap().to_le_bytes());}b}''',
        '''let b=p.call(OP).unwrap();if b.is_empty(){return false}
        assert_eq!(b[0],PropId::AccessibilityChecked as u8);
        let expr=bindings[u(&b[1..])].expr;
        bindings.push(crate::prop_row(PropId::AccessibilityChecked,expr,crate::IMPLIED));true''',True)
    wrap('controls','tag',33,packet('kind',attrs='&[]'),'if answer==original{vec![]}else{crate::controls_wire::descriptor(&answer)}',
         'let b=p.call(OP).unwrap();if b.is_empty(){t}else{crate::controls_wire::descriptor(&b)}',True)
    if capture:
        file=lower/'controls.rs'
        ss=file.read_text()
        i=ss.index('let answer=',ss.index('fn tag('))
        file.write_text(ss[:i]+'let original=t.clone();'+ss[i:])
    wrap('controls','native_tag',34,packet(attrs='&[]'),'crate::controls_wire::descriptor(&answer)','crate::controls_wire::descriptor(&p.call(OP).unwrap())',True)
    import json
    font=['-exact-title1','-exact-title2','-exact-title3','-exact-headline',
          '-exact-heading-title-weight','-exact-heading-small-title-weight']
    wire+='\npub fn font_word(code:u8)->&\'static str{match code{'+''.join(str(c)+'=>'+json.dumps(w)+',' for c,w in zip([1,2,3,8,10,11],font))+'_=>unreachable!()}}'
    if capture:
        file=lower/'headings.rs'
        s=file.read_text().replace('let expr = self.expr_code(&size,','''tape.push(64);crate::controls_wire::expression(&mut tape,&size);
        let expr = self.expr_code(&size,''').replace('if level.is_none() {','if level.is_none() {tape.push(30);').replace('let marked =','tape.push(250);let marked =').replace('let expr = self.expr_code(&weight,','''tape.push(65);
        if attrs.iter().any(|a|a.name=="font"){
            let Expr::Ternary(c,a,b,_)=&weight else{unreachable!()};tape.push(9);
            for e in [c,a,b]{crate::controls_wire::expression(&mut tape,e);}
        }else{crate::controls_wire::expression(&mut tape,&weight);}
        let expr = self.expr_code(&weight,''')
        file.write_text(s)
        replace('headings','heading_style','''let mut tape=vec![];
          let mut p=crate::controls_wire::Packet::new(tag,0,"",attrs,Default::default());
          let answer=(||{ORIGINAL_BODY})();
          if answer.is_ok(){p.record(27,Ok(tape));}answer''')
        wrap('menus','check_menu_shapes',28,packet('tag',span='span')+'''
        if tag=="hr" || tag=="dialog" || attrs.iter().any(|a|a.name=="popover"){p.nodes(children,Some(self),false);}''','vec![*value as u8]')
        replace('alert_parts','alert_parts','''
        let answer=(||{ORIGINAL_BODY})();
        let mut p=crate::controls_wire::Packet::new(tag,alert as u8,"",attrs,span);
        if let Some((_,rows))=self.class_rows(attrs).ok().flatten(){
          p.data.truncate(18+tag.len());p.spans.truncate(2);p.attrs(attrs,&rows);
        }
        if alert && tag=="dialog"{p.nodes(children,Some(self),false);}
        let mut b=vec![];
        if let Some(result)=&answer{
          let title=!attrs.iter().any(|a|a.name=="aria-label");
          b.push(title as u8);
          let at=if title{match &children[0]{Node::Element{positional,..}=>positional[0].span(),_=>unreachable!()}}
             else{attrs.iter().rev().find(|a|a.name=="aria-label").unwrap().span};
          let ptr=p.spans.iter().find(|(i,s)|*s==at && p.data[*i+4]==1 && crate::controls_wire::u(&p.data[*i..])==i+9+crate::controls_wire::u(&p.data[*i+5..])).unwrap().0;
          b.extend(u32::try_from(ptr).unwrap().to_le_bytes());
          let m=match &result[title as usize]{Node::Element{tag,children,..}if tag=="column"=>children.len(),_=>0};
          let f=result.len()-title as usize-(m>0) as usize-1;
          b.extend(u32::try_from(m).unwrap().to_le_bytes());b.extend(u32::try_from(f).unwrap().to_le_bytes());
        }
        p.record(10,Ok(b));answer''')
    else:
        replace('headings','heading_style',(here/'heading.rs').read_text())
        replace('alert_parts','alert_parts',(here/'parts.rs').read_text())
        replace('menus','check_menu_shapes','''
        let mut p=crate::controls_wire::Packet::new(tag,0,"",attrs,span);
        let mut b=p.call(28)?;
        if b[0]==2{p.nodes(children,Some(self),false);b=p.call(28)?;}
        Ok(b[0]==1)''')
    wrap('menu_rows','step',18,packet('tag','(match parent{None=>0,Some(Self::Popover)=>1,Some(Self::Section)=>2})+4*(button as u8)','control.unwrap_or("")'),
        'vec![(match answer.0{None=>0,Some(Self::Popover)=>1,Some(Self::Section)=>2})+4*crate::controls_wire::context(answer.1)]',
        '''let v=p.call(OP).unwrap()[0];(match v&3{0=>None,1=>Some(Self::Popover),2=>Some(Self::Section),_=>unreachable!()},crate::controls_wire::CONTEXT[(v>>2) as usize])''',True)
    wrap('controls','button_context',20,packet('tag','menu_row as u8','control.unwrap_or("")','&[]'),'vec![crate::controls_wire::context(answer)]','crate::controls_wire::CONTEXT[p.call(OP).unwrap()[0] as usize]',True)
    wrap('menu_rows','notes',19,packet(attrs='&[]')+'p.nodes(nodes,None,false);let mark=out.len();',
        '''{let mut b=vec![];for e in &out[mark..]{
         let pos=p.spans.iter().find(|(i,s)|*s==e.span && p.data[*i+4]==1).unwrap().0;
         b.extend(u32::try_from(pos).unwrap().to_le_bytes());b.extend(u32::try_from(e.message.len()).unwrap().to_le_bytes());b.extend(e.message.as_bytes());}b}''',
        '''let b=p.call(OP).unwrap();let mut i=0;
        while i<b.len(){let pos=u(&b[i..]);let n=u(&b[i+4..]);i+=8;
        out.push(LowerError{id:"lower-menu-row-popover",span:p.span(pos),message:text(&b[i..i+n])});i+=n;}''',True)
    for op,fn in enumerate(['placeholder_hint','placeholder_refusal'],21):
        setup=packet('name',attrs='&[]') if op==21 else packet('tag','control.is_some() as u8','control.unwrap_or("")','&[]')+'p.atom(0,name,Default::default());'
        wrap('fields',fn,op,setup,'answer.as_deref().unwrap_or("").as_bytes().to_vec()','let b=p.call(OP).unwrap();(!b.is_empty()).then(||text(&b))',True)
    wrap('fields','textfield_elsewhere',23,packet(),
        '''answer.map(|a|u32::try_from(p.spans.iter().find(|(_,s)|*s==a.span).unwrap().0).unwrap().to_le_bytes().to_vec()).unwrap_or_default()''',
        '''let b=p.call(OP).unwrap();if b.is_empty(){None}else{Some(&attrs[p.attr_index(u(&b))])}''',True)
    for module,fn,op in [('fields','disables',24),('controls','native_row',25)]:
        wrap(module,fn,op,packet(flags='id as u8',attrs='&[]'),'vec![answer as u8]','p.call(OP).unwrap()[0]!=0',True)
    wrap('fields','field_appearance',26,packet('tag',span='span')+'''
        let i=p.open(0,"",span);
        for b in bindings.iter().filter(|b|b.kind==BindingKind::Style){
          if let Some(id)=StyleId::from_bit(b.id.into()){p.atom(id as u8,"",span)}
        }
        p.close(i);
        let before=bindings.len();let errors=self.errors.len();''',
        '''{let mut b=vec![*value as u8+2*(bindings.len()>before) as u8];
        for e in &self.errors[errors..]{
          b.extend(u32::try_from(p.spans.iter().find(|(_,s)|*s==e.span).unwrap().0).unwrap().to_le_bytes());
          b.extend(u32::try_from(e.message.len()).unwrap().to_le_bytes());
          b.extend(e.message.as_bytes());
        }b}''',
        '''let b=p.call(OP)?;
        let mut i=1;
        while i<b.len(){
           let n=u(&b[i+4..]);
           self.errors.push(LowerError{id:"lower-appearance",span:p.span(u(&b[i..])),
            message:text(&b[i+8..i+8+n])});
           i+=8+n;
        }
        if b[0]&2!=0{let none=self.fixed(true,"none");bindings.push(crate::style_row(StyleId::Appearance,none,crate::IMPLIED));}
        Ok(b[0]&1!=0)'''.replace('~',chr(96)))
    wrap('controls','control',11,packet('tag','native_button as u8'),
        'vec![u8::try_from(crate::controls_wire::KINDS.iter().position(|v|v==value).unwrap()).unwrap()]',
        'p.call(OP).map(|b|crate::controls_wire::KINDS[b[0] as usize])')
    wrap('controls','check_nesting',12,packet('tag',arg='parent.unwrap_or("")',attrs='&[]',span='span'))
    wrap('controls','check_search_results',13,packet('tag',arg='parent.unwrap_or("")'))
    wrap('controls','check_progress',14,packet('tag')+'p.nodes(&children[..children.len().min(1)],None,false);')
    wrap('controls','check_zero_size',15,packet('tag','(!children.is_empty() || crate::scroll_bounds::insets_bound(attrs,true)) as u8',span='span'))
    wrap('controls','check_material_placement',16,packet('tag','kind as u8','if kind.scrolls_by_default()||crate::overflow::Overflow::of(attrs,"visible").may_scroll(){"1"}else{"0"}'))
    wrap('controls','check_link_interactions',17,packet('tag','kind as u8'))
    if not capture:
        replace('controls','accept_tokens','''let mut bytes=vec![0;list.len()]; let n=cl_ffi::ffi::cl_controls_accept_tokens(list.as_bytes(),&mut bytes).unwrap() as usize;
        if n==0{return vec![]}
        bytes[..n].split(|b|*b==44).map(crate::controls_wire::text).collect()''')
        replace('controls','media_accept','cl_ffi::ffi::cl_controls_media_accept(token.as_bytes()).unwrap()')
    if not capture:
        import sys
        sys.path.insert(0,str(here))
        from static_rows import retire
        retire(lower,replace)
        fields=lower/'fields.rs'
        fields.write_text(fields.read_text().replace('Eq, Default)]','Eq)]').replace('#[default]','')+"""
impl Default for Profile {
    fn default() -> Self {
        match cl_ffi::ffi::cl_fields_default().unwrap() {
            0 => Self::Web, 1 => Self::Terminal, _ => unreachable!()
        }
    }
}
""")
        words=set(re.findall(r'"(lower-[a-z0-9-]+)"',''.join((Path(os.environ['RUST_TREE'])/'contract/lower/src'/f.name).read_text() for f in lower.glob('*.rs') if (Path(os.environ['RUST_TREE'])/'contract/lower/src'/f.name).exists())))
        wire+='\nfn static_word(s:&[u8])->&\'static str{match s{'+''.join('b"'+w+'"=>"'+w+'",' for w in sorted(words))+'_=>panic!("unknown id {:?}",s)}}'
    (lower/'controls_wire.rs').write_text('#![allow(unused)]\n'+wire)
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod controls_wire;\n')
    if probes: add_probes(lower)
def add_probes(lower):
    with (lower/'lib.rs').open('a') as f:
        f.write('#[cfg(test)] mod controls_probes;\n')
        shutil.copy(here.parent/'probes.rs',lower/'controls_probes.rs')
        ref=(lower/'asserts.rs').read_text()
        setup=ref[ref.index('    let file = checked.file;'):ref.index('    if let Err(e) = l.declare_shapes')]
        with (lower/'controls_probes.rs').open('a') as extra: extra.write((here.parent/'trees.rs').read_text().replace('// CONSTRUCT',setup))
