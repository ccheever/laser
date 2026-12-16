def patch(data,replace):
    data=replace(data,'        if let Err(reason) = start(report.clone()) {','        Some(Self {','''        let mut stamps=Some(stamps);
        let mut failure=start(report.clone()).err();
        let started=failure.is_none();
        let mut sample=None;
        for step in 0.. {
            match ash::ash_launch(step,started).unwrap() {
                0=>break,
                1=>sample=Some(stamps.take().unwrap()()),
                2=>{let (wall,input)=sample.unwrap();main.lifecycle(Lifecycle::Destroy,wall,input);},
                3=>report(Err(failure.take().unwrap())),
                4=>return None,
                _=>unreachable!()
            }
        }
''')
    data=replace(data,'    fn publish_facts(', '    pub fn changed(','''    fn roles(&self,token:i64)->u32 {
        let present=self.created.is_some() as u32+2*self.window.is_some() as u32;
        ash::ash_roles(token,self.created.unwrap_or(0),self.window.unwrap_or(0),present).unwrap()
    }
    fn publish_facts(&mut self,token:i64,reported:RawViewFacts,at_ns:u64)->bool {
        let roles=self.roles(token);
        let holder=&self.holders[&token];
        let ok=match ash::ash_report(roles,false,false).unwrap() {
            1=>self.main.publish_window(&holder.id,reported,at_ns),
            2=>self.main.update_facts(&holder.id,reported),
            _=>return false
        };
        match ash::ash_report(roles,true,ok).unwrap() {
            0=>return false,
            4=>self.window=self.created.take(),
            3=>{},
            _=>unreachable!()
        }
        self.last_accepted_extent=holder.extent;
        self.reported=reported;
        true
    }
    pub fn created(&mut self,token:i64,window:Option<W>,(wall,input):(u64,u64)) {
        let mut id=None;
        let mut action=ash::ash_created(self.report.is_some(),window.is_some(),0).unwrap();
        if action==1 {
            let stage=match self.main.stage_window(window.unwrap(),wall,input) {
                Ok(pin)=>{id=Some(pin);1},
                Err(WindowRefusal::Closed)=>2,
                Err(WindowRefusal::Capacity)=>3
            };
            action=ash::ash_created(true,true,stage).unwrap();
        }
        match action {
            0=>return,
            2=>{
                self.holders.insert(token,Holder{id:id.unwrap(),extent:[0;2]});
                self.created=Some(token);
                return
            },
            3=>{self.main.lifecycle(Lifecycle::Destroy,wall,input);self.created=None},
            4=>{},
            _=>unreachable!()
        }
        let message:Vec<u8>=(0..).map(|i|ash::ash_reason(action==4,i).unwrap())
            .take_while(|&x|x!=256).map(|x|x as u8).collect();
        self.report.take().unwrap()(Err(String::from_utf8(message).unwrap()));
    }

''')
    data=data.replace('self.created != Some(token) && self.window != Some(token)','self.roles(token)==0')
    data=replace(data,'        if reported.derive().is_none() {','        Ok(())','''        match ash::ash_resize(reported.derive().is_some(),holder.extent!=previous,self.insets_observed).unwrap() {
            0=>{},
            1=>{self.publish_facts(token,reported,at_ns);},
            2=>return Err(ExtentRefusal::Projection),
            3=>{self.main.invalidate_facts(&holder.id);return Err(ExtentRefusal::Projection)},
            _=>unreachable!()
        }
''')
    data=data.replace('if self.created == Some(token) {','if self.roles(token)&1!=0 {')
    data=data.replace('if self.window == Some(token) {','if self.roles(token)&2!=0 {')
    data=replace(data,'        if !completed_holder &&','        // Extents come only', '''        let valid=reported.derive().is_some();
        let active=self.window.is_some_and(|t|!self.holders[&t].id.completed());
        match ash::ash_fallback(completed_holder,refused_projection,valid,self.main.is_closed(),active).unwrap() {
            0=>return Ok(()),
            1=>return Err(InsetRefusal::Projection),
            2=>{},
            3=>self.main.update_input_density(density),
            _=>unreachable!()
        }
''')
    data=replace(data,'        let holder = self.holders.remove(&token)?;', '    pub fn insets(', """        let roles=self.roles(token);
        let mut holder=None;
        let mut op=ash::ash_destroy(0,roles,false).unwrap();
        loop {
            match op {
                0=>return None,
                1=>holder=self.holders.remove(&token),
                2=>self.created=None,
                3=>self.window=None,
                4=>return Some(self.main.surface_destroyed(&holder.unwrap().id,at_ns)),
                _=>unreachable!()
            }
            op=ash::ash_destroy(op,roles,holder.is_some()).unwrap();
        }
    }

""")
    data=replace(data,'    insets_observed: bool,','\n}', '    surface: ash::AshSurface,')
    data=replace(data,'            insets_observed: false,','            reported: RawViewFacts', """            surface: {
                let mut state=ash::AshSurface{width:0,height:0,observed:false};
                ash::ash_surface(&mut state,0,0,0).unwrap();
                state
            },
""")
    data=data.replace('self.last_accepted_extent=holder.extent;', 'ash::ash_surface(&mut self.surface,1,holder.extent[0],holder.extent[1]).unwrap();')
    data=data.replace('self.last_accepted_extent;', '[self.surface.width,self.surface.height];')
    data=data.replace('self.insets_observed=true;', 'ash::ash_surface(&mut self.surface,2,0,0).unwrap();')
    data=data.replace('self.insets_observed = true;', 'ash::ash_surface(&mut self.surface,2,0,0).unwrap();')
    data=data.replace('self.insets_observed','self.surface.observed')
    data=data.replace('for token in [self.created, self.window].into_iter().flatten() {', """let (staged,live)=(self.created,self.window);
        let mut cursor=0;
        loop {
            cursor=ash::ash_visit(cursor,staged.is_some(),live.is_some()).unwrap();
            let token=match cursor {1=>staged.unwrap(),2=>live.unwrap(),0=>break,_=>unreachable!()};""")
    return data
