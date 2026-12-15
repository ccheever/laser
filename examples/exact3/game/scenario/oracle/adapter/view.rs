        let mut view=None::<View>;
        let mut index=0;
        loop {
            match scenario_k::sc_view_request(index,self.anchors.len().try_into().unwrap()).unwrap(){
                0=>return view.unwrap(),
                1=>view=Some(View::new(ViewId(self.id),Size{width:self.size[0],height:self.size[1]},self.scale)),
                2=>view=Some(view.take().unwrap().with_safe_area(Insets{
                    top:self.safe_area[0],right:self.safe_area[1],bottom:self.safe_area[2],left:self.safe_area[3]})),
                3=>{
                    let anchor=&self.anchors[index as usize-2];
                    let [x,y,width,height]=anchor.rect;
                    view=Some(view.take().unwrap().with_anchor(&anchor.name,Rect{x,y,width,height}));
                }
                _=>unreachable!()
            }
            index+=1;
        }
