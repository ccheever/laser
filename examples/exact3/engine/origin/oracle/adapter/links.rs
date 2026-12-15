    // K stores the full selection. This table only binds the selected
    // slots to their Rust dependency signatures.
    fn mask(self)->u32 {self.tags}
    fn from_mask(tags:u32)->Self {
        const PROJECTED:Projected=Projected {
            runner:&ProjectedOrderLinks::PROJECTED,interim:EditLink::PROJECTED,
            capture:None,check_stamps:notebook_write_stamps,
        };
        const RANKED:Ranked=Ranked {
            check_window:records::source::Plan::served_window,
            prepare:records::source::Plan::with_served_position,
            convert:|plan,rows|plan.convert(rows),
        };
        Self {
            tags,
            decode_mapped: [None,Some(served::Served::decode_mapped as served::DecodeMapped)][(tags&1) as usize],
            window:[None,Some(&WindowLinks::EXTENDED)][((tags>>1)&1) as usize],
            ranked:[None,Some(&RANKED)][((tags>>2)&1) as usize],
            projected:match tags&40 {0=>None,8=>Some(&PROJECTED),40=>Self::NOTEBOOK.projected,_=>unreachable!()},
            paging:match tags&80 {0=>None,16=>Some(&PageLinks::PAGED),80=>Some(&PageLinks::PAGED_MAPPED),_=>unreachable!()},
        }
    }
