                if plan.split!=0{
                    self.pieces.fragment(*index,*cell,*visual,[plan.before!=0,plan.after!=0],*interval);
                }
                if plan.emit!=0 {
                    let style=p.flow.style(*cell);
                    let item=self.slots[i].text_item;
                    let level=plan.level.try_into().ok();
                    let mut emit=|tag,bounds|self.pieces.leaf(*index,tag,item,level,bounds,*visual,*baseline,style);
                    match plan.discretionary{
                        1=>{emit(leaf,[content[0];2]);emit(Some(Leaf{tag:1,index:0,detail:0}),*content);}
                        2=>{emit(Some(Leaf{tag:1,index:0,detail:0}),*content);emit(leaf,[content[1];2]);}
                        3 if hyphen::hidden_piece(p,*cell,self.start,self.end)=>emit(None,*content),
                        _=>emit(leaf,*content)
                    }
                }
                if plan.owned!=0{
                    *up=Some(Some(self.pieces.descendant(*index)));
                }
