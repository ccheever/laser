fn xtc_object(&self, kind: u32, value: &str, amount: Option<u64>) -> Result<Option<Vec<u8>>> {
    let label = ["head", "", "", "trust", "catalog", "record", "archive"][kind as usize];
    crate::xtc_transport::route(
        kind,
        value,
        matches!(self, Self::Url(_)),
        amount,
        |op, name, limit, missing, bounds, exact| match (op, self) {
            (1, Self::Directory(directory)) => {
                let path = PathBuf::from(name);
                directory
                    .read(name, move |root| {
                        release::read_at(root, &path, limit, "head", missing)
                    })
                    .map(Some)
            }
            (2, Self::Directory(directory)) => {
                let path = PathBuf::from(name);
                directory.read(name, move |root| {
                    local::read_confined_optional(root, &path, limit, bounds)
                })
            }
            (3, Self::Directory(directory)) => {
                let path = PathBuf::from(value);
                directory
                    .read(name, move |root| release::read_record(root, &path))
                    .map(Some)
            }
            (4, Self::Directory(directory)) => {
                let hash = value.to_owned();
                directory
                    .read(name, move |root| {
                        release::read_blob(root, &hash, exact.then_some(limit))
                    })
                    .map(Some)
            }
            (5, Self::Url(url)) => url.get(name, limit, label, missing, bounds).map(Some),
            (6, Self::Url(url)) => url.get_optional(name, limit, label, missing, bounds),
            _ => unreachable!(),
        },
    )
}
