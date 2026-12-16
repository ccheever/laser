        let (forced,backlog,dropped)=(self.is(Seed::Unsuspended),self.is(Seed::Backlog),self.is(Seed::RefusalDropped));
        let mut op=crate::k::ns_block(&mut self.block,out.len().try_into().unwrap(),self.suspended.load(Relaxed),forced).unwrap();
        let mut batch=None;
        let mut held=0;
        loop {
            let (mut arrived,mut next)=(0,0);
            let mut has=false;
            let mut published=false;
            let mut bytes:&[u8]=&[];
            let frames=self.block.frames as usize;
            match op {
                1=>{
                    batch=self.batches.recv();
                    if let Some(p)=&batch{
                        has=true;
                        bytes=&p.bytes;
                    }else{
                        if self.is(Seed::Allocates){std::hint::black_box(vec![0f32;frames]);}
                        arrived=self.player.counter(Count::Arrived);
                        next=self.player.counter(Count::Next);
                    }
                }
                2=>assert!(crate::k::ns_mix(&[],out,self.block.channels,1,false,false,true).unwrap()),
                3=>{
                    let Handed{bytes,end,paused}=batch.take().unwrap();
                    self.player.paused=u32::from(paused);
                    let spent=std::mem::replace(&mut self.player.input,bytes);
                    self.player.push(end);
                    let _=self.spent.send(spent);
                }
                4=>{
                    self.volume.apply(&mut self.player);
                    self.player.render(frames*self.block.stride as usize);
                    assert!(crate::k::ns_mix(&self.player.output,out,self.block.channels,self.block.stride as u32,self.is(Seed::Silent),self.is(Seed::Swapped),false).unwrap());
                    has=self.player.refused.is_some();
                    published=self.link.refused.get().is_some();
                    held=self.player.queued() as u64;
                }
                5=>{let _=self.link.refused.set(self.player.refused.unwrap());}
                6=>self.link.done.store(self.block.done,Relaxed),
                7=>return self.counts.publish(&self.player,frames as u64),
                _=>unreachable!()
            }
            op=crate::k::ns_progress(&mut self.block,has,bytes,arrived,next,held,backlog,dropped,published).unwrap();
        }
