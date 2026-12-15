/// Execute one operation per K request. Path bytes are opaque to the ABI.
pub fn read(path: &Path, root: &Path) -> Result<Vec<u8>, Unread> {
    use std::{fs, io};
    let mut job = [0; 10];
    let mut request = [0; 8];
    let mut file: Option<fs::File> = None;
    let mut real = std::path::PathBuf::new();
    let mut base = std::path::PathBuf::new();
    let mut bytes = Vec::new();
    let mut failure = None;
    let mut status = asset_ffi::cl_assets_file_begin(1, &mut job).unwrap();
    while status == 3 {
        assert_eq!(asset_ffi::cl_assets_request(&job, &mut request).unwrap(), 3);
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
                        base = root.canonicalize()?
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
    match job[7] {
        0 => {
            bytes.truncate(job[6] as usize);
            Ok(bytes)
        }
        1 => Err(Unread::Missing(failure.unwrap())),
        2 => Err(Unread::Leaves),
        3 => Err(Unread::Failed(failure.unwrap())),
        _ => unreachable!(),
    }
}
