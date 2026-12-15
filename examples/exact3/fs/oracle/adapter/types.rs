#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsError {
    Denied { capability: &'static str },
    NotFound(String),
    IsDirectory(String),
    PermissionDenied(String),
    Locked(String),
    OutsideRoot(String),
    Unavailable(String),
    InvalidArgument(String),
    Io(String),
}
#[derive(Debug, Clone, Copy)]
pub struct ResultLimits {
    pub bytes: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsOp {
    ReadFile,
    WriteFile,
    AppendFile,
    AtomicWriteFile,
    ReadDir,
    Mkdir,
    Remove,
    Stat,
    Rename,
    CopyFile,
    Realpath,
    Lstat,
    Readlink,
    Access,
    Chmod,
    Symlink,
    Digest,
    Flock,
    Unlock,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsResult {
    Done,
    Bytes(Vec<u8>),
    Text(String),
    Names(Vec<String>),
    Stat(Stat),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat {
    pub size: u64,
    pub is_file: bool,
    pub is_directory: bool,
    pub modified_ms: u64,
    pub mode: u32,
    pub is_symlink: bool,
}
#[derive(Clone, Copy)]
pub struct FsContext<'a> {
    pub grants: &'a GrantSet,
    pub directories: Option<&'a AppDirectories>,
    pub roots: Option<&'a FsRoots>,
    pub documents: Option<&'a Documents>,
    pub locks: Option<&'a LockTable>,
    pub limits: ResultLimits,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentAccess {
    Read,
    Write,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentErrorKind {
    NotFound,
    PermissionDenied,
    InvalidPath,
    Unsupported,
    IsDirectory,
    NotDirectory,
    DirectoryNotEmpty,
    AlreadyExists,
    ResultLimit,
    Io,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentError {
    pub kind: DocumentErrorKind,
}
pub struct KnownFolder {
    pub path: PathBuf,
    pub directory: Option<std::fs::File>,
}
#[derive(Clone, Default)]
pub struct FsRoots {
    pub home: Option<PathBuf>,
    pub bundle: Option<PathBuf>,
    /// Resolved on every use; `None` means this session has no well-known folders.
    pub known_folder: Option<KnownFolderResolver>,
}
