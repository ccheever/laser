fn advance_scan(row:In)->Out{crate::inline::issue(row)}
impl MeasuredBlockFrame{
    pub(crate) fn inline_follows(&mut self,ctx:&StepContext<'_>)->Option<bool>{
        let (parent,i)=*self.walk().last().unwrap_or(&(ctx.node,self.index));
        let contents=self.applies(BlockRule::InlineFollowsContents);
        let inside=self.applies(BlockRule::InlineInsideContents);
        let boxless=self.applies(BlockRule::ContentsMakesNoPlace);
        let mut held=kept(&mut self.held).take();
        let scan=held.as_mut().and_then(|v|v.downcast_mut::<LookAhead>());
        let mut row=held_packet(self,scan.as_deref(),parent,i,contents);
        let mut d=advance_scan(row);
        if d[0]==1{
            let s=scan.unwrap();
            let mut v=[0;2];
            assert!(lb_native::lb_inline_passed(&s.passed,s.met as u32,parent.index,parent.generation,i as u32,&mut v).unwrap());
            s.met=v[0] as usize;
            row[5]=1;row[6]=v[1];
            d=advance_scan(row);
        }
        if d[0]==0{
            held=Some(Box::new(LookAhead{entered:vec![],level:self.walk().len(),at:d[1] as usize,
                next_only:d[2]!=0,parent,passed:vec![],met:0,found:None,text_scan:Default::default()}));
        }
        let s=held.as_mut().and_then(|v|v.downcast_mut::<LookAhead>())?;
        while s.found.is_none(){
            let outer=|level:usize|match level{0=>(ctx.node,self.index),_=>self.walk()[level-1]};
            let (node,at)=s.entered.last().copied().unwrap_or_else(||(outer(s.level).0,s.at));
            let Some(&c)=ctx.tree.children(node).get(at) else{
                let v=advance_scan(packet(&[1,s.level as u32,s.entered.len() as u32,contents as u32]));
                match v[0]{
                    0=>s.found=Some(false),
                    1=>{s.entered.pop();},
                    2=>{s.level=v[1] as usize;s.at=outer(s.level).1;},
                    _=>unreachable!(),
                }
                continue
            };
            #[cfg(debug_assertions)]
            {self.place_reads+=1;}
            let mut request=sibling(self,ctx.tree.style(c),boxless,inside,s.next_only,at);
            let mut v=advance_scan(request);
            if v[0]==3{
                request[7]=match s.text_scan.step(ctx.tree,c){None=>1,Some(false)=>2,Some(true)=>3};
                v=advance_scan(request);
            }
            match v[0]{
                0=>break,
                1|2=>s.found=Some(v[0]==2),
                4=>{
                    if v[1]!=0{s.passed.extend([node.index,node.generation,at as u32]);}
                    *s.entered.last_mut().map_or(&mut s.at,|a|&mut a.1)=v[2] as usize;
                    if v[3]!=0{s.entered.push((c,0));}
                    if v[4]==0{break}
                }
                _=>unreachable!()
            }
        }
        let result=s.found;
        *kept(&mut self.held)=held;
        result
    }
}
