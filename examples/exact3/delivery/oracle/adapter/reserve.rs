pub fn new(root: &Path) -> Result<Self> {
    let mut _lock = None;
    let mut parent = None;
    let mut nonce = std::time::Duration::ZERO;
    let mut name = String::new();
    let mut dir = None;
    let mut file = None;
    let mut lease = None;
    let mut j = [0; 2];
    let (mut op, mut status) = (0, 0);
    let mut error = None;
    loop {
        op = delivery_k::assets::del_reserve(&mut j, op, status).unwrap();
        match op {
            8 => {
                return Ok(Self {
                    _lease: lease.unwrap(),
                    parent: parent.unwrap(),
                    name,
                    dir: dir.unwrap(),
                })
            }
            9 => return Err(error.unwrap()),
            10 => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "delivery transfer names are busy",
                )
                .into())
            }
            11 => return Err(Error::StaleRelease),
            _ => {}
        }
        let result = (|| -> Result<u32> {
            match op {
                1 => _lock = Some(record::transaction(root)?),
                2 => parent = Some(Directory::open(root)?.ensure("tmp")?),
                3 => {
                    nonce = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                }
                4 => {
                    let mut bytes = [0; 53];
                    let n = protocol::del_temp_name(
                        &mut bytes,
                        std::process::id(),
                        j[1],
                        nonce.as_secs(),
                        nonce.subsec_nanos(),
                    )
                    .unwrap();
                    name = String::from_utf8(bytes[..n as usize].to_vec()).unwrap();
                    match parent.as_ref().unwrap().create(&name) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(1),
                        Err(e) => return Err(e.into()),
                    }
                }
                5 => {
                    dir = parent.as_ref().unwrap().child(&name)?;
                    if dir.is_none() {
                        return Ok(2);
                    }
                }
                6 => file = Some(dir.as_ref().unwrap().create_file(PIN)?),
                7 => {
                    lease = record::try_lock(file.take().unwrap(), false)?;
                    if lease.is_none() {
                        return Ok(2);
                    }
                }
                _ => unreachable!(),
            }
            Ok(0)
        })();
        status = result.unwrap_or_else(|e| {
            error = Some(e);
            3
        });
    }
}
