use super::*;
use super::prebuilt::k;

pub fn pack_dev_sim(out: &Path, commit: &str) -> Result<PathBuf> {
    pack(true, out, commit)
}
pub fn pack_dev_device(out: &Path, commit: &str) -> Result<PathBuf> {
    pack(false, out, commit)
}

fn pack(sim: bool, out: &Path, commit: &str) -> Result<PathBuf> {
    let word = |index| {
        let size=k::at_prebuilt_pack_word(sim,index,&mut []).unwrap();
        let mut buf=vec![0;(-size) as usize];
        let n = k::at_prebuilt_pack_word(sim, index, &mut buf).unwrap();
        String::from_utf8(buf[..n.try_into().unwrap()].to_vec()).unwrap()
    };
    let dst = out.join(word(0));
    let manifest = out.join(word(2));
    let mut src = PathBuf::new();
    let mut map = PathBuf::new();
    let mut exec = Vec::new();
    let mut size = 0;
    let mut raw = Vec::new();
    let mut ledger_bytes = Vec::new();
    let mut json = Vec::new();
    let mut sdk = [String::new(), String::new(), String::new()];
    let mut state = [0; 11];
    let mut op = 0;
    let advance = if sim { k::at_pack_dev_sim } else { k::at_pack_dev_device };
    loop {
        let reply = (|| -> Result<u32> {
            let io = |e: std::io::Error| e.to_string();
            match op {
                0 => (),
                1 => {
                    let host = prebuilt::prepare_for(ResidentKind::Core, |_| Ok(()))?.host;
                    src = host.join(word(3));
                    map = host.join(word(4));
                }
                2 => src = core_product::build_dev_device()?.bundle,
                3 => map = src.parent().ok_or_else(||word(18))?.join(word(4)),
                4 => {
                    if k::at_prebuilt_commit(commit.as_bytes(), &mut [0;40]).unwrap() == 0 {
                        let size=k::at_prebuilt_commit_error(commit.as_bytes(),&mut []).unwrap();
                        let mut buf=vec![0;(-size) as usize];
                        assert_eq!(k::at_prebuilt_commit_error(commit.as_bytes(),&mut buf).unwrap(),-size);
                        return Err(String::from_utf8(buf).unwrap().into())
                    }
                }
                5 => return Ok(dst.exists() as u32),
                6 => fs::remove_dir_all(&dst).map_err(io)?,
                7 => resident::copy(&src, &dst)?,
                8 => return Ok(dst.join(word(6)).exists() as u32),
                9 => fs::remove_dir_all(dst.join(word(6))).map_err(io)?,
                10..=17 => {
                    let p = dst.join(word(7+(op-10)/2));
                    if op%2==0 {return Ok(p.is_file() as u32)}
                    fs::remove_file(p).map_err(io)?;
                }
                18 => exec = fs::read(dst.join(word(5))).map_err(io)?,
                19 => size = exec.len() as u64,
                20 => raw = fs::read(&map).map_err(io)?,
                21 => {
                    let n=k::at_prebuilt_ledger(&raw,size,&mut []).unwrap();
                    if n>=0 {return Err("ledger capacity".into())}
                    ledger_bytes.resize((-n) as usize,0);
                    assert_eq!(k::at_prebuilt_ledger(&raw,size,&mut ledger_bytes).unwrap(),-n);
                    if ledger_bytes[0]!=0 {
                        return Err(String::from_utf8(ledger_bytes[1..].to_vec()).unwrap().into());
                    }
                }
                22 => fs::write(out.join(word(1)), &ledger_bytes[1..]).map_err(io)?,
                23|24 => sdk[(op-23) as usize] = run(&word(12), &[word(13),word(11),word(op-9)])?,
                25 => sdk[2] = run(&word(16), &[word(17)])?,
                26 => {
                    let mut scratch = vec![0; sdk[2].len()+32];
                    let mut write = |buf:&mut [u8]| k::at_prebuilt_manifest(sim,commit.as_bytes(),
                        &exec,sdk[0].as_bytes(),sdk[1].as_bytes(),sdk[2].as_bytes(),&mut scratch,buf).unwrap();
                    let n = write(&mut []);
                    assert!(n<0);
                    json.resize((-n) as usize,0);
                    assert_eq!(write(&mut json),-n);
                }
                27 => fs::write(&manifest, &json).map_err(io)?,
                _ => unreachable!(),
            }
            Ok(0)
        })();
        let seq = state[1];
        op = advance(&mut state,1,seq,op,reply.is_err() as u32,
            reply.as_ref().copied().unwrap_or(0),false).unwrap();
        reply?;
        if op==28 {return Ok(manifest)}
    }
}
