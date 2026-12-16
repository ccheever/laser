"""Replace the Rust publication clock. Acknowledgements stay opaque at the API."""
from pathlib import Path


def replace(code,start,stop,body):
    a=code.index(start)
    b=code.index(stop,a)
    return code[:a]+body+code[b:]


def apply(code):
    code=code.replace("use super::*;", "use super::*;\nuse draw_k as dk;",1)
    code=replace(code,"struct SceneHead {","pub struct CoreDrawing","")
    code=replace(code,"    scene: Option<SceneHead>,", "    #[cfg(exact_app_calls)]", """    head: std::cell::RefCell<dk::head::host::Session>,
""")
    code=replace(code,"            scene: None,", "            #[cfg(exact_app_calls)]","""            head:std::cell::RefCell::new(head),
""")
    code=code.replace("        Ok(Self {","""        let mut clock=[0;12];
        assert!(dk::ce_drawing_clock(&mut clock,core.view.scene.session()).unwrap());
        let mut head=dk::head::host::Session::new(1).unwrap();
        head.create(0).unwrap();
        assert!(head.store_stamps(0,&clock).unwrap());
        let drawers=Self::bind_drawers(&core.plan,drawers);
        Ok(Self {""",1)
    code=code.replace("drawers: BTreeSet<String>,","drawers: dk::roster::host::Session,")
    code=code.replace("drawers: drawers.iter().map(|name| (*name).to_owned()).collect(),","drawers,")
    code=code.replace("CanvasKey, DrawRecords, SurfaceInputs","CanvasKey, DrawRecords")
    code=replace(code,"                    SurfaceInputs {","                ));",
                 "                    (node,name,names,values),\n")
    code=code.replace("    fn committed_inputs(&mut self) {",(Path(__file__).parent/"roster.rs").read_text()+'''
    fn committed_inputs(&mut self) {
        let drawers=self.drawer_loan();''')
    code=code.replace("        let keys: Vec<(CanvasKey,", "        let drawers=self.drawer_loan();\n        let keys: Vec<(CanvasKey,")
    code=code.replace("&self.core.view.sites.roots, &self.drawers","&self.core.view.sites.roots, &drawers")
    code=code.replace("u64::MAX - identity.version","dk::ce_drawing_ticket(identity.version).unwrap()")
    code=code.replace("self.flight.is_some_and(|flight| flight.scene.is_none())",
                      "dk::ce_core_drawing_drawing_only(&self.clock()).unwrap()")
    code=replace(code,"        let Some(shown) = self.shown", "        let verdict = self.core.image_sizes_raw","""        let status=dk::ce_core_drawing_image_sizes(&self.clock(),snapshot.header.session,snapshot.header.revision).unwrap();
        if status!=0 {return Verdict::ALL[status as usize]}
""")
    code=replace(code,"        if !self.core.finish_journal_replay()", "        self.draws.repaint();","""        let finished=self.core.finish_journal_replay();
        let mut clock=self.clock();
        if !dk::ce_core_drawing_finish_journal_replay(&mut clock,finished).unwrap(){return false}
        self.keep_clock(&clock);
""")
    code=replace(code,"    fn scene_generation", "    fn settle_canvas","""    fn inner_ack(head:&mut dk::head::host::Session)->Acknowledgement {
        let mut words=[0;3];
        assert!(head.acknowledgement(0,&mut words).unwrap());
        Acknowledgement::new(words[0],words[1],words[2] as u32)
    }

""")
    code=replace(code,"        if shown.session ==", "    fn clock(&self)", """        let action=dk::ce_drawing_ack(&self.clock(),shown.session,shown.revision,shown.generation,false).unwrap();
        let result=match action>>32 {
            1=>return Ok(T::default()),
            2=>T::default(),
            3=>settle(&mut self.core,Self::inner_ack(self.head.get_mut()))?,
            _=>return Err(Verdict::ALL[action as usize]),
        };
        let mut clock=self.clock();
        assert_eq!(dk::ce_core_drawing_acknowledge_canvas(&mut clock,shown.revision,0).unwrap(),0);
        self.keep_clock(&clock);
        Ok(result)
    }

""")
    code=replace(code,"        let (x, y, width, height)", "        let p3 = self", """        let px=|n|f32::from_bits(dk::ce_drawing_coordinate(n).unwrap());
        let content=DrawBox{x:px(layout.rect.x),y:px(layout.rect.y),
            width:px(layout.rect.width),height:px(layout.rect.height)};
        let ink=dk::ce_drawing_ink(layout.text.paired_ink(),layout.text.colour(),
            self.core.platform_dark(),layout.color,layout.dark).unwrap();
        let colour=ink.checked_sub(1<<32).map(|n|(n as u32).to_be_bytes());
""")
    code=replace(code,"                    if b.kind !=", "                })\n            });", """                    let code=self.core.plan.read_code(self.core.plan.code(b.expr)).0;
                    let sid=dk::ce_drawing_space(b.kind==exact_plan::BindingKind::Prop,
                        u32::from(b.id),exact_core_plan::vocab::PropId::ColorSpace as u32,code).unwrap();
                    sid.checked_sub(1).is_some_and(|id|dk::ce_drawing_p3(
                        self.core.plan.str(exact_plan::StrId(id as u32)).as_bytes()).unwrap())
""")
    code=replace(code,"        if identity.session !=", "        let key = (identity.node", """        let status=dk::ce_core_drawing_deliver(true,self.core.view.scene.session(),identity.session,
                identity.incarnation==*self.incarnation.stamp()).unwrap();
        if status!=0 {return self.core.record_external_delivery(ticket,Verdict::ALL[status as usize])}
""")
    code=replace(code,"            if verdict == Verdict::Idle", "    #[cfg(debug_assertions)]\n    pub fn draw_counts","""            match dk::ce_drawing_drain(verdict as u32).unwrap(){
                0=>return Ok(()),
                1=>continue,
                _=>return Err(verdict),
            }
        }
    }

""")
    code=replace(code,"        let translate =", "        let verdict = self.core.run();",
                 (Path(__file__).parent/"event.rs").read_text())
    code=replace(code,"        let verdict = self.core.resize_viewport_posted(viewport);","    }\n}\n\nimpl",
                 (Path(__file__).parent/"posted.rs").read_text())
    code=code.replace("if verdict == Verdict::Accepted {\n            self.committed_inputs();",
                      "if dk::actions::ce_drawing_commit(false, verdict as u32).unwrap() {\n            self.committed_inputs();")
    code=code.replace("                self.committed_inputs();\n                verdict",
                      "                if dk::actions::ce_drawing_commit(true,verdict as u32).unwrap() {self.committed_inputs()}\n                verdict")
    code=replace(code,"                if cap.info().session ==", "                let verdict = self.core.deliver", """                let status=dk::ce_core_drawing_deliver(false,self.core.view.scene.session(),
                    cap.info().session,incarnation==self.incarnation.stamp()).unwrap();
                if status!=0 {return self.core.record_external_delivery(cap.info().ticket,Verdict::ALL[status as usize])}
""")
    code=code.replace("let verdict = self.core.deliver(cap, reply);","""
                self.core.sync_auth_fence();
                let verdict=match dk::actions::ce_drawing_data(DATA as u32,SELECT,0,
                        cap.info().session==self.core.view.scene.session()).unwrap() {
                    1=>DataPath::deliver_reply(&mut self.core,cap,reply),
                    2=>Verdict::UnknownCapability,
                    _=>unreachable!(),
                };""")
    code=code.replace("self.core\n            .take_work()", """match dk::actions::ce_drawing_data(DATA as u32,SELECT,8,true).unwrap(){
            1=>self.core.released_http(),6=>Vec::new(),_=>unreachable!(),
        }""")
    code=code.replace("self.core.take_cancelled()", """match dk::actions::ce_drawing_data(DATA as u32,SELECT,10,true).unwrap(){
            1=>self.core.cancelled_work(),6=>Vec::new(),_=>unreachable!(),
        }""")
    code=code.replace("self.core.deadline()", """match dk::actions::ce_drawing_data(DATA as u32,SELECT,4,true).unwrap(){
            1=>self.core.issued_deadline(),5=>None,_=>unreachable!(),
        }""")
    code=replace(code,"        let flight = match self.check_ack", "        self.draws.repaint();\n        Verdict::Accepted", """        let action=dk::ce_drawing_ack(&self.clock(),shown.session,shown.revision,shown.generation,true).unwrap();
        let status=match action>>32 {
            2=>Verdict::Accepted,
            3=>self.core.refuse(Self::inner_ack(self.head.get_mut())),
            _=>return Verdict::ALL[action as usize],
        };
        let mut clock=self.clock();
        let rc=dk::ce_core_drawing_refuse_canvas(&mut clock,shown.revision,status as u32).unwrap();
        self.keep_clock(&clock);
        if rc!=0 {return Verdict::ALL[rc as usize]}
""")
    code=replace(code,"        if self.flight.is_some()", "        let h = scene.header;\n        Ok(Some(CanvasPublication",
                 (Path(__file__).parent/"publish.rs").read_text())
    code=code.replace("if self.is_suspended() {","if !dk::ce_lifecycle_take_draws(self.is_suspended()).unwrap() {")
    return code.replace("if verdict == Verdict::Accepted {\n            self.mark_presented();",
                        "if dk::ce_lifecycle_acknowledge_canvas(verdict as u32).unwrap() {\n            self.mark_presented();")
