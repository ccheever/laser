                let i=*cell-self.start;
                let visual_level=self.order_levels[i];
                let inherited=match up.flatten(){
                    None=>u32::MAX,Some(Leaf::Text(_))=>0,Some(Leaf::Hyphen)=>1,
                    Some(Leaf::Tab(_))=>2,Some(Leaf::Box(..))=>3,Some(Leaf::Atomic(_))=>4,
                };
                let plan=k::te_paint_leaf_plan(c.end_slot(*cell as u32),self.first as u32,
                    self.ink_end as u32,*index as u32,self.slots[i].opening_box.map_or(u32::MAX,|j|j as u32),
                    visual_level.map_or(256,u32::from),piece_level.map_or(256,u32::from),inherited,up.is_none(),
                    bx.culled,p.settings.applies(PlaceRule::DiscretionaryPiece),
                    self.hyphen_end==Some(p.flow.byte(*cell+1)),self.b.kind as u32).unwrap();
                let leaf=*up.get_or_insert_with(||match plan.kind {
                    0=>Some(Leaf::Text(*index)),2=>Some(Leaf::Tab(*index)),
                    4=>Some(Leaf::Atomic(p.flow.atomic(*cell).unwrap().node)),
                    _=>None
                });
