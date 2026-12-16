    pub(crate) fn for_envelope(envelope: &[u8]) -> Result<Self> {
        let mut normalized=Vec::new();
        let mut scratch=Vec::new();
        let mut map=Vec::new();
        let mut message=Vec::new();
        let mut out=[0u64;2];
        loop {
            match crate::at_bridge::at_selection_wire_origin(envelope,&mut normalized,&mut scratch,
                                                             &mut map,&mut message,&mut out).unwrap() {
                0=>return Ok([Self::Flat,Self::Projected,Self::Notebook][out[0] as usize]),
                1=>return Err(String::from_utf8(message[..out[0] as usize].to_vec()).unwrap().into()),
                u32::MAX=>{
                    let size=usize::try_from(out[1]).unwrap();
                    match out[0] {
                        0 if size>normalized.len()=>normalized.resize(size,0),
                        1 if size>scratch.len()=>scratch.resize(size,0),
                        2 if size>map.len()=>map.resize(size,0),
                        3 if size>message.len()=>message.resize(size,0),
                        _=>panic!("invalid collection request {out:?}")
                    }
                }
                status=>panic!("collection ABI {status}")
            }
        }
    }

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
                -1=>dst.resize(at_views::larger(dst.len()),0),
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
