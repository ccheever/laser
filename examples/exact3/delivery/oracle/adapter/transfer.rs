pub(crate) fn transfer_blob(
    mut input: impl Read,
    expected: Blob,
    mut output: impl Write,
) -> Result<()> {
    let (mut job,mut hash,mut tail) = ([0;5],[0;8],[0;64]);
    let mut buffer=[0;16384];
    let (mut status,mut n,mut size)=(0,0,0);
    let mut error=None;
    loop {
        let request=delivery_k::transfer::del_transfer(
            &mut job,&mut hash,&mut tail,&expected.sha256,expected.bytes,&buffer[..size],status,n
        ).expect("discard trapped transfer");
        let (at,count)=(job[3] as usize,job[4] as usize);
        let completion=match request {
            1|3=>input.read(&mut buffer[..count]),
            2=>output.write(&buffer[at..at+count]),
            4=>return Err(Error::BlobLength),
            5=>return Err(Error::BlobDigest),
            6=>return Err(Error::Io(error.unwrap())),
            8=>return Err(Error::Io(io::ErrorKind::WriteZero.into())),
            10=>return Ok(()),
            _=>panic!("invalid transfer request {request}"),
        };
        (status,n)=match completion {
            Ok(k)=>(0,k.try_into().unwrap()),
            Err(e)=>{
                let status=match e.kind(){
                    io::ErrorKind::Interrupted=>1,
                    io::ErrorKind::UnexpectedEof=>2,
                    _=>3,
                };
                error=Some(e);
                (status,0)
            }
        };
        size=if request==1 {n as usize} else {0};
    }
}
