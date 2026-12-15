use super::*;
fn display(s:&BoxStyle)->i32{
    match s.display{Display::Block=>1,Display::Flex=>2,Display::Grid=>3,_=>0}
}
fn length(v:LengthValue)->i32{
    match v{LengthValue::Auto=>0,LengthValue::Px(_)=>1,_ if v.is_percentage()=>2,_=>3}
}
fn divisor(s:&BoxStyle)->i32{
    match s.align_content{AlignContent::End|AlignContent::FlexEnd=>1,AlignContent::Center|AlignContent::SpaceAround|AlignContent::SpaceEvenly=>2,_=>0}
}
impl Bridge{
    pub(super) fn admit(&self,c:&StepContext<'_>)->Result<(),LayoutRefusal>{
        let t=c.tree;
        let s=t.style(c.node);
        if s.leaf_sizing==LeafSizing::Button{block::check_button_contents(t,c.node)?}
        let p=t.parent(c.node).map(|p|t.style(p));
        let mut flags=0;
        if s.size[1]==LengthValue::Auto && p.is_some_and(|p|p.leaf_sizing==LeafSizing::Button&&p.display==Display::Flex&&p.size[1]==LengthValue::Auto){flags|=1}
        if s.is_scroll_container()&&s.size[1]==LengthValue::Auto&&s.column_style().fill==ColumnFill::Auto&&p.is_some_and(|p|p.display==Display::Flex&&p.flex_direction as u32>=2){flags|=4}
        for &node in t.children(c.node){
            let child=t.style(node);
            if child.leaf_sizing==LeafSizing::Button && child.display!=Display::None && !block::positioned(child) && child.size[1].is_percentage_in(t.calc_table()) && t.children(node).iter().any(|&n|t.style(n).display!=Display::None&&!block::positioned(t.style(n))){flags|=2}
            if child.size[1].is_percentage(){flags|=8|64}
            if child.size[0].is_percentage()&&length(child.size[1])==1&&(t.paragraph_limit(node).is_some()||t.children(node).iter().any(|&n|t.paragraph_limit(n).is_some())){flags|=16}
        }
        if self.space.fragmentainer.is_some(){flags|=32}
        if divisor(s)!=0{flags|=128}
        let tag=k::lc_column_item(flags).unwrap();
        if tag!=0{return Err(reason(tag))}
        Ok(())
    }
    pub(super) fn initialize(&mut self,c:&StepContext<'_>,tracks:[u64;3]){
        let m=&self.metrics;
        let s=c.tree.style(c.node);
        let parent=c.tree.parent(c.node).map(|p|c.tree.style(p));
        let baseline=s.is_scroll_container()&&parent.is_some_and(|p|p.display==Display::Flex && (p.flex_direction as u32)<2 &&(s.align_self==AlignSelf::Baseline||s.align_self==AlignSelf::Auto&&p.align_items==AlignItems::Baseline));
        let d=[tracks[0] as i32,tracks[1] as i32,tracks[2] as i32,m.inner(0).unwrap().raw(),m.start.x.raw(),m.start.y.raw(),m.inner(1).unwrap_or_default().raw(),m.edges[1].raw(),m.min[1].raw(),m.clamp(1,U::MAX).raw(),m.size[1].unwrap_or_default().raw(),m.size[1].is_some() as i32,m.grows[1] as i32,m.definite[1] as i32,(s.writing.direction==Direction::Rtl) as i32,divisor(s),(self.space.layout_root||parent.is_none()) as i32,(s.position!=Position::Static) as i32,baseline as i32];
        assert!(self.session.init(0,&d).unwrap());
    }
    fn send(&mut self,d:&[i32])->u32{
        let id=self.boxes;
        assert!(self.session.fragment(0,d).unwrap());
        self.boxes+=1;
        id
    }
    fn row(&mut self,c:&StepContext<'_>,p:PlacedChild,parent:u32,first:u32,basis:U,collapsed:U,old:bool)->u32{
        let f=c.arena.get(p.fragment);
        let mut d=[0;80];
        let r=f.overflow;
        d[..15].copy_from_slice(&[f.node.index as i32,f.node.generation as i32,p.fragment.0 as i32,parent as i32,first as i32,f.children.len() as i32,p.offset.x.raw(),p.offset.y.raw(),f.size.width.raw(),f.size.height.raw(),f.index as i32,r.x.raw(),r.y.raw(),r.width.raw(),r.height.raw()]);
        if old&&!c.tree.contains(f.node.owner()){return self.send(&d)}
        let s=c.tree.style(f.node);
        let axis=usize::from(s.writing.mode!=WritingMode::HorizontalTb);
        d[15..29].copy_from_slice(&[(s.overflow[axis]!=Overflow::Visible)as i32,(s.overflow[axis^1]!=Overflow::Visible)as i32,f.padding.top.raw(),f.padding.bottom.raw(),f.border.top.raw(),f.border.bottom.raw(),(f.border!=LayoutSides::default()||f.padding!=LayoutSides::default())as i32,f.baselines.first.is_some() as i32,f.baselines.first.unwrap_or_default().raw(),f.baselines.last.is_some()as i32,f.baselines.last.unwrap_or_default().raw(),f.lines.is_some()as i32,self.lines as i32,0]);
        if let Some(lines)=f.lines{
            for line in c.arena.lines(lines).iter(){
                let b=line.bounds();
                assert!(self.session.line(0,&[line.origin.y.raw(),line.height.raw(),line.baseline.raw(),b.x.raw(),b.y.raw(),b.width.raw(),b.height.raw()]).unwrap());
                self.lines+=1;
                d[28]+=1;
            }
        }
        d[42]=(!f.out_of_flow.is_empty())as i32;
        let m=block::sides(s.margin,Some(basis),c.tree.calc_table());
        let next=resolve_length(s.margin[0],Some(collapsed),c.tree.calc_table());
        let offer=c.arena.space(f.key.0);
        d[59]=m.unwrap_or_default().top.raw();
        d[60]=m.is_ok() as i32;
        d[61]=next.unwrap_or_default().unwrap_or_default().raw();
        d[62]=next.is_ok() as i32;
        d[63]=offer.percent_basis[1].is_some() as i32;
        d[69]=f.scroll.as_ref().map_or(0,|s|s.overflow.y.raw());
        d[70]=f.scroll.as_ref().map_or(-1,|s|s.overflow.height.raw());
        d[77]=resolve_length(s.margin[0],offer.percent_basis[0],c.tree.calc_table()).ok().flatten().is_some_and(|v|v>ZERO) as i32;
        self.style(c,f.node,&mut d);
        self.send(&d)
    }
    fn style(&self,c:&StepContext<'_>,node:NodeKey,d:&mut[i32]){
        let t=c.tree;
        let s=t.style(node);
        let text=t.text_style(node);
        let col=s.column_style();
        let parent=t.parent(node);
        let key=parent.unwrap_or(NodeKey{index:u32::MAX,generation:0});
        let p=parent.map(|n|t.style(n));
        let inset=s.inset.iter().enumerate().fold(0,|bits,(i,&v)|bits|match length(v){0=>1<<i,1=>16<<i,_=>0});
        d[0]=node.index as i32;
        d[1]=node.generation as i32;
        d[29..42].copy_from_slice(&[text.orphans.0.get().into(),text.widows.0.get().into(),(text.white_space==WhiteSpace::Normal)as i32,display(s),match s.position{Position::Relative=>1,Position::Absolute=>2,Position::Fixed=>3,_=>0},(s.float!=FloatSide::None)as i32,s.is_scroll_container()as i32,s.establishes_columns()as i32,(s.leaf_sizing==LeafSizing::Button)as i32,s.leaf_sizing.is_replaced()as i32,t.has_measured_leaf(node)as i32,(!t.text(node).is_empty())as i32,t.children(node).len() as i32]);
        d[43..59].copy_from_slice(&[col.breaks[0] as i32,col.breaks[1] as i32,col.avoid_inside as i32,col.clone_decorations as i32,col.spans_all as i32,block::is_inline(s)as i32,(s.align_content!=AlignContent::Normal)as i32,s.flex_direction as i32,(s.flex_wrap!=FlexWrap::Nowrap)as i32,(col.fill==ColumnFill::Auto)as i32,col.count.is_some_and(|n|n.get()==1)as i32,length(s.size[0]),length(s.size[1]),inset,s.size[1].is_percentage_in(t.calc_table())as i32,s.margin.iter().any(|v|v.is_percentage())as i32]);
        d[64..69].copy_from_slice(&[s.margin[0].is_zero_px()as i32,(s.margin[0]==LengthValue::Auto)as i32,s.margin[0].is_percentage()as i32,s.padding[0].is_zero_px()as i32,match s.size[1]{LengthValue::Px(v)=>v.to_bits() as i32,_=>0}]);
        d[71]=key.index as i32;
        d[72]=key.generation as i32;
        d[73]=t.children(node).iter().any(|&n|block::positioned(t.style(n)))as i32;
        if s.display==Display::Flex&&parent==Some(c.node){
            d[74]=t.children(c.node).iter().all(|&n|{
                let s=t.style(n);
                n==node||s.display==Display::Block&&s.float==FloatSide::None&&t.children(n).is_empty()&&t.text(n).is_empty()&&s.column_style().breaks==[ColumnBreak::Auto;2]
            })as i32;
        }
        if s.leaf_sizing==LeafSizing::Button{
            let mut pending=t.children(node).to_vec();
            while let Some(n)=pending.pop(){
                let inner=t.style(n);
                if inner.display==Display::None{continue}
                if inner.leaf_sizing==LeafSizing::Button{d[75]|=inner.size[1].is_percentage() as i32}
                else{pending.extend(t.children(n))}
            }
        }
        d[76]=p.is_some_and(|s|matches!(s.display,Display::Flex|Display::Grid))as i32;
        d[79]=p.is_some_and(|s|s.display==Display::Flex)as i32;
    }
    pub(super) fn project(&mut self,c:&StepContext<'_>,id:FragmentId)->u32{
        let base=self.boxes;
        let mut q=vec![(PlacedChild{fragment:id,offset:LayoutPoint::default()},u32::MAX,ZERO,ZERO)];
        let mut i=0;
        while i<q.len(){
            let (p,parent,w,w2)=q[i];
            let f=c.arena.get(p.fragment);
            let index=self.row(c,p,parent,base+q.len() as u32,w,w2,false);
            let width=f.size.width-f.padding.left-f.padding.right;
            q.extend(f.children.iter().map(|&c|(c,index,width,width-f.border.left-f.border.right)));
            i+=1;
        }
        base
    }
    pub(super) fn snapshot(&mut self,c:&StepContext<'_>){
        self.project(c,self.content);
        let t=c.tree;
        for (i,e) in c.arena.get(self.content).out_of_flow.iter().enumerate(){
            let node=e.node;
            let p=t.parent(node);
            let mut d=[0;80];
            self.style(c,node,&mut d);
            let source=self.send(&d);
            let nested=t.children(node).iter().any(|&n|{
                let s=t.style(n);
                s.establishes_columns()&&s.position==Position::Relative&&s.size[1]==LengthValue::Auto&&t.children(n).iter().any(|&j|{
                    let v=t.style(j);
                    v.display!=Display::None&&v.position==Position::Absolute&&length(v.inset[1])==0&&length(v.inset[3])==0&&length(v.inset[0])==1&&length(v.size[1])==1
                })
            });
            assert!(self.session.flow(0,&[source as i32,i as i32,e.static_position.x.raw(),e.static_position.y.raw(),e.containing_block.is_some()as i32,(t.children(node).is_empty()&&t.text(node).is_empty())as i32,p.is_some_and(|p|t.style(p).display==Display::Block)as i32,p.is_some_and(|p|t.style(p).establishes_columns())as i32,nested as i32,(p==Some(c.node))as i32]).unwrap());
        }
        for child in c.arena.get(self.content).children.iter(){
            let f=c.arena.get(child.fragment);
            for e in f.out_of_flow.iter(){
                self.session.anchor(0,&[f.node.index as i32,f.node.generation as i32,e.node.index as i32,e.node.generation as i32,e.static_position.x.raw(),e.static_position.y.raw(),e.containing_block.is_some() as i32]).unwrap();
            }
        }
        if let Some(record)=c.arena.column_record(c.node){
            let old=self.boxes;
            self.row(c,PlacedChild{fragment:record.content,offset:LayoutPoint::default()},u32::MAX,old+1,ZERO,ZERO,true);
            for &p in c.arena.get(record.content).children.iter(){self.row(c,p,old,0,ZERO,ZERO,true);}
            self.session.prior(0,old,record.column_width.raw()as u32,record.block_size.raw()as u32).unwrap();
            for col in &record.columns{
                let base=self.boxes;
                for &p in &col.pieces{self.row(c,p,old,0,ZERO,ZERO,true);}
                assert!(self.session.recorded(0,col.start.raw()as u32,col.reach.raw()as u32,base,col.pieces.len()as u32,col.next.is_some(),col.next.as_deref().unwrap_or_default()).unwrap());
            }
        }
    }
}
