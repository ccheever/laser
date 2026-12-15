// Lend one typed owner at the index K requests. The palette and the
// attachment tables have the same optional-view and owner ordering.
trait Loan {
    fn loan(&self)->([u32;5],&[u8]);
}
impl Loan for Key {
    fn loan(&self)->([u32;5],&[u8]) { owner_words(self.0,&self.1) }
}
impl Loan for Host {
    fn loan(&self)->([u32;5],&[u8]) { self.key.loan() }
}
impl Loan for Socket {
    fn loan(&self)->([u32;5],&[u8]) { self.key.loan() }
}
impl Loan for u64 {
    fn loan(&self)->([u32;5],&[u8]) { ([0,0,0,(*self>>32) as u32,*self as u32],&[]) }
}
impl Loan for u32 {
    fn loan(&self)->([u32;5],&[u8]) { ([0,0,0,0,*self],&[]) }
}
impl Loan for (u64,Vec<u8>) {
    fn loan(&self)->([u32;5],&[u8]) { self.0.loan() }
}
fn index<T:Loan,U:Loan>(rows:&[T],wanted:&U)->Result<usize,usize>{
    let (target,key)=wanted.loan();
    let mut q=k::g3_animation_seek(0,rows.len() as u32,&target,key,&[],&[]).unwrap();
    while q.detail==1 {
        let (row,text)=rows[q.completed as usize].loan();
        q=k::g3_animation_seek((q.remaining>>32) as u32,q.remaining as u32,&target,key,&row,text).unwrap();
    }
    match q.detail {2=>Ok(q.completed as usize),3=>Err(q.completed as usize),_=>unreachable!()}
}
fn insert<T:Loan>(rows:&mut Vec<T>,value:T) {
    if let Err(at)=index(rows,&value){rows.insert(at,value);}
}
fn erase<T:Loan>(rows:&mut Vec<T>,value:&T) {
    if let Ok(at)=index(rows,value){rows.remove(at);}
}
fn visible(scope:Option<ViewId>,view:ViewId)->bool{
    k::g3_socket_visible(scope_id(scope),scope_id(Some(view)),false).unwrap()
}
fn same(model:Option<u64>,handle:u64)->bool{
    k::g3_socket_arrived(model.is_some(),model.unwrap_or_default(),handle).unwrap()
}
