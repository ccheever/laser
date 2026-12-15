from .bridges import change,replace


def install(f):
    replace(f,'    opened: u64,','    stamp: [u64;2],')
    replace(f,'    revision: u64,','')
    change(f,'        let opened = live.load(SeqCst);','\n    }','''
        let mut stamp=[0;2];
        assert!(ad_bindings::ad_capture(&mut stamp,live.load(SeqCst),revision).unwrap());
        Self{live,committed,stamp}
    }

    fn request(&self,op:u32,epoch:Epoch,checked:bool,granted:bool)->Result<u32,Refusal>{
        let mut reason=[0;2];
        let live=if op==0 {self.live.load(SeqCst)} else {0};
        let n=ad_bindings::ad_guard(op,&self.stamp,live,epoch,checked,granted,&mut reason).unwrap();
        match n {
            5=>Err(Refusal::Superseded{requested:reason[0],recorded:reason[1]}),
            1..=4=>Ok(n),
            _=>unreachable!()
        }''')
    replace(f,'self.live.load(SeqCst) != self.opened','ad_bindings::ad_passed(self.stamp[0],self.live.load(SeqCst)).unwrap()')
    change(f,'            if !self.passed() {','\n        };','''            match ad_bindings::ad_fence(self.stamp[0],self.live.load(SeqCst),then.is_some()).unwrap() {
                0=>(), 1=>out=then.take().map(|then|then()), 2=>out=None, _=>unreachable!()
            }''')
    replace(f,'self.committed.holding(self.revision, true','self.committed.holding(self.stamp[1], true')
    replace(f,'held.ok().and(out)','ad_bindings::ad_publish(held.is_ok(),out.is_some()).unwrap().then_some(out).flatten()')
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
