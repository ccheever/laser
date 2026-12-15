// @needs_wake
crate::k::ai_key(&mut self.words, false, request).unwrap()
// @finish
crate::k::ai_key(&mut self.words, true, request).unwrap()
// @resume
*self = [Self::Ready, Self::Whole, Self::Waiting].into_iter().nth(crate::k::ai_recovery(0,0,0).unwrap() as usize).unwrap();
// @refused
let tag = match self { Self::Ready=>0, Self::Whole=>1, Self::Waiting=>2 };
*self = [Self::Ready, Self::Whole, Self::Waiting].into_iter().nth(crate::k::ai_recovery(tag,2,verdict as u32).unwrap() as usize).unwrap();
