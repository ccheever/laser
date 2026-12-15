    fn shape_row(&self,i:u32)->(u32,u64,Option<u32>,&str){
        let cap=|c:Option<u32>| c.map_or(0,|n|u64::from(n)+1);
        match self.node(i) {
            Node::Leaf(k)=>(0,u64::from(*k),None,""),
            Node::Str(n)=>(1,cap(*n),None,""),
            Node::Seq{item,cap:n}=>(2,cap(*n),Some(*item),""),
            Node::Array{item,n}=>(3,u64::from(*n),Some(*item),""),
            Node::Option(i)=>(4,0,Some(*i),""),
            Node::Record(_,names,..)=>(5,0,None,&names[0]),
            Node::Enum(_,names,..)=>(6,0,None,&names[0]),
            Node::Hint{..}=>unreachable!(),
        }
    }
    pub fn type_name(&self,node:u32)->String{
        let (tag,bound,child,name)=self.shape_row(node);
        let inner=child.map(|i|self.type_name(i));
        let text=inner.as_deref().unwrap_or(name);
        let mut dst=vec![0;32+text.len()];
        let n=st_k::st_type(tag,bound,text.as_bytes(),&mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        String::from_utf8(dst).unwrap()
    }
