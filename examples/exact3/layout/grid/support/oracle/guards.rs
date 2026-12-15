// The Rust guard definitions are copied verbatim into a module with
// a recording arena. Only release requests cross this mock API.
#[derive(Clone,Default)]
struct FragmentArena(std::rc::Rc<std::cell::RefCell<Vec<u32>>>);
impl FragmentArena {
    fn release(&self,id:FragmentId) {self.0.borrow_mut().push(id.0);}
    fn retire_values<T>(&self,iter:impl IntoIterator<Item=T>) {iter.into_iter().for_each(drop);}
}
fn capture(len:usize,mask:u32) {
    let arena=FragmentArena::default();
    let mut guard=PrebuiltGuard::new(&arena,len);
    for i in 0..len {
        if mask&(1<<i)!=0 {
            guard.set(i,FragmentId(i as u32));
            guard.set(i,FragmentId(64+i as u32));
        }
    }
    let mut got=vec![];
    for i in (0..len).step_by(2) {
        got.push(guard.take(i).map_or(0,|v|v.0+1));
        assert!(guard.take(i).is_none());
    }
    drop(guard);
    let mut refs=ChildFragments::default();
    refs.arena=Some(arena.clone());
    for i in 0..len {refs.retained.push(FragmentId(128+i as u32));}
    if mask&1!=0 {refs.root=Some(FragmentId(0));}
    drop(refs);
    let mut words=vec![len as u32,mask,got.len() as u32];
    words.extend(got);
    words.extend(arena.0.borrow().iter());
    super::emit(7,&words,&[]);
}
pub(super) fn cases() {
    for n in [0,1,2,7,8,9,16] {for mask in [0,1,2,0xa55a,0xffff] {capture(n,mask);}}
}
