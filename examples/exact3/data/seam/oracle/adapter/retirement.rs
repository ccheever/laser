//! Shared generation handles over K counters and published failure bytes.
use std::sync::{Arc, Mutex, OnceLock};

// One two-generation window per independently releasable handle.
// The next owner starts a fresh window on commit. Only the active
// generation holds an anchor, consumed by retirement or by final drop.
#[derive(Debug)]
struct Bank {
    slots: Mutex<[u32; 9]>,
    published: OnceLock<String>,
}

impl Bank {
    fn fresh() -> Arc<Self> {
        let mut slots=[0;9];
        assert_eq!(seam_k::seam_retirement_step(&mut slots,&mut[],0,0,&[],&mut[]).unwrap(),1);
        Arc::new(Self { slots:Mutex::new(slots), published:OnceLock::new() })
    }
    fn request(&self,op:u32) -> u32 {
        let mut slots=self.slots.lock().unwrap_or_else(|e|e.into_inner());
        seam_k::seam_retirement_step(&mut *slots,&mut[],op,1,&[],&mut[]).unwrap()
    }
}

struct Owner(Mutex<Arc<Bank>>);
impl Drop for Owner {
    fn drop(&mut self) {
        let current=self.0.get_mut().unwrap_or_else(|e|e.into_inner());
        assert_ne!(current.request(7),u32::MAX);
    }
}

#[derive(Clone)]
/// One current generation shared by callers.
pub struct ModuleIdentity(Arc<Owner>);
impl Default for ModuleIdentity {
    fn default()->Self { Self(Arc::new(Owner(Mutex::new(Bank::fresh())))) }
}
#[derive(Debug)]
/// A retained generation of a module.
pub struct ModuleInstance(Arc<Bank>);
impl Default for ModuleInstance {
    fn default()->Self { Self(Bank::fresh()) }
}
impl Clone for ModuleInstance {
    fn clone(&self)->Self {
        assert_eq!(self.0.request(2),1);
        Self(self.0.clone())
    }
}
impl Drop for ModuleInstance {
    fn drop(&mut self) { assert_ne!(self.0.request(7),u32::MAX); }
}

impl ModuleIdentity {
    /// Acquire the current generation.
    pub fn instance(&self) -> ModuleInstance {
        let current=self.0.0.lock().unwrap_or_else(|e|e.into_inner());
        assert_eq!(current.request(1),1);
        ModuleInstance(current.clone())
    }
    /// Publish a failure and replace the current generation.
    pub fn retire(&self,message:String) {
        let next=Bank::fresh();
        let mut bytes=vec![0;message.len()];
        let mut current=self.0.0.lock().unwrap_or_else(|e|e.into_inner());
        {
            let mut slots=current.slots.lock().unwrap_or_else(|e|e.into_inner());
            let result=seam_k::seam_retirement_step(&mut *slots,&mut bytes,3,1,message.as_bytes(),&mut[]).unwrap();
            assert_eq!(result,2);
            current.published.set(String::from_utf8(bytes).unwrap()).unwrap();
        }
        *current=next;
    }
}
impl PartialEq for ModuleInstance {
    fn eq(&self,other:&Self)->bool {
        seam_k::seam_retirement_same(Arc::as_ptr(&self.0) as u64,Arc::as_ptr(&other.0) as u64).unwrap()
    }
}
impl Eq for ModuleInstance {}
impl ModuleInstance {
    /// Borrow the reason for retirement, if any.
    pub fn failure(&self)->Option<&str> {
        let length=self.0.request(8);
        (length!=u32::MAX).then(|| &self.0.published.get().unwrap()[..length as usize])
    }
    /// Number of handles, including any live owner.
    pub fn strong_count(&self)->usize { self.0.request(6) as usize }
}
