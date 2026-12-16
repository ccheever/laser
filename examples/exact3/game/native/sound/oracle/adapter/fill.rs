        let (forced,backlog,dropped)=(self.is(Seed::Unsuspended),self.is(Seed::Backlog),self.is(Seed::RefusalDropped));
        let mut op=crate::k::ns_block(&mut self.block,out.len() as u64,self.suspended.load(Relaxed),forced).unwrap();
        let mut batch=None;
        let mut held=0;
        loop {
            let (mut arrived,mut next)=(0,0);
            let mut has=false;
            let mut published=false;
            let mut count=0;
            let frames=self.block.frames as usize;
            match op {
                1=>{
                    batch=self.batches.recv();
                    if let Some(p)=&batch{
                        has=true;
                        count=commands(&p.bytes);
                    }else{
                        if self.is(Seed::Allocates){std::hint::black_box(vec![0f32;frames]);}
                        arrived=self.player.counter(Count::Arrived);
                        next=self.player.counter(Count::Next);
                    }
                }
                2=>for window in out.chunks_mut(u32::MAX as usize) {
                    assert!(crate::k::ns_mix(&[],window,self.block.channels,1,false,false,true).unwrap());
                },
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
                    mix_windows(&self.player.output,out,self.block.channels,self.block.stride as usize,
                        self.is(Seed::Silent),self.is(Seed::Swapped),u32::MAX as usize);
                    has=self.player.refused.is_some();
                    published=self.link.refused.get().is_some();
                    held=self.player.queued() as u64;
                }
                5=>{let _=self.link.refused.set(self.player.refused.unwrap());}
                6=>self.link.done.store(self.block.done,Relaxed),
                7=>return self.counts.publish(&self.player,frames as u64),
                _=>unreachable!()
            }
            op=crate::k::ns_progress(&mut self.block,has,count,arrived,next,held,backlog,dropped,published).unwrap();
        }
