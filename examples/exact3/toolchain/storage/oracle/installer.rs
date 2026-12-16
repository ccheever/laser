// Single-effect driver for storage/install.lsrk. Rust handles OS values
// and retains failures until K selects the ticket that is returned.
pub(crate) fn install(
    kind: u32,
    root: &Path,
    to: &Path,
    hash: &str,
    bytes: &[u8],
    held: bool,
    durable: bool,
    executable: bool,
) -> Result<(bool, std::path::PathBuf)> {
    use std::{
        fs,
        io::Write,
        os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    };
    let mut stage = root.to_owned();
    let mut path = root.to_owned();
    let mut file = None;
    let mut lock = None;
    let mut job = [0; 20];
    let mut reply = [0; 3];
    let mut previous = Vec::new();
    let mut action = 0;
    let mut pending = None;
    let mut retained = None;
    loop {
        let op = xtc::xtc_cache_install(
            action, kind, held, durable, executable, bytes, &previous, &mut job, &reply,
        )
        .unwrap();
        // K retains the rename error while probing a competing publication,
        // or the selected failure while draining files and locks.
        if let Some((ticket, e)) = pending.take() {
            if ticket == job[11] || ticket == job[16] {
                retained = Some((ticket, e));
            }
        }
        if op == 0 {
            break;
        }
        action = 1;
        reply = [job[1], 0, 0];
        if op == 2 {
            match drive(
                rustix::fs::CWD,
                root,
                8,
                0,
                "toolchain.io",
                "toolchain.io",
                |_, _| {},
            ) {
                Ok(loan) => lock = loan.unwrap().file,
                Err(e) => {
                    pending = Some((job[1], e));
                    reply[1] = 1;
                }
            }
            continue;
        }
        let result = (|| -> io::Result<()> {
            match op {
                1 => previous = fs::read(to.join(".complete.json"))?,
                3 => {
                    let mut buf = vec![0; hash.len() + 50];
                    let n = xtc::xtc_cache_stage_name(
                        hash.as_bytes(),
                        std::process::id().into(),
                        job[3],
                        &mut buf,
                    )
                    .unwrap();
                    stage = root.join(OsStr::from_bytes(&buf[..n as usize]));
                    fs::DirBuilder::new().mode(job[6] as u32).create(&stage)?;
                    path = stage.join(".complete.json");
                }
                4 => {
                    file = Some(
                        fs::OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .mode(job[6] as u32)
                            .open(&path)?,
                    )
                }
                5 => {
                    reply[2] = file
                        .as_mut()
                        .unwrap()
                        .write(&bytes[job[4] as usize..(job[4] + job[5]) as usize])?
                        as u64
                }
                6 => drop(file.take().unwrap()),
                7 => file = Some(File::open(if job[2] == 4 { to } else { &path })?),
                8 => file.as_ref().unwrap().sync_all()?,
                9 => {
                    if kind == 1 {
                        fs::rename(&stage, to)?
                    } else {
                        fs::rename(&path, to.join(".complete.json"))?
                    }
                }
                10 => fs::remove_dir_all(&stage)?,
                11 => {
                    fs::metadata(to)?;
                }
                12 => drop(lock.take().unwrap()),
                13 => fs::DirBuilder::new()
                    .recursive(true)
                    .mode(job[6] as u32)
                    .create(path.parent().unwrap())?,
                14 => fs::set_permissions(&path, fs::Permissions::from_mode(job[6] as u32))?,
                _ => panic!("invalid install request {op}"),
            }
            Ok(())
        })();
        if let Err(e) = result {
            reply[1] = e.raw_os_error().unwrap_or(-1) as u64;
            pending = Some((job[1], Refusal::new("toolchain.io", e.to_string())));
        }
    }
    observe();
    assert!(file.is_none() && lock.is_none());
    if job[18] != 0 {
        return Err(Refusal::new(
            "toolchain.io",
            "failed to write whole buffer".to_owned(),
        ));
    }
    if job[10] != 0 {
        let (ticket, error) = retained.unwrap();
        assert_eq!(ticket, job[11]);
        return Err(error);
    }
    Ok((job[15] != 0, stage))
}
