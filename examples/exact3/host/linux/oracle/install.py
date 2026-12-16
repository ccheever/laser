import shutil
from pathlib import Path

def install(root, d):
    host=root/"host/linux"
    src=host/"src"
    for path in Path("oracle/adapter").glob("*.rs"):
        target=src/"host" if path.stem in ("typing","pointer") else src
        shutil.copy(path,target)
    text=(src/"host.rs").read_text()
    start=text.index("    /// How far a finger")
    end=text.index("\n}",start)
    text=text[:start]+'    contact: pointer::Contact,'+text[end:]
    start=text.index("            slop: TOUCH_SLOP,")
    end=text.index("            contact: None,",start)+len("            contact: None,")
    text=text[:start]+'            contact: { let mut state=[0;10]; assert!(crate::k::lx_contact_boot(&mut state).unwrap()); state },'+text[end:]
    (src/"host.rs").write_text(text)
    shutil.copy(d/"linux.rs",src/"k.rs")
    with (src/"lib.rs").open("a") as f:
        f.write('\nmod k;\n')
    (host/"build.rs").write_text("""fn main() {
    let dir=std::path::PathBuf::from(std::env::var_os("LX_CHECK_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=LX_CHECK_DIR");
    println!("cargo:rerun-if-changed={}",dir.join("forge").display());
    assert!(std::process::Command::new(dir.join("forge")).status().unwrap().success());
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=lx");
}
""")
    def patch(path, pairs):
        file=src/path
        text=file.read_text()
        for a,b in pairs:
            if a not in text:
                raise ValueError((path,a))
            text=text.replace(a,b)
        file.write_text(text)

    def section(path, start, end, body):
        file=src/path
        text=file.read_text()
        a=text.index(start)
        b=text.index(end,a)
        file.write_text(text[:a]+body+text[b:])

    section("answer.rs","/// The mail of one session", "/// A lock",'''#[path="mail.rs"]
mod mail;
pub(crate) use mail::Mailbox;
''')
    section("answer.rs","impl Mailbox {","/// The answer to one call","")
    patch("answer.rs",[
        ('let message = "the function dropped its answer without giving one".to_string();','''let mut bytes=vec![0;crate::k::lx_abandoned(&mut []).unwrap() as usize];
            crate::k::lx_abandoned(&mut bytes).unwrap();
            let message=String::from_utf8(bytes).unwrap();'''),
        ("given: bool,", "given: [u8;1],"),
        ("given: false,", "given: [0],"),
        ("self.given = true;\n        let reply", "assert_eq!(crate::k::lx_answer(&mut self.given,false,false).unwrap(),1);\n        let reply"),
        ("self.given = true;","assert_eq!(crate::k::lx_answer(&mut self.given,true,false).unwrap(),2);"),
        ("if !self.given {\n            let mut bytes", "if crate::k::lx_answer(&mut self.given,false,true).unwrap()==3 {\n            let mut bytes"),
        ("if !self.given {", "if crate::k::lx_answer(&mut self.given,true,true).unwrap()==4 {"),
    ])
    section("host.rs","            let quiet =","            for arrived",'''            let busy=(!calls.is_empty(),!work.is_empty(),!commands.is_empty(),!mail.is_empty());
''')
    patch("host.rs",[
        ("for _ in 0..64 {","for pass in 0..64 {"),
        ("if quiet && !std::mem::take(&mut self.posted) {",'''let step=crate::k::lx_pass(pass,busy.0,busy.1,busy.2,busy.3,self.posted).unwrap();
            if step==2 { break }
            self.posted=step&4!=0;
            if step==1 {'''),
        ("let most = (content - port).max(0.0);","let most=crate::k::lx_maximum(port,content).unwrap();"),
        ("let next = wanted.clamp(0.0, most);","let next=crate::k::lx_scroll(wanted,most).unwrap();"),
        ("(before + by).clamp(0.0, (content - port).max(0.0)) != before",
         "crate::k::lx_scroll(before+by,crate::k::lx_maximum(port,content).unwrap()).unwrap()!=before"),
        ("arm.time.at_ms <= now_ms","crate::k::lx_due(arm.time.at_ms,now_ms).unwrap()"),
    ])
    section("host.rs","        match (name, word(0))", "\n    }",'''        let arg=word(0);
        match crate::k::lx_command(name.as_bytes(),arg.is_some(),arg==Some("")).unwrap() {
            1=>self.prevented=true,
            2=>self.closed=true,
            3=>{self.engine.close_terminal_modal_silently(arg.unwrap());}
            4=>self.aimed.push((Aimed::Focus,arg.unwrap().to_string())),
            5=>self.aimed.push((Aimed::Reveal,arg.unwrap().to_string())),
            _=>{}
        }''')
    section("host.rs","            let (within, offset)", "            self.scroll_to(scroller, wanted",'''            let wanted=crate::k::lx_reveal(top,height,port_top,port,self.offset(scroller)).unwrap();
''')
    section("host.rs","        match key {\n            Key::Arrow", "        Ok(self.after())",'''        let focus=self.live_focus();
        let tag=match key { Key::Arrow(d)=>d as u32,Key::Ok=>4,Key::Back=>5,Key::Named(_)=>6 };
        match crate::k::lx_strike(tag,repeat,focus.is_some(),focus.is_some_and(|f|self.editable(f)),key==Key::Named("Escape"),!self.companion.open_modals.is_empty()).unwrap(){
            1=>if let Key::Arrow(d)=key {self.step(d);self.settle()?;},
            2=>self.ask_keyboard(focus.unwrap()),
            3=>self.press(focus.unwrap())?,
            4=>return match self.back()?{
                After::Leave if self.leave.as_mut().is_some_and(|leave|leave())=>Ok(After::Stay),
                after=>Ok(after)
            },
            5=>return self.back(),
            _=>{}
        }
''')
    patch("paint.rs",[
        ("((side as f32 - length) / 2.0).max(0.0).round()", "crate::k::lx_center(side,length).unwrap()"),
        ("(from.alpha as f32 * meta.map_or(1.0, |m| m.opacity.clamp(0.0, 1.0))).round() as u32",
         "crate::k::lx_opacity(from.alpha,meta.map_or(1.0,|m|m.opacity)).unwrap()"),
        ('typed.or(published).or(held).unwrap_or("")','match crate::k::lx_field(typed.is_some(),published.is_some(),held.is_some()).unwrap(){1=>typed.unwrap(),2=>published.unwrap(),3=>held.unwrap(),_=>""}'),
    ])
    section("paint.rs","    let (ground, ink) = match disabled", "    let frame = &mut out.frame;",'''    let ground=crate::k::lx_control(disabled,false,alpha).unwrap();
    let ink=crate::k::lx_control(disabled,true,alpha).unwrap();
''')
    # Keep the Rust types that belong to the engine, platform or app.
    # The 13 words are a private K session loan. Rust never reads a slot.
    host_rs=src/"host.rs"
    text=host_rs.read_text()
    import re
    fields="calls_asked|size|unshown|focus|prevented|posted|closed|stale|typing|modifiers|ring"
    a=text.index("    calls_asked: u64,")
    b=text.index("\n}",a)
    body=re.sub(r"^    (?:"+fields+r"): .*\n?", "",text[a:b],flags=re.M)
    body=re.sub(r"^    ///.*\n?", "",body,flags=re.M)
    text=text[:a]+"    session: [u64;13],\n"+body+text[b:]
    a=text.index("            calls_asked: 0,")
    b=text.index("            contact:",a)
    body=re.sub(r"^            (?:"+fields+r")(?:: .*)?,?\n", "",text[a:b],flags=re.M)
    text=text[:a]+"""            session: {
                let mut s=[0;13];
                assert!(crate::k::lx_boot(&mut s,size.0,size.1).unwrap());
                s
            },
"""+body+text[b:]
    host_rs.write_text(text)
    # K owns the table of outstanding calls; Rust keeps each capability
    # in the slot K names.
    patch("host.rs",[
        ("    asked: HashMap<u64, Capability>,","    asked: Vec<Option<Capability>>,\n    asked_ids: Vec<u64>,"),
        ("            asked: HashMap::new(),","            asked: Vec::new(),\n            asked_ids: vec![0; 8],"),
        ("        self.asked.len()","        crate::k::lx_call_count(&self.asked_ids).unwrap() as usize"),
    ])
    section("host.rs","        self.stale = false;", "            self.engine.acknowledge",'''        let mut receipt=[0u64];
        if crate::k::lx_present(&mut self.session,&mut receipt).unwrap()==1 {
            let revision=receipt[0];
''')
    section("host.rs","        self.calls_asked += 1;", "        let mut reader",'''        let id=crate::k::lx_ask(&mut self.session).unwrap();
        assert_ne!(id,0);
        let slot=loop {
            let status=crate::k::lx_call_put(&mut self.asked_ids,id).unwrap();
            match status>>32 {
                0=>break status as usize,
                1=>self.asked_ids.resize((status as u32 as usize).max(2*self.asked_ids.len()),0),
                _=>panic!("call table"),
            }
        };
        if self.asked.len()<slot { self.asked.resize_with(slot,|| None); }
        self.asked[slot-1]=Some(call.capability.clone());
        let answer=Answer::to(id,self.mailbox.clone());
''')
    section("host.rs","        let field = self.focus.filter", "        paint_with(",'''        let focus=self.focus();
        let indicators=crate::k::lx_indicators(&self.session,focus.is_some_and(|f|self.editable(f)),!crate::k::lx_pad(&self.session).unwrap()).unwrap();
''')
    patch("host.rs",[
        ("self.focus.filter(|_| self.ring).or(field)", "focus.filter(|_|indicators&1!=0)"),
        ("field.filter(|_| self.keys == Keys::Keyboard)", "focus.filter(|_|indicators&2!=0)"),
        ("self.focus = Some(node);\n        self.ring = true;\n        self.stale = true;",
         "crate::k::lx_focus_by(&mut self.session,4294967296+node as u64,2).unwrap();"),
        ("self.focus = Some(node);","self.set_focus(Some(node));"),
        ("self.focus = None;","crate::k::lx_focus_by(&mut self.session,0,3).unwrap();"),
        ("self.focus = node;\n        self.stale = true;", "crate::k::lx_focus_by(&mut self.session,node.map_or(0,|n|4294967296+n as u64),0).unwrap();"),
        ("        self.focus\n    }","        let v=crate::k::lx_focus(&self.session).unwrap();\n        (v!=0).then_some(v as u32)\n    }"),
        ("self.focus.", "self.focus()."),
        ("self.focus\n", "self.focus()\n"),
        ("self.size = size;","crate::k::lx_resize(&mut self.session,size.0,size.1).unwrap();"),
        ("        self.size\n", "        let v=crate::k::lx_size(&self.session).unwrap();\n        (v as u32,(v>>32) as u32)\n"),
        ("size: self.size,", "size: self.size(),"),
        ("self.unshown.is_some()", "crate::k::lx_pending(&self.session).unwrap()"),
        ("self.unshown.is_none()", "!crate::k::lx_pending(&self.session).unwrap()"),
        ("self.unshown = Some(revision.header.revision);","assert!(crate::k::lx_revision(&mut self.session,revision.header.revision).unwrap());"),
        ("self.typing = None;", "crate::k::lx_keyboard(&mut self.session,0).unwrap();"),
        (".as_mut().filter(|_| self.typing.is_none())", ".as_mut()"),
        ("self.typing = Some(field);","if !crate::k::lx_keyboard(&mut self.session,4294967296+field as u64).unwrap(){return}"),
        ("crate::k::lx_pass(pass,busy.0,busy.1,busy.2,busy.3,self.posted)", "crate::k::lx_finish_pass(&mut self.session,pass,busy.0,busy.1,busy.2,busy.3)"),
        ("            self.posted=step&4!=0;\n",""),
        ("self.stale = true;\n        self.posted = true;", "crate::k::lx_changed(&mut self.session,true).unwrap();"),
        ("self.stale |= self.given.len() != before;","if self.given.len()!=before {crate::k::lx_changed(&mut self.session,false).unwrap();}"),
        ("self.stale = true;", "crate::k::lx_changed(&mut self.session,false).unwrap();"),
        ("        self.stale\n","        crate::k::lx_stale(&self.session).unwrap()\n"),
        ("self.prevented = false;", "crate::k::lx_flags(&mut self.session,0).unwrap();"),
        ("1=>self.prevented=true,\n            2=>self.closed=true,", "op @ (1|2)=>{crate::k::lx_flags(&mut self.session,op).unwrap();},"),
        ("self.prevented || self.closed","crate::k::lx_consumed(&self.session,true).unwrap()"),
        ("match self.closed", "match crate::k::lx_consumed(&self.session,false).unwrap()"),
    ])
    section("paint.rs","        let mut children = item.children.clone();","            node(view, out, child",'''        let ranks:Vec<u64>=item.children.iter().map(|&c|
            snapshot.row::<PaintOrder>(c).map_or(0,|(order,_)|order.rank as u64)).collect();
        let mut order=vec![0;ranks.len()];
        assert!(crate::k::lx_children(&ranks,&mut order).unwrap());
        for at in order {
            let child=item.children[at as usize];
''')
    section("paint.rs","            let most = (content - record.height)", "            out.scrollers.push",'''            let offset=crate::k::lx_paint_offset(view.scroll.get(&id).copied().unwrap_or_default(),record.height,content).unwrap();
''')
    patch("paint.rs",[
        ("snapshot.navigation_covered(id) || (!in_dialog && is_dialog(meta))",
         "!crate::k::lx_visible_node(snapshot.navigation_covered(id),in_dialog,is_dialog(meta)).unwrap()"),
        ("if kind.drawn_by_role() && !delegated {",'''let actions=crate::k::lx_paint_actions(kind.drawn_by_role(),kind==Kind::Text,delegated,
            record.flags & (flag::PRESSABLE|flag::EDITABLE|flag::FOCUSABLE)!=0,snapshot.inert(id),record.flags&flag::SCROLLS!=0).unwrap();
    if actions&1!=0 {'''),
        ("else if kind == Kind::Text && !delegated", "else if actions&2!=0"),
        ("let reachable = flag::PRESSABLE | flag::EDITABLE | flag::FOCUSABLE;",""),
        ("record.flags & reachable != 0 && !snapshot.inert(id)", "actions&4!=0"),
        ("if !kind.drawn_by_role()", "if actions&8!=0"),
        ("if record.flags & flag::SCROLLS != 0", "if actions&16!=0"),
        ("rx.round() as i32, ry.round() as i32","crate::k::lx_round_edge(rx.to_bits()).unwrap(),crate::k::lx_round_edge(ry.to_bits()).unwrap()"),
        ("w.round() as i32","crate::k::lx_round_edge(w.to_bits()).unwrap()"),
        ("below.origin.1 -= offset.round();","below.origin.1-=f32::from_bits(crate::k::base_roundf(offset.to_bits()).unwrap());"),
    ])
    section("host.rs","        let presses = matches!", "        let declares",'''        if !crate::k::lx_shortcut_allowed(key.as_bytes(),held.mask(),self.focus().is_some_and(|n|self.button(n))).unwrap(){return None;}
''')
    section("host.rs","            chords\n                .split_ascii_whitespace()", "\n        };",'''            crate::k::lx_declares(chords.as_bytes(),key.as_bytes(),held.mask()).unwrap()''')
    section("host.rs","        chords.unwrap_or(\"\").split_ascii_whitespace()", "\n    }",'''        names.into_iter().any(|name|crate::k::lx_declares(chords.unwrap_or("").as_bytes(),name.as_bytes(),0).unwrap())''')
    section("host.rs","            let takes =\n", "\n        };",'''            let meta=self.companion.nodes.get(&node);
            crate::k::lx_stop(flags&flag::DISABLED!=0,flags&flag::FOCUSABLE!=0,flags&flag::EDITABLE!=0,
                meta.is_some_and(|m|m.negative_tab_index),keyed,
                !keyed && meta.is_some_and(|m|self.keyed(m.aria_keyshortcuts.as_deref()))).unwrap()''')
    patch("host.rs",[("use crate::keys::{chord_matches, Held, Key, Keys};","use crate::keys::{Held, Key, Keys};")])
    section("host.rs","            while self.engine.run()", "            let step=crate::k::lx_finish_pass",'''            let mut phase=0;
            let mut idle=false;
            let mut busy=(false,false,false,false);
            let mut calls=Vec::<exact_engine_api::Call<Capability>>::new().into_iter();
            let mut mail=Vec::new().into_iter();
            let mut work=Vec::new().into_iter();
            let mut commands=Vec::new().into_iter();
            loop {
                phase=crate::k::lx_turn(phase,idle,calls.len()!=0,mail.len()!=0,work.len()!=0,commands.len()!=0).unwrap();
                match phase {
                    0=>break,
                    1=>idle=self.engine.run()==Verdict::Idle,
                    2=>{
                        let released:Vec<_>=self.engine.released_calls();
                        calls=released.into_iter();
                        work=self.engine.take_work().into_iter();
                        commands=self.engine.drain_terminal_commands().into_iter();
                        busy=(calls.len()!=0,work.len()!=0,commands.len()!=0,false);
                    }
                    3=>self.ask(&calls.next().unwrap()),
                    4=>{
                        mail=self.mailbox.take().into_iter();
                        busy.3=mail.len()!=0;
                    }
                    5=>match mail.next().unwrap() {
                        Mail::Called(call,reply)=>{
                            let slot=crate::k::lx_call_take(&mut self.asked_ids,call).unwrap();
                            if let Some(capability)=(slot>>32==1).then(|| self.asked[slot as u32 as usize-1].take()).flatten() {
                                self.engine.deliver(&capability,Reply::Called(reply));
                            }
                        }
                        Mail::Typed(field,text)=>{
                            crate::k::lx_keyboard(&mut self.session,0).unwrap();
                            if let Some(text)=text { self.type_text(field,text); }
                        }
                    },
                    6=>{
                        let item=work.next().unwrap();
                        let reply=self.http.fetch(&item.method,&item.url,&item.body);
                        self.engine.deliver(&item.capability,reply);
                    }
                    7=>{
                        let (name,arguments)=commands.next().unwrap();
                        self.command(&name,&arguments);
                    }
                    8=>self.take()?,
                    _=>unreachable!(),
                }
            }
''')
    section("paint.rs","    let (mut texts, mut stack)", "\n}",'''    let mut stack=vec![control];
    let mut depth=1;
    let mut bytes=Vec::new();
    let mut cursor=0u64;
    loop {
        let next=crate::k::lx_label_next(&stack,depth).unwrap();
        if next==0 { break }
        let id=next as u32;
        if let Some((_,text))=snapshot.row::<Text>(id) {
            let room=(cursor as u32).checked_add(u32::from(cursor!=0)).and_then(|n|n.checked_add(text.len().try_into().ok()?)).expect("label exceeds portable size");
            bytes.resize(room as usize,0);
            cursor=crate::k::lx_label_part(cursor,text.as_bytes(),&mut bytes).unwrap();
            assert_ne!(cursor,u64::MAX);
        }
        let children=snapshot.item(id).map_or(&[][..],|item|&item.children[..]);
        let room=depth.checked_add(children.len().try_into().unwrap()).expect("frontier exceeds portable size");
        stack.resize(room as usize,0);
        depth=crate::k::lx_label_push(&mut stack,depth,children).unwrap();
        assert_ne!(depth,u32::MAX);
    }
    bytes.truncate(cursor as u32 as usize);
    String::from_utf8(bytes).unwrap()''')
    patch("paint.rs",[
        ("    if actions&8!=0 {","    let mut order=Vec::new();\n    let mut below=from;\n    if actions&8!=0 {"),
        ("let mut below = Inherited {","below = Inherited {"),
        ("let mut order=vec![0;ranks.len()];","order.resize(ranks.len(),0);"),
    ])
    section("paint.rs","        for at in order {","\n}\n\nfn corners",'''    }
    for pos in 0.. {
        let action=crate::k::lx_walk(&order,pos,view.focus==Some(id)).unwrap();
        match action>>32 {
            0=>break,
            1=>node(view,out,item.children[action as u32 as usize],below,in_dialog,native),
            2=>out.frame.invert(rect,radii,from.clip),
            _=>unreachable!(),
        }
    }''')
    section("answer.rs","        let encoded = value.map(", "        self.fail_or(encoded,",'''        let encoded = value.map(mail::encode);
''')
    section("paint.rs","    let frame = &mut out.frame;", "\n}\n\n/// A field",'''    let (role,shown,empty,progress) = match kind {
        Kind::Field=>{
            let meta=view.companion.nodes.get(&id);
            let value=field_value(view.snapshot,view.companion,view.typed,id);
            let placeholder=meta.and_then(|m|m.placeholder.as_deref()).unwrap_or("");
            let mut bytes=vec![0;value.len().max(placeholder.len())];
            let n=crate::k::lx_display(value.as_bytes(),placeholder.as_bytes(),meta.is_some_and(|m|m.secure),&mut bytes).unwrap();
            bytes.truncate(n as usize);
            (1,String::from_utf8(bytes).unwrap(),value.is_empty(),None)
        }
        Kind::Progress=>{
            let row=view.snapshot.row::<Authored>(id).map(|(row,_)|*row);
            (2,String::new(),false,row.filter(|r|r.state&state::VALUED!=0).map(|r|r.value as u32))
        }
        _=>(0,label(view.snapshot,id),false,None),
    };
    let mut d=[0;9];
    let op=crate::k::lx_face(role,&rect.values(),ink,alpha,empty,view.caret==Some(id),
        progress.is_some(),progress.unwrap_or(0),font::width(&shown),&mut d).unwrap();
    assert_ne!(op,u32::MAX);
    let radii=[(d[0],d[0]);4];
    let frame=&mut out.frame;
    frame.fill(rect,radii,clip,ground);
    frame.border(rect,radii,[1;4],[ink;4],clip);
    let inside=match d[4] {
        0 if op&1==0=>clip,
        0=>clip.within(rect),
        x=>clip.within(rect.inset([1,x,1,x])),
    };
    if op&1!=0 {frame.text(&shown,d[1],d[2],1,inside,d[3] as u32);}
    if op&2!=0 {frame.fill(Rect{x:d[5],y:d[6],w:d[7],h:d[8]},SQUARE,inside,ink);}
    radii''')
    section("paint.rs","    let size = size.or(", "    let white_space",'''    let title=snapshot.row::<Heading>(id).map(|(heading,_)|heading.size);
    let metrics=crate::k::lx_paragraph(size.is_some(),title.is_some(),size.unwrap_or_default().to_bits(),
        title.unwrap_or_default().to_bits(),rect.w).unwrap();
    let scale=(metrics>>32) as u32;
''')
    patch("paint.rs",[
        ("let limit = rect.w.max(0) as u32 / scale;","let limit=metrics as u32;"),
        ("const CONTROL_RADII: Radii = [(3, 3); 4];\nconst FIELD_PAD: i32 = 3;",""),
    ])
    section("paint.rs","        let spare = rect.w","        frame.text(line,",'''        let pos=crate::k::lx_line_position(line.as_bytes(),rect.x,rect.y,rect.w,scale,index.try_into().unwrap(),alignment as u32).unwrap();
        let (left,top)=(pos as i32,(pos>>32) as i32);
''')
    section("host.rs","        let mut held: Vec<&str> = nodes.", "            if let Some(picture) = pictures(source)",'''        let held:Vec<_>=nodes.filter_map(|m|m.image_source.as_deref()).collect();
        let mut bytes=Vec::new();
        let mut ends=vec![0];
        for name in &held {
            bytes.extend_from_slice(name.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        let mut ids=vec![0;held.len()];
        let n=crate::k::lx_sources(&bytes,&ends,&mut ids).unwrap();
        assert_ne!(n,u32::MAX);
        ids.truncate(n as usize);
        let before=self.given.len();
        self.given.retain(|source,_|crate::k::lx_keep_picture(&bytes,&ends,&ids,source.as_bytes()).unwrap());
        if self.given.len()!=before {crate::k::lx_changed(&mut self.session,false).unwrap();}
        for i in ids {
            let source=held[i as usize];
''')
