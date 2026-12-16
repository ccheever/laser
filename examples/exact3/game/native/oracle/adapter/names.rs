fn file_name(name: &str) -> String {
    let mut bytes=[0;133];
    let len=gn::gn_file_name(name.as_bytes(),&mut bytes).unwrap();
    assert_ne!(len,0);
    String::from_utf8(bytes[..len as usize].to_vec()).unwrap()
}

fn logical_name(file: &OsStr) -> Option<String> {
    let mut bytes=[0;64];
    let len=gn::gn_logical_name(file.as_encoded_bytes(),&mut bytes).unwrap();
    (len!=0).then(||String::from_utf8(bytes[..len as usize].to_vec()).unwrap())
}

pub fn default_store(application: &str) -> Result<PathBuf, String> {
    let platform=if cfg!(target_os="macos"){1}else if cfg!(target_os="linux"){2}else{0};
    let home=std::env::var_os("HOME").unwrap_or_default();
    let xdg=std::env::var_os("XDG_DATA_HOME").unwrap_or_default();
    let root=match gn::gn_default_store(platform,home.as_encoded_bytes(),xdg.as_encoded_bytes(),application.as_bytes()).unwrap() {
        1=>PathBuf::from(home).join("Library/Application Support"),
        2=>PathBuf::from(home).join(".local/share"),
        3=>PathBuf::from(xdg),
        4=>return Err(exact_game_durable::Refusal::Name.to_string()),
        _=>return Err("application data directory unavailable; fix: call Start::store with a directory".into()),
    };
    Ok(root.join(application))
}

fn encode_hex(bytes:&[u8])->String {
    let mut dst=vec![0;bytes.len().checked_mul(2).expect("hex output length")];
    // A valid input may expand past one ABI slice. Never hand a partial
    // byte to the encoder or a length over u32::MAX to either binding.
    const CHUNK:usize=1<<20;
    for (source,target) in bytes.chunks(CHUNK).zip(dst.chunks_mut(CHUNK*2)){
        let n=gn::base_hex(source,target).unwrap();
        assert_eq!(usize::try_from(n).unwrap(),target.len());
    }
    String::from_utf8(dst).unwrap()
}

fn decode_hex(s:&str)->Result<Vec<u8>,String> {
    let mut dst=vec![0;s.len()/2];
    match gn::gn_reload_decode(s.as_bytes(),&mut dst).unwrap(){
        0=>Ok(dst),
        1=>Err("odd-length hex string".into()),
        n=>Err(format!("invalid hex byte: {}",n-2)),
    }
}
