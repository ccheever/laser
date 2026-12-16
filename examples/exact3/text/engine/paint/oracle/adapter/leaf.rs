                let i=*cell-self.start;
                let visual_level=self.order_levels[i];
                let inherited=up.flatten().map_or(u32::MAX,|v|v.tag);
                let plan=k::te_paint_leaf_plan(c.end_slot(*cell as u32),self.first as u32,
                    self.ink_end as u32,*index as u32,self.slots[i].opening_box.map_or(u32::MAX,|j|j as u32),
                    visual_level.map_or(256,u32::from),piece_level.map_or(256,u32::from),inherited,up.is_none(),
                    bx.culled,p.settings.applies(PlaceRule::DiscretionaryPiece),
                    self.hyphen_end==Some(p.flow.byte(*cell+1)),self.b.kind as u32).unwrap();
                let leaf=*up.get_or_insert_with(||match plan.kind {
                    0|2=>Some(Leaf{tag:plan.kind,index:*index as u32,detail:0}),
                    4=>{let a=p.flow.atomic(*cell).unwrap().node;Some(Leaf{tag:4,index:a.index,detail:a.generation})},
                    _=>None
                });
