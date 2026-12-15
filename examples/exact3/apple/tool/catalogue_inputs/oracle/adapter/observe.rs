fn at_ci_observation(value:&Option<FileState>)->Vec<u64>{
    let Some(s)=value else{return vec![]};
    #[allow(unused_mut)]
    let mut words=vec![1,s.identity.0,s.identity.1,s.changed.0 as u64,s.changed.1 as u64,
        s.modified.0 as u64,s.modified.1 as u64,s.size,s.link.0,s.link.1,s.link.2 as u64,s.link.3 as u64];
    #[cfg(target_os="linux")]
    if let Some(digest)=s.digest {
        words.extend(digest.chunks_exact(8).map(|bytes|u64::from_le_bytes(bytes.try_into().unwrap())));
    }
    words
}
