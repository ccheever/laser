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
    text=text[:start]+'            contact: [0,0,0,0,0,0,0,0,0,TOUCH_SLOP.to_bits() as u64],'+text[end:]
    (src/"host.rs").write_text(text)
    shutil.copy(d/"linux.rs",src/"k.rs")
    with (src/"lib.rs").open("a") as f:
        f.write('\nmod k;\n')
    (host/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}");println!("cargo:rustc-link-lib=static=lx");}\n'.replace('{}',str(d)))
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

    patch("answer.rs",[
        ("given: bool,", "given: [u8;1],"),
        ("given: false,", "given: [0],"),
        ("self.given = true;\n        let reply", "assert_eq!(crate::k::lx_answer(&mut self.given,false,false).unwrap(),1);\n        let reply"),
        ("self.given = true;","assert_eq!(crate::k::lx_answer(&mut self.given,true,false).unwrap(),2);"),
        ("if !self.given {\n            let message", "if crate::k::lx_answer(&mut self.given,false,true).unwrap()==3 {\n            let message"),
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
        ("i64::from(inside.w) * i64::from(row.value.min(1_000_000)) / 1_000_000", "crate::k::lx_progress(inside.w,row.value as u32).unwrap()"),
        ("within.x - (end + 1 - within.w).max(0) * i32::from(caret)", "crate::k::lx_caret(within.x,within.w,end,caret).unwrap()"),
        ('typed.or(published).or(held).unwrap_or("")','match crate::k::lx_field(typed.is_some(),published.is_some(),held.is_some()).unwrap(){1=>typed.unwrap(),2=>published.unwrap(),3=>held.unwrap(),_=>""}'),
    ])
    section("paint.rs","    let (ground, ink) = match disabled", "    let frame = &mut out.frame;",'''    let ground=crate::k::lx_control(disabled,false,alpha).unwrap();
    let ink=crate::k::lx_control(disabled,true,alpha).unwrap();
''')
    section("paint.rs","        let spare = rect.w", "        let top = rect.y",'''        let left=crate::k::lx_left(rect.x,rect.w,font::width(line.trim_end()),scale,alignment as u32).unwrap();
''')
