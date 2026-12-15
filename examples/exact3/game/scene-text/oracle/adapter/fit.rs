    pub fn fills(&self,mut param:u32,mut place:u32)->bool{
        loop {
            let (a,x,left,_)=self.shape_row(param);
            let (b,y,right,_)=self.shape_row(place);
            match st_k::st_fit(param==place,a,b,x,y).unwrap(){
                2=>{param=left.unwrap();place=right.unwrap()}
                n=>return n!=0,
            }
        }
    }
