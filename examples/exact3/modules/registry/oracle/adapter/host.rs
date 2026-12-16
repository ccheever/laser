use super::*;
use std::{fs, io::Write};
pub(super) fn run(dir: &Path, plan: &[u8], mode: u32) -> Result<usize, Vec<String>> {
    let path = dir.display().to_string();
    let mut stream: Option<fs::ReadDir> = None;
    let mut entry: Option<fs::DirEntry> = None;
    let mut file: Option<fs::File> = None;
    let mut temporary = vec![0; 256];
    let mut errors = vec![0; 4096];
    let mut state = [0; 6];
    let mut op = 0;
    let mut status = 0;
    let mut name = Vec::new();
    let mut data = Vec::new();
    loop {
        let next = k::mr_step(
            plan,
            path.as_bytes(),
            mode,
            op,
            status,
            &name,
            &data,
            &mut state,
            &mut errors,
            &mut temporary,
        )
        .unwrap();
        if next == -1 {
            temporary.resize(temporary.len() * 2, 0);
            errors.resize(errors.len() * 2, 0);
            continue;
        }
        op = next.try_into().unwrap();
        if op == 11 {
            let problems: Vec<String> = unpack(&errors[..state[3] as usize]);
            return if problems.is_empty() {
                Ok(state[2] as usize)
            } else {
                Err(problems)
            };
        }
        let target = || -> (String, String) {
            let mut bytes = &plan[state[1] as usize..];
            Take::take(&mut bytes)
        };
        let tmp = || dir.join(std::str::from_utf8(&temporary[..state[5] as usize]).unwrap());
        data.clear();
        name.clear();
        status = 0;
        let result = match op {
            1 => fs::symlink_metadata(dir).map(|m| {
                if !m.is_dir() {
                    status = 2
                }
            }),
            2 => fs::read_dir(dir).map(|it| stream = Some(it)),
            3 => stream.as_mut().unwrap().next().transpose().map(|item| {
                entry = item;
                if let Some(e) = &entry {
                    name = e.file_name().as_encoded_bytes().to_vec();
                    data = e.path().display().to_string().into_bytes();
                } else {
                    status = 2;
                }
            }),
            4 => entry.as_ref().unwrap().file_type().map(|t| {
                if !t.is_file() {
                    status = 2;
                }
                data = entry
                    .as_ref()
                    .unwrap()
                    .path()
                    .display()
                    .to_string()
                    .into_bytes();
            }),
            5 => fs::read(dir.join(target().0)).map(|v| data = v),
            6 => fs::File::create_new(tmp()).map(|f| file = Some(f)),
            7 => file.as_mut().unwrap().write_all(target().1.as_bytes()),
            8 => {
                drop(file.take());
                Ok(())
            }
            9 => fs::rename(tmp(), dir.join(target().0)),
            10 => fs::remove_file(tmp()),
            _ => panic!("invalid K request {op}"),
        };
        if let Err(e) = result {
            status = 1;
            data = e.to_string().into_bytes();
        }
    }
}
