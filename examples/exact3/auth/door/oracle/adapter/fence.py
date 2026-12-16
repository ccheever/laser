from pathlib import Path
from .bridges import change,replace


def install(f):
    replace(f,'    opened: u64,','    stamp: ad_bindings::AdFence,')
    replace(f,'    revision: u64,','')
    change(f,'        let opened = live.load(SeqCst);','\n    }','''
        let stamp=ad_bindings::ad_stamp(live.load(SeqCst),revision,0).unwrap();
        Self{live,committed,stamp}
    }

    fn request(&self,op:u32,epoch:Epoch,checked:bool,granted:bool)->Result<u32,Refusal>{
        let stamp=ad_bindings::ad_stamp(self.stamp.opened,self.stamp.revision,epoch).unwrap();
        let mut reason=[0;2];
        let live=if op==0 {self.live.load(SeqCst)} else {0};
        let n=ad_bindings::ad_gate(op,&stamp,live,checked,granted,&mut reason).unwrap();
        match n {
            5=>Err(Refusal::Superseded{requested:reason[0],recorded:reason[1]}),
            1..=4=>Ok(n),
            _=>unreachable!()
        }''')
    replace(f,'self.live.load(SeqCst) != self.opened','ad_bindings::ad_passed(self.stamp.opened,self.live.load(SeqCst)).unwrap()')
    change(f,'        let (mut then, mut out) =','\n    }',
           '        hold_once(&self.stamp,&self.live,&*self.committed,then)')
    change(f,'        let fence = self.fence.clone();','\n    }','''
        let mut fence=self.fence.clone();
        fence.stamp=ad_bindings::ad_stamp(fence.stamp.opened,fence.stamp.revision,epoch).unwrap();
        FencedStore{inner,fence}''')
    replace(f,'    fence: Fence,\n    epoch: Epoch,','    fence: Fence,')
    replace(f,'(&mut self.inner, self.epoch)','(&mut self.inner, self.fence.stamp.epoch)')
    change(f,'        if self.fence.passed() {','\n    }','''
        match self.fence.request(0,0,false,false).unwrap(){
            1=>self.writer.post(work),
            2=>Err(Box::new(NotPosted{why:Refused::Ended,work})),
            _=>unreachable!()
        }''')
    change(f,'        self.fence.holding(|| ()).ok_or', 'impl<D: StoreDirectory> StoreDirectory for', '''
        assert_eq!(self.fence.request(1,epoch,false,false)?,3);
        let held=self.fence.holding(|| ()).is_some();
        self.fence.request(1,epoch,true,held).map(|_|())
    }
}

''')
    change(f,'        let committed = self.fence.holding', '\n    }','''
        assert_eq!(self.fence.request(2,epoch,false,false)?,4);
        let result=self.fence.holding(||inner.commit(batch,durability));
        self.fence.request(2,epoch,true,result.is_some())?;
        result.unwrap()''')
    with f.open('a') as out:
        out.write(Path(__file__).with_name('holding.inc').read_text())
