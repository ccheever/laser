    fn for_plan(opened: &CollectionPlan) -> Self {
        let tag=crate::at_bridge::at_selection_origin_kind(at_origin_facts(opened)).unwrap();
        [Self::Flat,Self::Projected,Self::Notebook][tag as usize]
    }

    pub(crate) fn constructor(self) -> &'static str {
        at_origin_recipe(self).0
    }

    pub(crate) fn check(self, opened: CollectionPlan) -> Result<Self> {
        let mut dst=vec![0;128];
        loop {
            let n=crate::at_bridge::at_selection_origin_check(at_origin_facts(&opened),
                self as u32,opened.declaration().name.as_bytes(),&mut dst).unwrap();
            match n {
                0=>return Ok(self),
                -1=>dst.resize(2*dst.len(),0),
                size if size>0=>{
                    dst.truncate(size as usize);
                    return Err(String::from_utf8(dst).unwrap().into())
                }
                _=>unreachable!()
            }
        }
    }

    pub(crate) fn features(self) -> &'static [&'static str] {
        at_origin_recipe(self).1
    }
