use exact_session_host::lease::{Claim, Holder, Registry};
use ses_bindings as k;

pub(crate) struct Staged {
    job: [u32; 7],
    image: k::SesStaged,
    pool: Vec<u8>,
    claim: Option<Claim>,
}

impl Staged {
    fn start(
        path: &Path,
        before: &str,
        after: &str,
        holder: Option<Holder>,
    ) -> Result<Self, WriteError> {
        let mut job = [0; 7];
        let op = k::ses_edit_stage(
            before.as_bytes(),
            after.as_bytes(),
            holder.is_some(),
            &mut job,
        )
        .unwrap();
        assert_ne!(op, 0);
        let raw = path.as_os_str().as_encoded_bytes();
        let size = k::ses_edit_capacity(
            raw.len().try_into().unwrap(),
            before.len().try_into().unwrap(),
            after.len().try_into().unwrap(),
        )
        .unwrap();
        let mut pool = vec![0; usize::try_from(size).unwrap()];
        let image = k::ses_edit_image(raw, before.as_bytes(), after.as_bytes(), &mut pool).unwrap();
        assert_eq!(image.ready, 1);
        let mut item = Self {
            job,
            image,
            pool,
            claim: None,
        };
        item.drive(op, holder)?;
        Ok(item)
    }

    pub fn commit(mut self) -> Result<(), WriteError> {
        let op = k::ses_edit_commit(true, &mut self.job).unwrap();
        self.drive(op, None)
    }

    fn drive(&mut self, mut op: u32, mut holder: Option<Holder>) -> Result<(), WriteError> {
        use std::os::unix::ffi::OsStrExt;
        let range = |r: k::SesSourcePath| {
            Path::new(std::ffi::OsStr::from_bytes(
                &self.pool[r.start as usize..(r.start + r.size) as usize],
            ))
        };
        let path = range(self.image.path);
        let temp = range(self.image.temporary);
        let before = &self.pool[self.image.before as usize..self.image.after as usize];
        let after = &self.pool[self.image.after as usize..self.image.end as usize];
        let mut file: Option<fs::File> = None;
        let mut canonical = None;
        let mut registry: Option<Registry> = None;
        let mut perms = None;
        let mut error = String::new();
        while op != 14 && op != 20 {
            let mut read = Vec::new();
            let mut count = 0;
            let mut code = 0;
            let lease_error = |e: String| io::Error::other(e);
            let result = (|| -> io::Result<()> {
                match op {
                    1 => {
                        let mut name = [0; 17];
                        let n = k::ses_edit_writer(std::process::id(), &mut name).unwrap();
                        let name =
                            std::str::from_utf8(&name[..usize::try_from(n).unwrap()]).unwrap();
                        holder = Some(Holder::current(name, path).map_err(lease_error)?)
                    }
                    2 => {
                        let metadata = fs::symlink_metadata(path)?;
                        if !metadata.is_file() {
                            code = 3
                        }
                        perms = Some(metadata.permissions());
                    }
                    3 => drop(OpenOptions::new().write(true).open(path)?),
                    4 => canonical = Some(path.canonicalize()?),
                    5 => registry = Some(Registry::machine().map_err(lease_error)?),
                    6 => {
                        let absolute = canonical.take().unwrap();
                        let text = absolute.to_string_lossy();
                        let mut name = vec![0; text.len() + 5];
                        let n = k::ses_edit_resource(text.as_bytes(), &mut name).unwrap();
                        let name =
                            std::str::from_utf8(&name[..usize::try_from(n).unwrap()]).unwrap();
                        self.claim = Some(
                            registry
                                .take()
                                .unwrap()
                                .claim(name, holder.take().unwrap(), None)
                                .map_err(lease_error)?,
                        )
                    }
                    7 | 17 => fs::remove_file(temp)?,
                    8 => file = Some(OpenOptions::new().write(true).create_new(true).open(temp)?),
                    9 => file
                        .as_ref()
                        .unwrap()
                        .set_permissions(perms.take().unwrap())?,
                    10 => {
                        count = file
                            .as_mut()
                            .unwrap()
                            .write(&after[self.job[5] as usize..])?
                            .try_into()
                            .unwrap()
                    }
                    11 => file.as_ref().unwrap().sync_all()?,
                    12 | 15 => read = fs::read(path)?,
                    13 | 19 => drop(file.take()),
                    16 => fs::rename(temp, path)?,
                    18 => drop(self.claim.take()),
                    _ => panic!("invalid K edit request {op}"),
                }
                Ok(())
            })();
            if let Err(e) = &result {
                code = match e.kind() {
                    io::ErrorKind::NotFound => 1,
                    io::ErrorKind::Interrupted => 4,
                    _ => 2,
                };
            }
            let sent = op;
            op = k::ses_edit_reply(sent, self.job[6], code, count, before, &read, &mut self.job)
                .unwrap();
            if self.job[2] == sent {
                if let Err(e) = result {
                    error = e.to_string();
                }
            }
        }
        if self.job[1] == 0 {
            return Ok(());
        }
        let source = path.to_string_lossy();
        let other = temp.to_string_lossy();
        let mut dst = vec![0; source.len() + other.len() + error.len() + 128];
        let n = k::ses_edit_file_error(
            &self.job,
            source.as_bytes(),
            other.as_bytes(),
            error.as_bytes(),
            &mut dst,
        )
        .unwrap();
        dst.truncate(n.try_into().unwrap());
        let message = String::from_utf8(dst).unwrap();
        Err(match self.job[1] {
            1 => WriteError::Moved(message),
            2 => WriteError::Failed(message),
            _ => unreachable!(),
        })
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        let op = k::ses_edit_commit(false, &mut self.job).unwrap();
        if op != 0 {
            let _ = self.drive(op, None);
        }
    }
}

pub(crate) fn stage(edit: &super::Edit) -> Result<Staged, String> {
    stage_text(&edit.path, &edit.before, &edit.after)
}
pub(crate) fn stage_text(path: &Path, before: &str, after: &str) -> Result<Staged, String> {
    Staged::start(path, before, after, None).map_err(Into::into)
}
pub(crate) fn stage_text_for(
    path: &Path,
    before: &str,
    after: &str,
    holder: Holder,
) -> Result<Staged, WriteError> {
    Staged::start(path, before, after, Some(holder))
}
