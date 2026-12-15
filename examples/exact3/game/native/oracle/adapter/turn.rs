    fn observe(&mut self, shown: &Shown, frame: bool) -> Result<(), String> {
        let outcome=match shown { Shown::Done(_)=>1, Shown::Again=>2, Shown::Lost(_)=>3 };
        let next=gn::gn_observe(self.losses_without_frame.into(),outcome,frame).unwrap();
        self.losses_without_frame=next as u8;
        if next>255 {
            return Err("the device was lost five times with no frame shown between; fix: restart the game".into());
        }
        Ok(())
    }

    pub fn turn(&mut self, now: Duration) -> Result<Next, String> {
        let mut s=[0u32;21];
        s[0]=self.on.closed.into();
        s[1]=self.on.suspended.into();
        s[7]=[Seed::AlwaysDraws,Seed::CoveredDraws,Seed::StaleAcquire,Seed::DrawsArriving,
              Seed::PresentAssumed,Seed::RestsOwed].into_iter().position(|t|self.is(t)).map_or(0,|i|1+i as u32);
        let (mut request,mut reply)=(0,0);
        let (mut start,mut read,mut started,mut encoded)=(now,0,None,Duration::ZERO);
        loop {
            request=gn::gn_turn(request,reply,&mut s).unwrap();
            reply=match request {
                1=>{
                    self.follow()?;
                    self.turned=None;
                    s[2]=self.on.covered.into();
                    s[3]=self.on.minimised.into();
                    s[4]=self.on.owed.into();
                    0
                }
                2=>{
                    self.summary.turns+=s[8] as u64;
                    let ready=self.display.ready()?;
                    if let Some((outcome,at))=self.on.acquired.take() {
                        s[5]=match outcome { Presented::Shown=>0,Presented::Again=>1,Presented::Lost=>2,Presented::Device=>3 };
                        if !self.is(Seed::StaleAcquire) {s[6]=(at!=self.display.configured()).into();}
                    }
                    ready.into()
                }
                3=>{self.on.owed=s[4]!=0;self.session.wants_frame(VIEW)?.into()}
                4=>{
                    self.on.owed=s[4]!=0;
                    let resting=self.session.clock().resting();
                    (resting && !self.session.nudged()).into()
                }
                5=>{
                    start=self.on.start.take().unwrap_or(now);
                    read=self.sim().tick().0;
                    started=Some(Instant::now());
                    if s[14]!=0 && self.is(Seed::TicksSkipped){self.session.stop();}
                    let turn=self.session.live(nanos(now))?;
                    if s[14]!=0 && self.is(Seed::TicksTwice){self.session.advance(turn.ticks)?;}
                    self.turned=Some(turn);
                    (turn.draw as u32)|(((turn.ticks==0) as u32)<<1)
                }
                6=>{self.serve()?;0}
                7=>self.session.arrived().into(),
                8=>{self.upload()?;0}
                9=>{
                    let phase=self.turned.unwrap().phase;
                    match self.draw(phase,false,&mut |_|encoded=started.unwrap().elapsed())? {
                        Shown::Done(_)=>1,Shown::Again=>2,Shown::Lost(_)=>3
                    }
                }
                10=>{
                    self.on.owed=s[4]!=0;
                    self.session.rest(s[17]!=0).into()
                }
                11..=15=>{
                    if request==15 {return Ok(Next::Stop)}
                    if s[1]!=0 {self.summary.turns+=s[8]as u64;}
                    self.on.owed=s[4]!=0;
                    self.summary.idle+=s[9]as u64;
                    self.summary.frames+=s[10]as u64;
                    self.summary.resting+=s[11]as u64;
                    if s[10]!=0 {
                        if self.timing {
                            self.summary.times.push(Timed {start,read:now,presented:now,encode:encoded,
                                ticks:[read,self.sim().tick().0],phase:self.turned.unwrap().phase});
                        }
                        self.summary.first=self.summary.first.or(Some(Instant::now()));
                    }
                    return Ok(match request {
                        11=>Next::Wait,12=>Next::Sleep(self.on.period),
                        13=>Next::Sleep(self.session.clock().until_next()),14=>Next::Frame,
                        _=>unreachable!()
                    })
                }
                _=>unreachable!()
            };
        }
    }
