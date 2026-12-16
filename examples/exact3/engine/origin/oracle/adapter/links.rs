    // K stores the full selection. This table only binds the selected
    // slots to their Rust dependency signatures.
    fn mask(self)->u32 {self.tags}
    fn from_mask(tags:u32)->Self { Self{tags} }
    pub(super) fn bindings(self)->Bound {
        let slots=k::eo_bind(self.tags).unwrap();
        const PROJECTED:Projected=Projected {
            runner:&ProjectedOrderLinks::PROJECTED,interim:EditLink::PROJECTED,
            capture:None,check_stamps:notebook_write_stamps,
        };
        const RANKED:Ranked=Ranked {
            check_window:records::source::Plan::served_window,
            prepare:records::source::Plan::with_served_position,
            convert:|plan,rows|plan.convert(rows),
        };
        const STAMPED:Projected=Projected {
            runner:&ProjectedOrderLinks::PROJECTED,interim:EditLink::PROJECTED,
            capture:Some(true),check_stamps:notebook_write_stamps,
        };
        Bound {
            decode_mapped: [None,Some(served::Served::decode_mapped as served::DecodeMapped)][slots.mapped as usize],
            window:[None,Some(&WindowLinks::EXTENDED)][slots.window as usize],
            ranked:[None,Some(&RANKED)][slots.ranked as usize],
            projected:[None,Some(&PROJECTED),Some(&STAMPED)][slots.projected as usize],
            paging:[None,Some(&PageLinks::PAGED),Some(&PageLinks::PAGED_MAPPED)][slots.paging as usize],
        }
    }
