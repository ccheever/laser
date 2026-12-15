    fn intern_style(&mut self,t:TextStyle,reusable:bool)->usize{
        let d=issue(style_row(self,&t,reusable));
        if d[1]!=0{alloc::rc::Rc::make_mut(&mut self.styles).push(t);}
        d[0] as usize
    }
    fn anonymous_text(&mut self,ctx:&StepContext<'_>,node:NodeKey){
        let style=if node==ctx.node{0}else{self.intern_style(baseline(ctx.tree.text_style(node)),true)};
        self.plain_cacheable=issue(packet(&[22,0,0,0,0,self.plain_cacheable as u32,style as u32]))[3]!=0;
        self.text_digest=crate::inline_cache::mix_text_node(self.text_digest,node,ctx.tree.epoch(node),ctx.tree.text_source(node).1);
        self.text_cursor=Some((node,0,style));
    }
    fn next_node(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,scan:&mut ScanText<'_>)->Result<FlowChild,LayoutRefusal>{
        if let Some(top)=self.stack.last_mut(){
            let children=ctx.tree.children(top.node);
            let at=top.next;
            let d=issue(packet(&[22,at as u32,children.len() as u32]));
            top.next=d[0] as usize;
            return Ok(if d[1]!=0{FlowChild::Box(children[at])}else{FlowChild::End})
        }
        Ok(match f.peek(ctx,scan){
            FlowChild::Box(n)=>{
                let mut r=child_packet(ctx.tree.style(n),self,f);
                let mut d=issue(r);
                self.opener=d[1]!=0;
                if d[0]==3{
                    r[11]=match f.follows.unwrap()(f,ctx){None=>1,Some(false)=>2,Some(true)=>3};
                    d=issue(r);
                }
                self.inline_met=d[2]!=0;
                match d[0]{
                    0=>FlowChild::End,
                    1=>{f.bump();FlowChild::Box(n)},
                    2=>return Err(LayoutRefusal::UnlinkedSolver("place")),
                    4=>FlowChild::Advanced,
                    _=>unreachable!()
                }
            }
            FlowChild::Text(n)=>{self.inline_met=true;FlowChild::Text(n)}
            other=>other
        })
    }
    fn collect(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,scan:&mut ScanText<'_>)->Result<Option<FrameStep>,UnitDiagnostic>{
        let which=issue(packet(&[21,self.text_cursor.is_some() as u32,self.intrinsic_float.is_some() as u32,
            self.float.is_some() as u32,self.shrink.is_some() as u32,self.atomic.is_some() as u32]));
        match which[0]{
            0=>(),
            1=>{
                let (n,at,style)=self.text_cursor.take().unwrap();
                let s=ctx.tree.text(n);
                let d=issue(text_row(s,at,self.source));
                let end=d[0] as usize;
                self.items.push_text(&s[at..end],self.source,style);
                if let Some(m)=&mut self.minimum_items{m.push_text(&s[at..end],self.source,style)}
                self.source=d[2] as usize;
                if d[1]!=0{self.text_cursor=Some((n,end,style));}
                return Ok(Some(FrameStep::Continue))
            }
            2=>{
                let (at,n)=self.intrinsic_float.take().unwrap();
                let FrameAnswer::Intrinsic(v)=ctx.child.unwrap().unwrap() else{unreachable!()};
                let (sizes,m)=f.intrinsic_child_contribution(ctx,n,v)?;
                let d=issue(packet(&[24,w(m),w(sizes.min_content),w(sizes.max_content),w(f.intrinsics.min_content)]));
                f.intrinsics.min_content=u(d[0]);self.inline_floats.push((at,n,u(d[1])));
                return Ok(Some(FrameStep::Continue))
            }
            3=>{
                let mut child=self.float.take().unwrap();
                let reply=child.step(f,ctx);
                if issue(packet(&[23,matches!(f.phase,Phase::Children) as u32]))[0]!=0{f.phase=Phase::Inline}
                else{self.float=Some(child)}
                return Ok(Some(reply))
            }
            4=>{
                let (n,index)=self.shrink.take().unwrap();
                let parent=ctx.tree.style(ctx.node).writing;
                let sizes=match ctx.child.unwrap().unwrap(){
                    FrameAnswer::Intrinsic(v)=>v,
                    FrameAnswer::Layout(id)=>{
                        let v=ctx.arena.with(id,|a|logical::logical_size(parent,a.size)[0]);
                        MinMaxSizes{min_content:v,max_content:v}
                    }
                };
                let s=ctx.tree.style(n);let mut space=f.child_space(ctx,n);
                let m=sides(s.margin,space.percent_basis[0],ctx.tree.calc_table())?;
                let d=issue(shrink_row(parent,s,m,sizes,space.available[0]));
                space.new_formatting_context=true;
                if d[0]!=0{space.fixed[0]=Some((u(d[1]),Definite(false)))}
                self.atomic=Some((n,index));return Ok(Some(f.ask_box(ctx,n,space)))
            }
            5=>{
                let (n,index)=self.atomic.take().unwrap();let s=ctx.tree.style(n);
                let m=sides(s.margin,f.metrics.inner(0),ctx.tree.calc_table())?;
                let mut r=atomic_row(self,ctx.tree.style(ctx.node).writing,s,m);
                let id=match ctx.child.unwrap().expect("completed atomic child answer"){
                    FrameAnswer::Layout(id)=>{ctx.arena.with(id,|a|fragment_row(&mut r,a.size,a.baselines));Some(id)}
                    FrameAnswer::Intrinsic(v)=>{r[7]=w(v.min_content);r[8]=w(v.max_content);None}
                };
                let d=issue(r);
                if d[4]!=0{let id=id.unwrap();f.hold(ctx,id);self.fragments.insert(n,id);}
                let item=|width|ItemKind::AtomicInline{node:n,width:u(width),height:u(d[2]),baseline:u(d[3]),
                    vertical_align:self.styles[index].vertical_align,out_of_flow:false};
                let end=d[6] as usize;
                self.items.push(item(d[0]),self.source..end,index);
                if let Some(items)=&mut self.minimum_items{items.push(item(d[1]),self.source..end,index);}
                self.has_varying_atomic=d[5]!=0;self.source=end;
            }
            _=>unreachable!()
        }
        let n=match self.next_node(f,ctx,scan){
            Err(v)=>return Ok(Some(FrameStep::Refuse(v))),
            Ok(FlowChild::Advanced)=>return Ok(Some(FrameStep::Continue)),
            Ok(FlowChild::Text(n))=>{self.anonymous_text(ctx,n);return Ok(Some(FrameStep::Continue))}
            Ok(FlowChild::Box(n))=>n,
            Ok(FlowChild::End)=>{
                let Some(top)=self.stack.pop() else{self.initialized=true;return Ok(None)};
                if let Some(style)=top.style{
                    let s=ctx.tree.style(top.node);let basis=f.metrics.inner(0);let calc=ctx.tree.calc_table();
                    let d=issue(box_row(self,s,sides(s.padding,basis,calc)?,sides(s.margin,basis,calc)?,None));
                    self.push(ItemKind::InlineBoxEnd{node:top.node,padding_end:u(d[0]),border_end:u(d[1]),margin_end:u(d[2])},style);
                    self.bidi(ctx,top.node,style,false);
                }
                return Ok(Some(FrameStep::Continue))
            }
        };
        self.plain_cacheable=false;
        let s=ctx.tree.style(n);
        let mut r=collect_row(s,f,ctx,n,self.source);
        let mut d=issue(r);
        if d[0]==1{return Ok(Some(FrameStep::Continue))}
        if d[0]==2{
            r[10]=(!ctx.tree.text(n).is_empty()) as u32;
            if issue(r)[1]!=0{self.anonymous_text(ctx,n);}
            self.stack.push(Span{node:n,next:0,style:None});
            return Ok(Some(FrameStep::Continue))
        }
        let mut text_style=ctx.tree.text_style(n).clone();
        let calc=ctx.tree.calc_table();
        if let VerticalAlign::Length(LengthValue::Calc(id))=text_style.vertical_align{
            let expr=calc.get(id);
            r[11]=1;r[12]=expr.fraction.is_infinite() as u32;d=issue(r);
            if d[0]==12{return Ok(Some(FrameStep::Refuse(LayoutRefusal::UnlinkedSolver("vertical-align calculation tree"))))}
            if d[2]!=0{
                text_style.vertical_align=VerticalAlign::Length(LengthValue::Calc(CalcId(self.vertical_calc.len() as u32)));
                self.vertical_calc.push(*expr);
            }
        }
        match d[0]{
            3=>{
                let style=self.intern_style(text_style,true);
                if let Err(reason)=f.place_alignment(ctx,n){return Ok(Some(FrameStep::Refuse(reason)))}
                self.push(ItemKind::AtomicInline{node:n,width:Z,height:Z,baseline:Z,vertical_align:VerticalAlign::Baseline,
                    out_of_flow:f.applies(BlockRule::SpaceBeforePlaceTrails)},style);
            }
            4=>(),
            5=>{self.intrinsic_float=Some((self.source,n));return Ok(Some(f.ask_intrinsic(ctx,n)))}
            6=>self.deferred.push_back((self.source,n)),
            7=>self.float=Some(Child::new(f,ctx,n)?),
            8..=11=>{
                let style=self.intern_style(text_style,d[3]!=0);
                match d[0]{
                    8=>{self.atomic=Some((n,style));return Ok(Some(f.ask_intrinsic(ctx,n)))}
                    9=>{self.shrink=Some((n,style));return Ok(Some(f.ask_intrinsic(ctx,n)))}
                    10=>{
                        self.atomic=Some((n,style));
                        let mut space=f.child_space(ctx,n);space.new_formatting_context=true;
                        if d[4]!=0{
                            if let Available::Definite(_)=space.available[0]{
                                let m=sides(s.margin,space.percent_basis[0],calc)?;
                                let row=shrink_row(ctx.tree.style(ctx.node).writing,s,m,MinMaxSizes{min_content:Z,max_content:Z},space.available[0]);
                                space.available[0]=Available::Definite(u(issue(row)[2]));
                            }
                        }
                        return Ok(Some(f.ask_box(ctx,n,space)))
                    }
                    _=>{
                        let basis=f.metrics.inner(0);
                        let pad=sides(s.padding,basis,calc)?;let m=sides(s.margin,basis,calc)?;
                        let v=issue(box_row(self,s,pad,m,Some(style)));
                        self.bidi(ctx,n,style,true);
                        self.push(ItemKind::InlineBoxStart{node:n,direction:s.writing.direction,continuation:false,
                            padding_start:u(v[0]),border_start:u(v[1]),margin_start:u(v[2]),
                            vertical_align:self.styles[style].vertical_align,paint_only:culled(ctx,n,pad,m)},style);
                        let text=v[6] as usize;
                        if v[7]!=0{
                            let inherited=baseline(&self.styles[style]);
                            alloc::rc::Rc::make_mut(&mut self.styles).push(inherited);
                        }
                        let mut chain=self.stack.iter().rev().find_map(|x|x.style)
                            .and_then(|key|self.box_edges.get(&key)).cloned().unwrap_or_default();
                        if v[5]!=0{chain.push((text,[u(v[3]),u(v[4])]));}
                        if !chain.is_empty(){self.box_edges.insert(style,chain.clone());self.box_edges.insert(text,chain);}
                        self.text_cursor=Some((n,0,text));
                        self.stack.push(Span{node:n,next:0,style:Some(style)});
                    }
                }
            }
            _=>unreachable!()
        }
        Ok(Some(FrameStep::Continue))
    }
