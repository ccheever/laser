pub(crate) fn read_relative(mut directory: Directory, relative: &Path) -> io::Result<String> {
    let bytes=relative.as_os_str().as_encoded_bytes();
    let mut cursor=0;
    let mut range=[0;2];
    loop {
        let op=cli_k::cli_read_relative(bytes,cursor,&mut range).unwrap();
        let leaf=||std::str::from_utf8(&bytes[range[0] as usize..range[1] as usize]).unwrap();
        match op {
            1=>directory=directory.child(leaf(),false)?,
            2=>return String::from_utf8(directory.read(leaf())?)
                .map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e)),
            3=>return Err(exact_filesystem::refuse("source path must be relative to its root")),
            4=>return Err(exact_filesystem::refuse("entry path must be UTF-8")),
            5=>return Err(exact_filesystem::refuse("entry must name a regular file")),
            _=>unreachable!()
        }
        cursor=range[1];
    }
}
