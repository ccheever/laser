struct Families(std::cell::RefCell<kp::families::host::Session>);

impl Default for Families{
    fn default()->Self{
        let mut session=kp::families::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(std::cell::RefCell::new(session))
    }
}
impl Families{
    fn change(&mut self,root:u32,id:u32,add:bool){
        let status=self.0.get_mut().change(0,root,id,add).unwrap();
        assert_eq!(status,0);
    }
    fn read(&self,root:u32)->Vec<u32>{
        let mut session=self.0.borrow_mut();
        let n=session.count(0,root).unwrap();
        let mut rows=vec![0;n as usize];
        assert_eq!(session.collect(0,root,&mut rows).unwrap(),n);
        rows
    }
    #[cfg(test)]
    fn held_bytes(&self)->usize{
        let mut bytes=[0];
        assert!(self.0.borrow_mut().heap(0,&mut bytes).unwrap());
        bytes[0] as usize
    }
}
impl Clone for Families{
    fn clone(&self)->Self{
        let mut fork=Self::default();
        let mut root=self.0.borrow_mut().find(0,0).unwrap();
        while root!=u32::MAX{
            for id in self.read(root){fork.change(root,id,true)}
            root=self.0.borrow_mut().find(0,root+1).unwrap();
        }
        fork
    }
}
