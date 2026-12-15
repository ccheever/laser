use delivery_k::assets as protocol;
pub(crate) fn release(root: &Path, digest: BlobDigest) -> Result<Option<Directory>> {
    Ok(locate(root, digest, true)?.0)
}
pub(crate) fn open_blob(root: &Path, digest: BlobDigest) -> Result<Option<File>> {
    Ok(locate(root, digest, false)?.1)
}
fn locate(
    path: &Path,
    digest: BlobDigest,
    directory: bool,
) -> Result<(Option<Directory>, Option<File>)> {
    let mut op = 0;
    let mut error = None;
    let (mut root, mut parent, mut child, mut file) = (None, None, None, None);
    loop {
        op = protocol::del_locate(op, error.is_some(), parent.is_some(), directory).unwrap();
        match op {
            6 | 7 => return Ok((child, file)),
            8 => return Err(error.unwrap()),
            _ => {}
        }
        error = (|| -> Result<()> {
            match op {
                1 => root = Some(Directory::open(path)?),
                2 => {
                    parent = root.as_ref().unwrap().child(if directory {
                        "releases"
                    } else {
                        "blobs"
                    })?
                }
                3 => drop(root.take()),
                4 => child = parent.as_ref().unwrap().child(hex(digest))?,
                5 => file = parent.as_ref().unwrap().open_file(hex(digest), false)?,
                _ => unreachable!(),
            }
            Ok(())
        })()
        .err();
    }
}
