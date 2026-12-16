#[cfg(unix)]
#[allow(dead_code,unused_imports)]
mod trail { include!(env!("TRAIL_RS")); }

#[cfg(unix)]
struct SymlinkTraversal(trail::host::Session);

#[cfg(unix)]
impl SymlinkTraversal {
    fn new() -> io::Result<Self> {
        let mut session=trail::host::Session::new(1).map_err(trace_error)?;
        session.create(0).map_err(trace_error)?;
        Ok(Self(session))
    }

    fn note(&mut self, path: &Path, target: Option<&Path>, id: FileIdentity, replay: bool) -> io::Result<()> {
        let bytes=target.map_or(&[][..], |p|p.as_os_str().as_encoded_bytes());
        match self.0.note_hop(0,path.as_os_str().as_encoded_bytes(),bytes,id.device,id.index,target.is_some(),replay).map_err(trace_error)? {
            0=>Ok(()),
            1=>Err(io::Error::other("shorten the secret store's symlink chain")),
            _=>Err(io::Error::other("path trace storage failed")),
        }
    }

    fn path(&mut self, index:u32, dst:&mut Vec<u8>) -> io::Result<bool> {
        loop {
            let len=self.0.traced_path(0,index,dst).map_err(trace_error)?;
            match len {
                0=>return Ok(false),
                u32::MAX=>return Err(io::Error::other("path trace storage failed")),
                _ if (len as usize)<=dst.len()=>{dst.truncate(len as usize);return Ok(true)}
                _=>dst.resize(len as usize,0)
            }
        }
    }
}

#[cfg(unix)]
fn trace_error(e: impl std::fmt::Debug)->io::Error {
    io::Error::other(format!("path trace failed: {e:?}"))
}
