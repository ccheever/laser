
#[derive(Default)]
struct MemberKeys(Directory);

impl Clone for MemberKeys {
    fn clone(&self) -> Self {
        let mut source=self.0.0.borrow_mut();
        let mut draft=Self::default();
        for i in 0..source.member_count(0).unwrap() {
            let mut key=vec![0;source.member_size(0,i).unwrap() as usize];
            let id=source.copy_member(0,i,&mut key).unwrap();
            assert!(draft.0.0.get_mut().put_member(0,&key,id,false).unwrap());
        }
        draft
    }
}

impl MemberKeys {
    fn visit(&mut self, key:&str) -> Option<usize> {
        let id=self.0.0.get_mut().visit_member(0,key.as_bytes()).unwrap();
        (id!=u32::MAX).then_some(id as usize)
    }

    fn insert(&mut self, key:String, id:usize) {
        assert!(self.0.0.get_mut().put_member(0,key.as_bytes(),id.try_into().unwrap(),true).unwrap());
    }

    fn sweep(&mut self) -> Vec<u32> {
        let session=self.0.0.get_mut();
        let mut ids=vec![0;session.member_count(0).unwrap() as usize];
        let n=session.sweep_members(0,&mut ids).unwrap() as usize;
        assert!(n<=ids.len());
        ids.truncate(n);
        ids
    }
}
