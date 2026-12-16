from pathlib import Path

def stage(engine):
    import runpy
    folder=Path(__file__).parent
    runpy.run_path(str(folder/"owner.py"))["build"]()
    runpy.run_path(str(folder/"owner.py"))["build_payload"]()
    link=engine.parent/"build.rs"
    if not link.exists():
        link.write_text('fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
    page=engine/"lines.rs"
    s=page.read_text()
    def replace(old,new):
        nonlocal s
        assert old in s,old
        s=s.replace(old,new)
    def edit(a,b,value):
        nonlocal s
        i=s.index(a)
        s=s[:i]+value+s[s.index(b,i):]
    edit("    regular_buf: Vec<usize>,","    scan: Option<Scan>","")
    edit("    regular: Vec<usize>,","}\nimpl LineJob","    choices: Selection,\n")
    replace("            let mut segment =", "            let mut choices=selection_open();\n            let mut segment =")
    edit("                if let Some(b) = available.iter()", "                    segment = b",
         (folder/"adapter/intervals.rs").read_text())
    replace("                        self.render = Some(Render {", """                        assert!(choices.push(0,next as u32,false).unwrap());
                        assert_eq!(choices.seal(0).unwrap(),1);
                        self.render = Some(Render {""")
    edit("                            choices: vec![next],","                            attempt:", "                            choices,\n")
    edit("            let mut regular = core::mem::take", "            self.scan = Some(Scan", "")
    replace("                regular,\n                emergency,", "                choices,")
    replace("!scan.regular.is_empty() || !scan.emergency.is_empty()", "scan.choices.any(0).unwrap()")
    edit("                    // A line's candidates","                    if stop {",
         "                    assert!(scan.choices.push(0,i as u32,emergency).unwrap());\n")
    edit("        let (choices, mut earlier) =", "        self.render = Some(Render", "        let mut choices=scan.choices;\n")
    replace("choices.len().try_into().unwrap()", "choices.seal(0).unwrap()")
    replace("            choices,\n            earlier,", "            choices,")
    edit("    choices: Vec<usize>,", "    attempt: engine_k", "    choices: Selection,\n")
    replace("render.choices[index]", "render.choices.choice(0,index as u32).unwrap() as usize")
    replace("let finished=self.render.take().unwrap();", "let mut finished=self.render.take().unwrap();")
    replace("finished.choices[index]", "finished.choices.choice(0,index as u32).unwrap() as usize")
    replace("render.earlier.len().try_into().unwrap()", "render.choices.earlier(0).unwrap()")
    replace("render.choices=core::mem::take(&mut render.earlier);","assert!(render.choices.switch_queue(0).unwrap());")
    replace("self.regular_buf=finished.choices;","")
    replace("self.emergency_buf=finished.earlier;","")
    replace("let mut out = vec![];", "let mut out = LineBatch::new();")
    replace("        out\n    }\n}\n#[derive(Clone, Copy, Debug)]\nstruct TabStop", "        out.finish()\n    }\n}\n#[derive(Clone, Copy, Debug)]\nstruct TabStop")
    replace("best_line: Option<Line>", "best_line: Option<LineBatch>")
    replace("render.best_line=Some(line)", """{
                    let mut cached=LineBatch::new();
                    cached.push(line);
                    render.best_line=Some(cached);
                }""")
    replace("let line=render.best_line.take().unwrap();","let line=render.best_line.take().unwrap().pop().unwrap();")
    edit("        b: BreakPoint,\n        indent: f64,\n        caps:", "        indent: f64,\n        caps:",
         "        view: &mut te_payload::host::Session,\n")
    edit("        if b.byte() < self.flow.text.len()", "            let joining =",
         (folder/"adapter/segment.rs").read_text())
    replace("            let seg_end = run_end.min(fit_end);", "")
    replace("pub(super) struct Measure {","pub(super) struct Measure {\n    discretionary: Discretionaries,")
    replace("            settled: start,", "            discretionary: Discretionaries::from_prepared(p),\n            settled: start,")
    s+="\n"+(folder/"adapter/payload.rs").read_text()
    page.write_text(s+"\n"+(folder/"adapter/session.rs").read_text())

    balance=engine/"lines/balance.rs"
    s=balance.read_text()
    replace("let mut lines = Vec::new();", "let mut lines = LineBatch::new();")
    replace("Poll::Ready(None) => return lines,", "Poll::Ready(None) => return lines.finish(),")
    balance.write_text(s)
