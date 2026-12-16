//! Workspace containment, bounded reads and diagnostics through K.
use exact_filesystem::Directory;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Default limit for one file.
pub const DEFAULT_MAX_FILE_BYTES: usize = 16_384;
/// Default cumulative byte limit.
pub const DEFAULT_MAX_TOTAL_READ_BYTES: usize = 262_144;

#[derive(Clone, Debug, PartialEq, Eq)]
/// Root and byte budgets for one workspace.
pub struct WorkspacePolicy {
    root: PathBuf,
    max_file_bytes: usize,
    max_total_read_bytes: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct ActivePolicy {
    pub(crate) root: PathBuf,
    pub(crate) max_file_bytes: usize,
    pub(crate) max_total_read_bytes: usize,
    pub(crate) total_read_bytes: usize,
}

impl ActivePolicy {
    pub(crate) fn from_policy(p: &WorkspacePolicy) -> Self {
        Self {
            root: p.root().into(),
            max_file_bytes: p.max_file_bytes(),
            max_total_read_bytes: p.max_total_read_bytes(),
            total_read_bytes: p.field(3),
        }
    }
}

pub(crate) enum StaticDataReadError {
    OutsidePolicyRoot,
    TooLarge { limit: usize },
    Io(io::Error),
}

struct Reply {
    limits: (usize, usize),
    full: PathBuf,
    relative: String,
    data: Vec<u8>,
    directory: Option<Directory>,
}
impl Reply {
    fn text(self) -> String {
        String::from_utf8(self.data).unwrap()
    }
}

fn bytes(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mode: u32,
    mut active: Option<&mut ActivePolicy>,
    policy: Option<&WorkspacePolicy>,
    supplied: &Path,
    raw: &Path,
    pinned: bool,
    requested: usize,
    captured: &[u8],
) -> Result<Reply, StaticDataReadError> {
    use StaticDataReadError::*;
    let (root, file, total, used) = match (active.as_deref(), policy) {
        (Some(p), _) => (
            p.root.clone(),
            p.max_file_bytes,
            p.max_total_read_bytes,
            p.total_read_bytes,
        ),
        (_, Some(p)) => (p.root.clone(), p.max_file_bytes, p.max_total_read_bytes, 0),
        _ => (PathBuf::new(), 0, 0, 0),
    };
    let mut state = [0; 7];
    let mut rel = vec![0; bytes(raw).len().max(80)];
    let mut out = vec![0; 80];
    let mut dir = None::<Directory>;
    let mut canon = PathBuf::new();
    let mut status = 0;
    let mut error = None::<io::Error>;
    let mut data = captured.to_vec();
    loop {
        let request = cli_k::cli_workspace_read(
            mode,
            status,
            active.is_some(),
            pinned,
            bytes(&root),
            bytes(supplied),
            bytes(raw),
            bytes(&canon),
            &data,
            file as u64,
            total as u64,
            used as u64,
            requested as u64,
            &mut state,
            &mut rel,
            &mut out,
        )
        .expect("K read trap");
        let body = || std::str::from_utf8(&out[..state[2] as usize]).unwrap();
        if request >= 10 {
            if let Some(p) = active.as_deref_mut() {
                p.total_read_bytes = state[4] as usize;
            }
        }
        let result = match request {
            -1 => {
                out.resize(out.len() * 2, 0);
                continue;
            }
            1 => raw.canonicalize().map(|p| {
                canon = p;
                0
            }),
            2 => Ok(if canon.is_dir() { 0 } else { 4 }),
            3 => Directory::root(body(), false).map(|d| {
                dir = Some(d);
                0
            }),
            4 => dir.as_ref().unwrap().child(body(), false).map(|d| {
                dir = Some(d);
                0
            }),
            5 => dir
                .as_ref()
                .unwrap()
                .kind(body())
                .map(|k| if k.regular { 0 } else { 4 }),
            6 => dir.as_ref().unwrap().read(body()).map(|v| {
                data = v;
                0
            }),
            7 => dir
                .as_ref()
                .unwrap()
                .read_bounded(body(), state[3] as usize)
                .map(|v| {
                    data = v;
                    0
                }),
            8 => std::fs::read(raw).map(|v| {
                data = v;
                0
            }),
            10 | 17 | 18 => {
                return Ok(Reply {
                    limits: (state[3] as usize, state[6] as usize),
                    full: body().into(),
                    relative: std::str::from_utf8(&rel[..state[5] as usize])
                        .unwrap()
                        .into(),
                    data,
                    directory: dir,
                });
            }
            11 => return Err(Io(error.take().unwrap())),
            12 => return Err(Io(exact_filesystem::refuse(body()))),
            13 | 15 => return Err(OutsidePolicyRoot),
            14 => {
                return Err(TooLarge {
                    limit: state[3] as usize,
                });
            }
            16 => {
                return Err(Io(io::Error::new(
                    io::ErrorKind::InvalidData,
                    String::from_utf8(data).unwrap_err(),
                )));
            }
            _ => panic!("invalid K read request {request}"),
        };
        status = match result {
            Ok(value) => value,
            Err(e) => {
                let code = match e.kind() {
                    io::ErrorKind::NotFound => 1,
                    io::ErrorKind::Other => 2,
                    _ => 3,
                };
                data = e.to_string().into_bytes();
                error = Some(e);
                code
            }
        };
    }
}

fn io_result(result: Result<Reply, StaticDataReadError>) -> io::Result<Reply> {
    result.map_err(|e| match e {
        StaticDataReadError::Io(e) => e,
        _ => unreachable!(),
    })
}

impl WorkspacePolicy {
    fn field(&self, index: u32) -> usize {
        cli_k::cli_policy_limits(
            index,
            self.max_file_bytes as u64,
            self.max_total_read_bytes as u64,
        )
        .unwrap() as usize
    }
    /// Verify a workspace root and retain its canonical path.
    pub fn new(
        root: impl AsRef<Path>,
        max_file_bytes: usize,
        max_total_read_bytes: usize,
    ) -> io::Result<Self> {
        let config = Self {
            root: PathBuf::new(),
            max_file_bytes,
            max_total_read_bytes,
        };
        let r = io_result(drive(
            0,
            None,
            Some(&config),
            Path::new(""),
            root.as_ref(),
            false,
            0,
            &[],
        ))?;
        Ok(Self {
            root: r.full,
            max_file_bytes: r.limits.0,
            max_total_read_bytes: r.limits.1,
        })
    }
    /// Borrow the canonical workspace path.
    pub fn root(&self) -> &Path {
        [self.root.as_path()][self.field(0)]
    }
    /// Return the per-file byte limit.
    pub fn max_file_bytes(&self) -> usize {
        self.field(1)
    }
    /// Return the cumulative byte limit.
    pub fn max_total_read_bytes(&self) -> usize {
        self.field(2)
    }
    /// Resolve existing and virtual names relative to the workspace root.
    pub fn resolve_relative_path(&self, raw: &str) -> io::Result<(PathBuf, String)> {
        let r = io_result(drive(
            1,
            None,
            Some(self),
            Path::new(""),
            raw.as_ref(),
            false,
            0,
            &[],
        ))?;
        Ok((r.full, r.relative))
    }
    /// Read a bounded UTF-8 workspace file through retained handles.
    pub fn read_relative_file(
        &self,
        raw: &str,
        max_bytes: usize,
    ) -> io::Result<(PathBuf, String, String)> {
        let r = io_result(drive(
            2,
            None,
            Some(self),
            Path::new(""),
            raw.as_ref(),
            false,
            max_bytes,
            &[],
        ))?;
        Ok((r.full, r.relative, String::from_utf8(r.data).unwrap()))
    }
    /// Normalize a diagnostic path to a relative display path.
    pub fn normalize_path_str(&self, raw: &str) -> Option<String> {
        let mut dst = vec![0; raw.len()];
        let query = |mode, s: &[u8], dst: &mut [u8]| {
            cli_k::cli_policy_path(mode, bytes(&self.root), s, dst).unwrap()
        };
        let mut n = query(1, raw.as_bytes(), &mut dst);
        if n == -3 {
            let canon = Path::new(raw).canonicalize().ok()?;
            dst.resize(bytes(&canon).len(), 0);
            n = query(2, bytes(&canon), &mut dst);
        }
        if n == -4 {
            return None;
        }
        dst.truncate(usize::try_from(n).unwrap());
        Some(String::from_utf8(dst).unwrap())
    }
    /// Replace embedded root paths in a diagnostic message.
    pub fn scrub_message(&self, message: &str) -> String {
        let mut tmp = vec![0; message.len()];
        let mut dst = vec![0; message.len()];
        let n = cli_k::cli_workspace_policy_scrub_message(
            bytes(&self.root),
            message.as_bytes(),
            &mut tmp,
            &mut dst,
        )
        .unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }
}

pub(crate) fn read_static_data_bytes(
    policy: Option<&mut ActivePolicy>,
    root: &Path,
    key: &Path,
    max_bytes: usize,
) -> Result<Vec<u8>, StaticDataReadError> {
    drive(3, policy, None, root, key, false, max_bytes, &[]).map(|r| r.data)
}
pub(crate) fn read_app_bytes(
    policy: Option<&mut ActivePolicy>,
    root: &Path,
    path: &Path,
) -> io::Result<Vec<u8>> {
    io_result(drive(4, policy, None, root, path, false, 0, &[])).map(|r| r.data)
}
pub(crate) fn read_bounded_under(
    policy: Option<&mut ActivePolicy>,
    root: &Path,
    key: &Path,
    allow_pinned: bool,
) -> io::Result<String> {
    io_result(drive(5, policy, None, root, key, allow_pinned, 0, &[])).map(Reply::text)
}
pub(crate) fn read_for_diagnostics(
    policy: Option<&mut ActivePolicy>,
    path: &Path,
) -> Option<String> {
    drive(6, policy, None, Path::new(""), path, false, 0, &[])
        .ok()
        .map(Reply::text)
}
pub(crate) fn diagnostic_source(
    policy: Option<&mut ActivePolicy>,
    path: &Path,
    captured: Option<&std::sync::Arc<str>>,
) -> Option<String> {
    match captured {
        None => read_for_diagnostics(policy, path),
        Some(text) => drive(
            7,
            policy,
            None,
            Path::new(""),
            path,
            false,
            0,
            text.as_bytes(),
        )
        .ok()
        .map(Reply::text),
    }
}

impl WorkspacePolicy {
    /// List sorted Contract files with entry, depth and result limits.
    pub fn list_contract_files(
        &self,
        subdir: Option<&str>,
        limit: usize,
        max_depth: usize,
        max_entries: usize,
    ) -> io::Result<(String, Vec<String>, bool)> {
        let r = io_result(drive(
            8,
            None,
            Some(self),
            Path::new(""),
            subdir.unwrap_or_default().as_ref(),
            false,
            0,
            &[],
        ))?;
        let mut stack = vec![(r.directory.unwrap(), Vec::<String>::new())];
        let mut state = [0; 10];
        let mut frames = vec![0; 4];
        let mut prefix = vec![0; 64];
        let mut data = vec![0; 128];
        let mut rows = vec![0; 8];
        let mut status = 0;
        let mut name = String::new();
        let mut error = None;
        loop {
            let code = cli_k::cli_walk_contract_dir(
                status,
                r.relative.as_bytes(),
                name.as_bytes(),
                limit as u64,
                max_depth as u64,
                max_entries as u64,
                &mut state,
                &mut frames,
                &mut prefix,
                &mut data,
                &mut rows,
            )
            .unwrap();
            let (dir, names) = stack.last_mut().unwrap();
            match code {
                -1 => match state[9] {
                    1 => frames.resize(frames.len() * 2, 0),
                    2 => prefix.resize(prefix.len() * 2, 0),
                    3 => data.resize(data.len() * 2, 0),
                    4 => rows.resize(rows.len() * 2, 0),
                    _ => unreachable!(),
                },
                1 => match dir.names_bounded(state[7] as usize) {
                    Ok((batch, truncated)) => {
                        *names = batch;
                        status = if truncated { 2 } else { 0 };
                    }
                    Err(e) => {
                        error = Some(e);
                        status = 1;
                    }
                },
                2 => match names.get(state[8] as usize) {
                    Some(s) => {
                        name.clone_from(s);
                        status = 0;
                    }
                    None => status = 1,
                },
                3 => {
                    status = match dir.kind(&name) {
                        Ok(k) if k.regular => 2,
                        Ok(k) if k.directory => 3,
                        _ => 1,
                    }
                }
                4 => match dir.child(&name, false) {
                    Ok(d) => {
                        stack.push((d, Vec::new()));
                        status = 0;
                    }
                    Err(_) => status = 1,
                },
                5 => {
                    stack.pop();
                    status = 0;
                }
                6 => {
                    let files = rows[..2 * state[3] as usize]
                        .chunks_exact(2)
                        .map(|pair| {
                            std::str::from_utf8(&data[pair[0] as usize..pair[1] as usize])
                                .unwrap()
                                .to_owned()
                        })
                        .collect();
                    return Ok((
                        r.full.into_os_string().into_string().unwrap(),
                        files,
                        state[4] != 0,
                    ));
                }
                7 => return Err(error.unwrap()),
                _ => panic!("invalid K walk request {code}"),
            }
        }
    }
}
