        let left =
            |time: &mut _| until.map_or(Duration::MAX, |at| at.saturating_sub(Time::now(time)));
        let mut wait=left(time);
        let mut event=None;
        let (mut previous,mut result)=(0,0);
        loop {
            match gn::gn_batch(previous,result,self.on.closed,keep).unwrap() {
                1=>{
                    previous=1;
                    result=match time.wait(events,wait) {
                        Ok(e)=>{ event=Some(e); 0 },
                        Err(RecvTimeoutError::Timeout)=>1,
                        Err(RecvTimeoutError::Disconnected)=>2,
                    };
                }
                2=>{self.apply(event.take().unwrap())?;publish(self);previous=2;}
                3=>return Ok(true),
                4=>return Ok(false),
                op @ (5|6)=>{
                    let remaining=left(time);
                    wait=if op==5 {Duration::ZERO} else {remaining};
                    previous=0;
                }
                _=>unreachable!()
            }
        }
