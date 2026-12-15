    pub fn apply(&mut self,event:Event)->Result<(),String>{
        let (kind,on,w,h)=match &event{
            Event::Size([w,h],_)=>(1,false,*w,*h),
            Event::Visible(on)=>(2,*on,0,0),
            Event::Period(_)=>(3,false,0,0),
            Event::Redraw=>(4,false,0,0),
            Event::Message(..)=>(5,false,0,0),
            Event::Serve=>(6,false,0,0),
            Event::Close=>(7,false,0,0),
            Event::Suspend(on)=>(8,*on,0,0),
            Event::Pointer(..)=>(9,false,0,0),
            _=>(10,false,0,0)
        };
        let flags=u32::from(self.on.minimised)|(u32::from(self.on.covered)<<1)
            |(u32::from(self.on.suspended)<<2)|(u32::from(self.on.closed)<<3);
        let next=gn::gn_apply(flags,kind,w,h,on,self.is(Seed::PointerBeforeSize),self.is(Seed::InputDropped)).unwrap();
        self.on.minimised=next&1!=0;
        self.on.covered=next&2!=0;
        self.on.suspended=next&4!=0;
        self.on.closed=next&8!=0;
        match event{
            Event::Size(pixels,scale) if next&16!=0=>self.on.size=Some((pixels,scale)),
            Event::Period(period) if next&32!=0=>self.on.period=period,
            Event::Message(topic,payload) if next&64!=0=>{
                let tick=self.session.next_tick().unwrap_or(exact_game_core::Tick(0));
                self.session.input(exact_game_core::InputEvent{
                    at:tick,player:exact_game_core::Player(0),
                    kind:exact_game_core::InputKind::Message(exact_game_core::Inbound{topic,payload}),
                })?;
                self.session.wake();
            }
            _ if next&128!=0=>self.serve()?,
            _ if next&256!=0=>{
                if let Some((_,consumer))=&mut self.consumer{consumer.suspend(on)}
                self.session.stop();
                self.session.wake();
                if next&512!=0{self.apply(Event::Focus(false))?}
            }
            event=>{
                if next&1024!=0 {self.follow()?}
                if next&2048!=0 {self.admit(event)?}
            }
        }
        if next&4096!=0{self.display.set_visible(next&7==0)?}
        Ok(())
    }
