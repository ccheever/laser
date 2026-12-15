use super::*;
fn word(bytes: &mut &[u8], n: usize) -> u64 {
    let mut buf = [0; 8];
    buf[..n].copy_from_slice(&bytes[..n]);
    *bytes = &bytes[n..];
    u64::from_le_bytes(buf)
}
fn num(bytes: &mut &[u8]) -> u32 {
    word(bytes, 4) as u32
}
fn list(bytes: &mut &[u8], n: u32) -> Vec<u32> {
    (0..n).map(|_| num(bytes)).collect()
}

pub(super) fn decode(code: u32, mut b: &[u8]) -> Outcome {
    use Rule::*;
    match code {
        0 => Outcome::New,
        2 => Outcome::NotAByteStore,
        3 => Outcome::DifferentStoreKind {
            found: StoreKind::NativeFileDirectory,
        },
        4 => Outcome::DifferentStoreKind {
            found: StoreKind::Sqlite,
        },
        65536..=131071 => Outcome::Unsupported {
            format: u16::try_from(code - 65536).unwrap(),
        },
        10..=20 => Outcome::CannotRecover(
            [
                NoManifest,
                Manifest,
                Missing,
                Header,
                FirstUnit,
                LostFlushed,
                Entries,
                Sequence,
                RunFooter,
                RunIndex,
                RunBlock,
            ][code as usize - 10],
        ),
        1 => {
            let epoch = word(&mut b, 8);
            let last_commit = word(&mut b, 8);
            let id = num(&mut b);
            let (r, l, d, count) = (num(&mut b), num(&mut b), num(&mut b), num(&mut b));
            let runs = list(&mut b, r);
            let logs = list(&mut b, l);
            let debris = list(&mut b, d);
            let rows = (0..count)
                .map(|_| {
                    let (k, v) = (num(&mut b) as usize, num(&mut b) as usize);
                    let row = (b[..k].to_vec(), b[k..k + v].to_vec());
                    b = &b[k + v..];
                    row
                })
                .collect();
            Outcome::Store(Store {
                epoch,
                last_commit,
                reserved: (id != 0).then_some(id),
                runs,
                logs,
                debris,
                rows,
            })
        }
        _ => panic!("K transport status {code}"),
    }
}

pub(super) fn read(files: &Files) -> Outcome {
    let mut input = Vec::new();
    let mut dir = Vec::new();
    for (&id, b) in files {
        dir.extend([id, u32::try_from(b.len()).unwrap()]);
        input.extend(b);
    }
    let mut dst = alloc::vec![0;36+dir.len()*2+input.len()*2];
    decode(kchecks::sr_read(&input, &dir, &mut dst).unwrap(), &dst)
}

type Image = BTreeMap<String, Vec<u8>>;
fn pack(image: &Image) -> (Vec<u8>, Vec<u8>, Vec<u32>, Vec<u8>) {
    let (mut data, mut names, mut lengths) = (Vec::new(), Vec::new(), Vec::new());
    for (name, bytes) in image {
        lengths.extend([
            u32::try_from(name.len()).unwrap(),
            u32::try_from(bytes.len()).unwrap(),
        ]);
        names.extend(name.as_bytes());
        data.extend(bytes);
    }
    let dst = alloc::vec![0;128+lengths.len()*4+data.len()*2];
    (data, names, lengths, dst)
}

pub(super) fn numbered(image: Image) -> Outcome {
    let (data, names, lengths, mut dst) = pack(&image);
    decode(
        kchecks::sr_directory(&data, &names, &lengths, &mut dst).unwrap(),
        &dst,
    )
}
pub(super) fn native(p: u128, selector: &[u8], files: &Image, mode: u32) -> Outcome {
    let (data, names, lengths, mut dst) = pack(files);
    decode(
        kchecks::sr_native(
            p as u64,
            (p >> 64) as u64,
            selector,
            &data,
            &names,
            &lengths,
            mode,
            &mut dst,
        )
        .unwrap(),
        &dst,
    )
}
pub(super) fn moving(
    p: u128,
    selector: &[u8],
    attempts: usize,
    mut now: impl FnMut() -> Image,
) -> Outcome {
    let mut progress = [0; 2];
    let mut prior = now();
    loop {
        let current = now();
        let (data, names, lengths, mut dst) = pack(&current);
        let before = prior.get("0").map(Vec::as_slice).unwrap_or_default();
        let code = kchecks::sr_moving(
            p as u64,
            (p >> 64) as u64,
            selector,
            before,
            &data,
            &names,
            &lengths,
            attempts.try_into().unwrap(),
            &mut progress,
            &mut dst,
        )
        .unwrap();
        match code {
            23 => continue,
            24 => prior = current,
            _ => return decode(code, &dst),
        }
    }
}
pub(super) fn directory(p: u128, s: &[u8]) -> Option<String> {
    let mut dst = [0; 32];
    kchecks::sr_native_directory(p as u64, (p >> 64) as u64, s, &mut dst)
        .unwrap()
        .then(|| String::from_utf8(dst.to_vec()).unwrap())
}
pub(super) fn head(s: &[u8], slots: &[u8]) -> Option<NativeHead> {
    let mut v = [0; 16];
    kchecks::sr_native_head(s, slots, &mut v)
        .unwrap()
        .then(|| NativeHead {
            generation: v[0],
            root: v[1],
            next: u32::try_from(v[2]).unwrap(),
            logs: [u32::try_from(v[3]).unwrap(), u32::try_from(v[4]).unwrap()],
            files: [u32::try_from(v[5]).unwrap(), u32::try_from(v[6]).unwrap()],
            identities: [v[7], v[8]],
            frames: [v[9], v[10]],
            ends: [v[11], v[12]],
            commit: v[13],
            durable: v[14],
            synced: v[15] != 0,
        })
}
pub(super) fn end(
    store: [u8; 16],
    file: u64,
    from: usize,
    b: &[u8],
) -> Result<(usize, bool), Outcome> {
    let p = u128::from_le_bytes(store);
    let mut dst = [0; 3];
    let status = kchecks::sr_native_log_end(
        p as u64,
        (p >> 64) as u64,
        file,
        from.try_into().unwrap(),
        b,
        &mut dst,
        &mut [],
    )
    .unwrap();
    if status == 0 {
        Ok((dst[0] as usize, dst[1] != 0))
    } else {
        Err(decode(status, &[]))
    }
}
