#[allow(dead_code,unused_imports)]
mod cohort_ffi {include!(concat!(env!("OUT_DIR"),"/cohort.rs"));}

// One generation for a rendered occurrence, its enclosing paths and
// every value reachable from them. The mounted graph still supplies
// Rc-backed Values. Keep only those external allocation identities.
struct Batch {
    store:core::cell::RefCell<cohort_ffi::host::Session>,
    generation:u64,
    heaps:Vec<Option<Value>>,
    contexts:Vec<Context<Value>>,
    calls:Vec<alloc::rc::Rc<exact_core_regions::template::Call>>,
}
impl Batch {
    fn new()->Self{
        use core::sync::atomic::{AtomicU64,Ordering};
        static NEXT:AtomicU64=AtomicU64::new(1);
        let generation=NEXT.try_update(Ordering::Relaxed,Ordering::Relaxed,|g|g.checked_add(1)).unwrap();
        let mut store=cohort_ffi::host::Session::new(1).unwrap();
        store.create(0).unwrap();
        assert!(store.begin(0,generation).unwrap());
        Self{store:core::cell::RefCell::new(store),generation,heaps:Vec::new(),contexts:Vec::new(),calls:Vec::new()}
    }
    fn part(&mut self,v:&Value){
        let (tag,bits,bytes)=match v {
            Value::Unit=>(4,0,&[][..]),
            Value::Number(n)=>(0,n.to_bits(),&[][..]),
            Value::Bool(b)=>(1,u64::from(*b),&[][..]),
            Value::HeapStr(_)|Value::InlineStr(_)=>(2,0,v.as_str().unwrap().as_bytes()),
            Value::Option(None)=>(5,0,&[][..]),
            Value::Option(Some(x))=>{self.part(x);(5,1,&[][..])}
            Value::List(items)|Value::Record(items)=>{
                for x in items.iter(){self.part(x);}
                (if matches!(v,Value::List(_)){6}else{7},items.len() as u64,&[][..])
            }
        };
        assert!(self.store.get_mut().part(0,self.generation,tag,bits,bytes).unwrap());
    }
    fn push(&mut self,value:Value){
        self.part(&value);
        self.heaps.push(match value{
            Value::HeapStr(_)|Value::List(_)|Value::Record(_)|Value::Option(Some(_))=>Some(value),
            _=>None,
        });
    }
    fn publish(mut self,key:Value,item:Value,key_bytes:usize,bytes:usize,own:bool,nested:usize)->alloc::rc::Rc<Self>{
        self.push(key);
        self.push(item);
        assert!(self.store.get_mut().publish(0,self.generation,key_bytes as u64,bytes as u64,
            own,nested.try_into().unwrap()).unwrap());
        alloc::rc::Rc::new(self)
    }
    fn row(&self)->[u64;6]{
        let mut row=[0;6];
        assert!(self.store.borrow_mut().row(0,self.generation,&mut row).unwrap());
        row
    }
    fn value(&self,id:u64)->Value{
        let mut words=[0;2];
        let mut text=[0;14];
        assert!(self.store.borrow_mut().read(0,self.generation,id.try_into().unwrap(),&mut words,&mut text).unwrap());
        match words[0] {
            0=>Value::Number(f64::from_bits(words[1])),
            1=>Value::Bool(words[1]!=0),
            3=>Value::str(core::str::from_utf8(&text[..words[1] as usize]).unwrap()),
            4=>Value::Unit,
            5 if words[1]==0=>Value::NONE,
            2|5|6|7=>self.heaps[id as usize-1].as_ref().unwrap().clone(),
            _=>unreachable!(),
        }
    }
}
impl Drop for Batch{
    fn drop(&mut self){
        assert!(self.store.get_mut().release(0,self.generation).unwrap());
        self.store.get_mut().destroy(0).unwrap();
    }
}
impl Kept{
    fn key(&self)->Value{self.batch.value(self.batch.row()[0])}
    fn item(&self)->Value{self.batch.value(self.batch.row()[1])}
}
