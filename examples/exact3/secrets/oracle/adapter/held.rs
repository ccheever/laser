#[cfg(test)]
use std::cell::Cell;

#[allow(dead_code,unused_imports)]
mod held { include!(env!("HELD_RS")); }

// A request borrows the session for the duration of one K call. No
// borrow survives into the user's permit callback.
struct Held(std::cell::RefCell<held::host::Session>);

impl Held {
    fn new(header:&[u8],path:&Path) -> io::Result<Self> {
        let mut s=held::host::Session::new(1).map_err(super::trace_error)?;
        s.create(0).map_err(super::trace_error)?;
        if s.retain(0,header,path.as_os_str().as_encoded_bytes()).map_err(super::trace_error)?!=0 {
            return Err(io::Error::other("lease storage failed"));
        }
        Ok(Self(std::cell::RefCell::new(s)))
    }

    fn marker(&self)->io::Result<Vec<u8>> {
        let mut s=self.0.borrow_mut();
        let n=s.held_marker(0,&mut []).map_err(super::trace_error)?;
        let mut dst=vec![0;n as usize];
        s.held_marker(0,&mut dst).map_err(super::trace_error)?;
        Ok(dst)
    }

    fn pending(&self,step:u32,ok:bool)->io::Result<u32> {
        self.0.borrow_mut().pending_action(0,step,ok).map_err(super::trace_error)
    }
}
