    fn change_child(&mut self,root:u32,id:u32,add:bool) {
        let old=self.children(root);
        let mut result=vec![0;old.len()+1];
        let n=kp::p3_family(root,id,if add{1}else{2},old,&mut result).unwrap();
        assert_ne!(n,u32::MAX);
        let index=root as usize;
        if self.children.len()<=index {self.children.resize_with(index+1, Vec::new);}
        let list=&mut self.children[index];
        list.clear();
        list.extend_from_slice(&result[..n as usize]);
    }
    pub fn family(&self,root:u32)->impl Iterator<Item=u32>+'_ {
        let old=self.children(root);
        let mut result=vec![0;old.len()+1];
        let n=kp::p3_family(root,0,0,old,&mut result).unwrap();
        assert_ne!(n,u32::MAX);
        result.truncate(n as usize);
        result.into_iter()
    }
    fn retain_movers(&mut self,edited:&[u32]) {
        let mut result=vec![0;self.movers.len()];
        let n=kp::p3_movers_retain(&self.movers,edited,&mut result).unwrap();
        assert_ne!(n,u32::MAX);
        self.movers.clear();
        self.movers.extend_from_slice(&result[..n as usize]);
    }
