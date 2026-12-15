use std::path::{Path, PathBuf};

pub fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    drive(7, path.to_owned())
}

#[allow(dead_code)]
pub fn beside(name: &str) -> Result<Option<Vec<u8>>, String> {
    drive(6, name.into())
}

fn drive(mut request: u32, mut path: PathBuf) -> Result<Option<Vec<u8>>, String> {
    let mut completion = Ok(Vec::new());
    loop {
        let missing = matches!(&completion, Err(e) if std::io::Error::kind(e) == std::io::ErrorKind::NotFound);
        request = gn::gn_bundle(request, completion.is_ok(), missing).unwrap();
        completion = match request {
            0 => std::env::current_exe().map(|exe| {
                path = exe.with_file_name(&path);
                Vec::new()
            }),
            1 => std::fs::read(&path),
            2 => return Ok(Some(completion.unwrap())),
            3 => return Ok(None),
            4 | 5 => {
                let name = path.display().to_string();
                let cause = completion.unwrap_err().to_string();
                let emit = |dst: &mut [u8]| gn::gn_bundle_error(request, name.as_bytes(), cause.as_bytes(), dst).unwrap();
                let mut data = vec![0; emit(&mut []) as usize];
                emit(&mut data);
                return Err(String::from_utf8(data).unwrap());
            }
            _ => unreachable!(),
        };
    }
}
