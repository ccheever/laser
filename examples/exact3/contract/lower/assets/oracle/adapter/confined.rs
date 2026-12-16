/// Execute one operation per K request. Path bytes are opaque to the ABI.
pub fn read(path: &Path, root: &Path) -> Result<Vec<u8>, Unread> {
    execute(path, Some(root), false)
}

pub(crate) fn ordinary(path: &Path) -> std::io::Result<Vec<u8>> {
    execute(path, None, true).map_err(|reason| match reason {
        Unread::Failed(e) | Unread::Missing(e) => e,
        Unread::Leaves => unreachable!(),
    })
}

pub(super) fn execute(path: &Path, root: Option<&Path>, publish: bool) -> Result<Vec<u8>, Unread> {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::{fs, io};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let token = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut ends = Vec::new();
    let mut published = [0; 2];
    let mut job = [0; 15];
    let mut request = [0; 8];
    let mut file: Option<fs::File> = None;
    let mut real = std::path::PathBuf::new();
    let mut base = std::path::PathBuf::new();
    let mut bytes = Vec::new();
    let mut failure = None;
    let mut status = if publish {
        asset_ffi::cl_assets_read_open(token, root.is_some(), &mut job, &mut request).unwrap()
    } else {
        asset_ffi::cl_assets_file_begin(token, &mut job).unwrap()
    };
    while status == 3 {
        if !publish {
            assert_eq!(asset_ffi::cl_assets_request(&job, &mut request).unwrap(), 3);
        }
        let [
            generation,
            serial,
            op,
            mut handle,
            which,
            flags,
            offset,
            len,
        ] = request;
        let (mut x, mut y, mut count) = (0, 0, 0);
        let result = (|| -> io::Result<()> {
            match op {
                1 => {
                    file = Some(fs::File::open(path)?);
                    handle = 1;
                }
                2 => {
                    let m = match flags {
                        1 => path.symlink_metadata()?,
                        2 => file.as_ref().unwrap().metadata()?,
                        3 => fs::metadata(&real)?,
                        _ => unreachable!(),
                    };
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        (x, y) = (m.dev(), m.ino());
                    }
                    #[cfg(not(unix))]
                    {
                        (x, y) = (m.len(), u64::from(m.is_file()));
                    }
                }
                3 => {
                    bytes.resize(
                        usize::try_from(offset.checked_add(len).expect("read range")).unwrap(),
                        0,
                    );
                    count =
                        u64::try_from(file.as_mut().unwrap().read(&mut bytes[offset as usize..])?)
                            .unwrap();
                }
                5 => {
                    if which == 0 {
                        real = path.canonicalize()?
                    } else {
                        base = root.unwrap().canonicalize()?
                    }
                }
                6 => drop(file.take()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        let err = match result {
            Ok(()) => 0,
            Err(e) => {
                let kind = e.kind();
                failure = Some(e);
                match kind {
                    io::ErrorKind::NotFound => 1,
                    io::ErrorKind::Interrupted => 2,
                    _ => 3,
                }
            }
        };
        if publish {
            status = asset_ffi::cl_assets_read_complete(
                &mut job,
                &mut request,
                &ends,
                generation,
                serial,
                u32::try_from(handle).unwrap(),
                u32::try_from(err).unwrap(),
                u32::try_from(count).unwrap(),
                x,
                y,
                real.as_os_str().as_encoded_bytes(),
                base.as_os_str().as_encoded_bytes(),
                false,
                &mut published,
            )
            .unwrap();
            if job[12] > ends.len() as u64 {
                ends.push(job[14]);
            }
            continue;
        }
        status = asset_ffi::cl_icons_read_confined(
            &mut job,
            generation,
            serial,
            handle,
            err,
            count,
            x,
            y,
            real.as_os_str().as_encoded_bytes(),
            base.as_os_str().as_encoded_bytes(),
            false,
        )
        .unwrap();
    }
    assert!(status <= 1);
    let [length, reason] = if publish { published } else { [job[6], job[7]] };
    match reason {
        0 => {
            bytes.truncate(usize::try_from(length).unwrap());
            Ok(bytes)
        }
        1 => Err(Unread::Missing(failure.unwrap())),
        2 => Err(Unread::Leaves),
        3 => Err(Unread::Failed(failure.unwrap())),
        _ => unreachable!(),
    }
}
