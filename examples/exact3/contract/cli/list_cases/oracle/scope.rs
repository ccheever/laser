use contract_types::{Ref,Ty};
type Pair=(String,Ref,Ty);
pub struct Scope {
    inner: contract_types::Scope,
    id: u32,
}
impl Default for Scope {
    fn default() -> Self {
        println!("scope\tstart\t0");
        Self { inner:Default::default(), id:0 }
    }
}
impl Clone for Scope {
    fn clone(&self) -> Self {
        static NEXT: std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(1);
        let id=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        println!("scope\tclone\t{id}\t{}",self.id);
        Self { inner:self.inner.clone(),id }
    }
}
fn fields(r:Ref,t:&Ty)->String {
    let (kind,i)=match r {
        Ref::Slot(i)=>(0,i),Ref::Param(i)=>(6,i),Ref::Item(i)=>(7,i),
        Ref::Bound(i)=>(9,i),_=>unreachable!()
    };
    format!("{kind}\t{i}\t{t:?}")
}
impl Scope {
    pub fn push(&mut self,names:Vec<Pair>) {
        println!("scope\tpush\t{}\t0",self.id);
        for (name,r,t) in &names {println!("scope\tbind\t{}\t{name}\t{}",self.id,fields(*r,t));}
        self.inner.push(names);
    }
    pub fn push_region(&mut self,name:Option<Pair>) {
        println!("scope\tpush\t{}\t1",self.id);
        if let Some((n,r,t))=&name {println!("scope\tbind\t{}\t{n}\t{}",self.id,fields(*r,t));}
        self.inner.push_region(name);
    }
    pub fn region_depth(&self)->u32 {
        let n=self.inner.region_depth();
        println!("scope\tdepth\t{}\t{n}",self.id);
        n
    }
    pub fn lookup(&self,name:&str)->Option<(Ref,&Ty)> {
        let result=self.inner.lookup(name);
        let text=result.map(|(r,t)|fields(r,t)).unwrap_or_else(||"none".into());
        println!("scope\tlookup\t{}\t{name}\t{text}",self.id);
        result
    }
    pub fn pop(&mut self) {
        println!("scope\tpop\t{}",self.id);
        self.inner.pop()
    }
}
