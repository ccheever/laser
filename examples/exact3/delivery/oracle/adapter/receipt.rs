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

#[derive(Default)]
struct Installed {
    names: Vec<u8>,
    ends: Vec<u32>,
    rows: Vec<Blob>,
    wide: Vec<(String, Blob)>,
}
impl Installed {
    fn new(assets:BTreeMap<String,Blob>,limit:usize)->Self {
        let mut table=Self::default();
        let size=assets.keys().try_fold(0usize, |n,key| n.checked_add(key.len()));
        if size.map_or(true,|n| n>limit) || assets.len()>limit {
            table.wide=assets.into_iter().collect();
        } else {
            for (name,row) in assets {
                table.names.extend(name.as_bytes());
                table.ends.push(table.names.len() as u32);
                table.rows.push(row);
            }
        }
        table
    }

    fn lookup(&self,name:&[u8],window:usize)->Option<Blob> {
        if self.wide.is_empty() && name.len()<=u32::MAX as usize {
            let at=protocol::del_asset_lookup(&self.names,&self.ends,name).unwrap();
            return self.rows.get(at as usize).copied();
        }
        let count=self.wide.len() as u64;
        let mut state=[0;4];
        let mut action=protocol::del_wide_lookup(&mut state,true,count,&[],&[],false).unwrap();
        loop {
            match action {
                0=>return None,
                2=>return Some(self.wide[state[2] as usize].1),
                1=>{
                    let at=state[3] as usize;
                    let a=&self.wide[state[2] as usize].0.as_bytes()[at..];
                    let b=&name[at..];
                    action=protocol::del_wide_lookup(&mut state,false,count,
                        &a[..a.len().min(window)],&b[..b.len().min(window)],
                        a.len()>window || b.len()>window).unwrap();
                }
                _=>unreachable!(),
            }
        }
    }
}

pub struct Generation {
    handle: u32,
    directory: PathBuf,
    provider: Option<Arc<dyn EmbeddedAssets>>,
    _pin: Option<record::Lock>,
    table: Installed,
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
            table: Installed::default(),
        }
    }
    pub(crate) fn installed(
        root: &Path,
        assets: BTreeMap<String, Blob>,
        pin: record::Lock,
    ) -> Self {
        Self {
            handle: protocol::del_source_handle(false).unwrap(),
            directory: root.into(),
            provider: None,
            _pin: Some(pin),
            table: Installed::new(assets,u32::MAX as usize),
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
                        blob=self.table.lookup(name.as_bytes(),16*1024*1024);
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
