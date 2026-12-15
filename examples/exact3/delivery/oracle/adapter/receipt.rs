pub(crate) fn read_receipt(dir: &Directory, name: &str, blob: Blob) -> Result<Vec<u8>> {
    Ok(receipt(dir, name, 2, Some(blob))?.2.unwrap())
}
pub(crate) fn pin(dir: &Directory) -> Result<record::Lock> {
    Ok(receipt(dir, PIN, 1, None)?.1.unwrap())
}
pub(crate) fn recorded_length(dir: &Directory, name: &str) -> Result<Option<u64>> {
    Ok(receipt(dir, name, 0, None)?.0)
}

fn receipt(
    dir: &Directory,
    name: &str,
    kind: u32,
    blob: Option<Blob>,
) -> Result<(Option<u64>, Option<record::Lock>, Option<Vec<u8>>)> {
    let mut op = 0;
    let mut error = None;
    let mut file = None;
    let mut bytes = [0; 8];
    let (mut recorded, mut lock, mut data) = (None, None, None);
    let mut length = 0;
    let mut present = false;
    loop {
        op = protocol::del_receipt(kind, op, error.is_some(), present, length).unwrap();
        match op {
            4 | 5 => return Ok((recorded, lock, data)),
            6 => return Err(Error::StaleRelease),
            7 => return Err(error.unwrap()),
            _ => {}
        }
        error = (|| -> Result<()> {
            match (op, kind) {
                (1, _) => {
                    file = dir.open_file(name, false)?;
                    present = file.is_some();
                }
                (2, 0) => length = file.as_ref().unwrap().metadata()?.len(),
                (2, 1) => {
                    lock = record::try_lock(file.take().unwrap(), true)?;
                    present = lock.is_some();
                }
                (2, 2) => data = Some(snapshot(file.take().unwrap(), blob.unwrap())?),
                (3, 0) => {
                    file.as_mut().unwrap().read_exact(&mut bytes)?;
                    recorded = Some(protocol::del_length(&bytes).unwrap());
                }
                _ => unreachable!(),
            }
            Ok(())
        })()
        .err();
    }
}

pub struct Generation {
    handle: u32,
    directory: PathBuf,
    provider: Option<Arc<dyn EmbeddedAssets>>,
    _pin: Option<record::Lock>,
    names: Vec<u8>,
    ends: Vec<u32>,
    rows: Vec<Blob>,
}
pub struct Asset {
    data: Vec<u8>,
    position: [u64; 1],
}
impl Generation {
    pub(crate) fn embedded(assets: Arc<dyn EmbeddedAssets>, directory: PathBuf) -> Self {
        Self {
            handle: protocol::del_source_handle(true).unwrap(),
            directory,
            provider: Some(assets),
            _pin: None,
            names: vec![],
            ends: vec![],
            rows: vec![],
        }
    }
    pub(crate) fn installed(
        root: &Path,
        assets: BTreeMap<String, Blob>,
        pin: record::Lock,
    ) -> Self {
        let mut names = Vec::new();
        let mut ends = Vec::new();
        let mut rows = Vec::new();
        for (name, row) in assets {
            names.extend(name.as_bytes());
            ends.push(names.len().try_into().unwrap());
            rows.push(row);
        }
        Self {
            handle: protocol::del_source_handle(false).unwrap(),
            directory: root.into(),
            provider: None,
            _pin: Some(pin),
            names,
            ends,
            rows,
        }
    }
    pub fn open_asset(&self, name: &str) -> Result<Asset> {
        let mut op = 0;
        let mut error = None;
        let (mut file, mut blob, mut data) = (None, None, None);
        let mut present = false;
        loop {
            op = protocol::del_asset_open(self.handle, op, error.is_some(), present).unwrap();
            match op {
                7 => {
                    return Ok(Asset {
                        data: data.unwrap(),
                        position: [0],
                    })
                }
                8 => return Err(Error::MissingAsset(name.into())),
                9 => {
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        "delivery asset file is missing",
                    )
                    .into())
                }
                10 => return Err(error.unwrap()),
                _ => {}
            }
            error = (|| -> Result<()> {
                match op {
                    1 => {
                        blob = self.provider.as_ref().unwrap().get(name);
                        present = blob.is_some();
                    }
                    2 => {
                        let row =
                            protocol::del_asset_lookup(&self.names, &self.ends, name.as_bytes())
                                .unwrap();
                        blob = self.rows.get(row as usize).copied();
                        present = blob.is_some();
                    }
                    3 => check_asset_path(name)?,
                    4 => {
                        file = record::open(&self.directory.join(name))?;
                        present = file.is_some();
                    }
                    5 => {
                        file = open_blob(&self.directory, blob.unwrap().sha256)?;
                        present = file.is_some();
                    }
                    6 => data = Some(snapshot(file.take().unwrap(), blob.unwrap())?),
                    _ => unreachable!(),
                }
                Ok(())
            })()
            .err();
        }
    }
}
