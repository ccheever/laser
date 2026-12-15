import os
from pathlib import Path
import re, shutil
here=Path(__file__).resolve().parent
def install(lower,capture,probes=True):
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
        '''let mask=p.call(OP).unwrap()[0];if mask==0{return None}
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
            (i as u32).to_le_bytes().to_vec()}).unwrap_or_default();
        p.record(9,match &answer{Err(e) if e.id.starts_with("lower-tip-")=>Err(e.clone()),_=>Ok(req)});
        answer''')
    else:
        replace('tips','check',packet(span='span').replace('Packet::','crate::controls_wire::Packet::')+'''
        let req=p.call(9)?;
        if req.is_empty(){return Ok(())}
        let image=&attrs[p.attr_index(crate::controls_wire::u(&req))];
        let roles=crate::symbols::roles(cx,&image.value);
        crate::symbols::check(cx,roles.as_ref().unwrap_or(&image.value),image.span)''')
    # MORE
    wrap('controls','control',11,packet('tag','native_button as u8'),
        'vec![crate::controls_wire::KINDS.iter().position(|v|v==value).unwrap() as u8]',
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
        words=set(re.findall(r'"(lower-[a-z0-9-]+)"',''.join((Path(os.environ['RUST_TREE'])/'contract/lower/src'/f.name).read_text() for f in lower.glob('*.rs') if (Path(os.environ['RUST_TREE'])/'contract/lower/src'/f.name).exists())))
        wire+='\nfn static_word(s:&[u8])->&\'static str{match s{'+''.join('b"'+w+'"=>"'+w+'",' for w in sorted(words))+'_=>panic!("unknown id {:?}",s)}}'
    (lower/'controls_wire.rs').write_text('#![allow(unused)]\n'+wire)
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod controls_wire;\n')
        if probes:
            f.write('#[cfg(test)] mod controls_probes;\n')
            shutil.copy(here.parent/'probes.rs',lower/'controls_probes.rs')
