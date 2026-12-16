mod k;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileProtectionClass {
    Complete,
    CompleteUnlessOpen,
    CompleteUntilFirstUserAuthentication,
    None,
}

// The static strings are Serde's type and field tokens. All choices of
// ordinal, error and field order are made by K, including sequence input.
use serde::de::{Error as _, Unexpected, VariantAccess, Visitor};
use serde::ser::{SerializeStruct, SerializeStructVariant};
use std::fmt;
const PROTECTION: &[&str] = &[
    "complete",
    "complete-unless-open",
    "complete-until-first-user-authentication",
    "none",
];
const IDENTITIES: &[&str] = &["Posix", "WindowsNtfs", "AndroidSaf", "LinuxXdgPortal"];

fn expectation(kind: u32, seq: bool) -> String {
    let mut bytes = [0; 96];
    let n = k::doc_serde_expect(kind, seq, &mut bytes).unwrap();
    string(&bytes[..n as usize])
}
struct Key<const KIND: u32>(u64);
impl<'de, const KIND: u32> Deserialize<'de> for Key<KIND> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Id<const N: u32>;
        impl<const N: u32> Visitor<'_> for Id<N> {
            type Value = Key<N>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(if matches!(N, 7 | 13) {
                    "variant identifier"
                } else {
                    "field identifier"
                })
            }
            fn visit_u64<E: serde::de::Error>(self, i: u64) -> Result<Key<N>, E> {
                if matches!(N, 7 | 13) {
                    return match k::doc_variant(N, i).unwrap() {
                        u32::MAX => Err(E::invalid_value(
                            Unexpected::Unsigned(i),
                            &"variant index 0 <= i < 4",
                        )),
                        tag => Ok(Key(tag as u64)),
                    };
                }
                Ok(Key(i))
            }
            fn visit_bytes<E: serde::de::Error>(self, s: &[u8]) -> Result<Key<N>, E> {
                let id = if s.len() > u32::MAX as usize {
                    u32::MAX
                } else if N == 13 {
                    k::doc_protection_tag(s).unwrap()
                } else {
                    k::doc_key(N, s).unwrap()
                };
                match (N, id) {
                    (7, u32::MAX) => {
                        Err(E::unknown_variant(&String::from_utf8_lossy(s), IDENTITIES))
                    }
                    (13, u32::MAX) => {
                        Err(E::unknown_variant(&String::from_utf8_lossy(s), PROTECTION))
                    }
                    _ => Ok(Key(id as u64)),
                }
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Key<N>, E> {
                self.visit_bytes(s.as_bytes())
            }
        }
        d.deserialize_identifier(Id::<KIND>)
    }
}

impl Serialize for FileProtectionClass {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let i = k::doc_variant(13, *self as u64).unwrap();
        s.serialize_unit_variant("FileProtectionClass", i, PROTECTION[i as usize])
    }
}
impl<'de> Deserialize<'de> for FileProtectionClass {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Class;
        impl<'de> Visitor<'de> for Class {
            type Value = FileProtectionClass;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(&expectation(13, false))
            }
            fn visit_enum<A: serde::de::EnumAccess<'de>>(
                self,
                a: A,
            ) -> Result<Self::Value, A::Error> {
                let (Key(id), v) = a.variant::<Key<13>>()?;
                v.unit_variant()?;
                use FileProtectionClass::*;
                Ok([
                    Complete,
                    CompleteUnlessOpen,
                    CompleteUntilFirstUserAuthentication,
                    None,
                ][id as usize])
            }
        }
        d.deserialize_enum("FileProtectionClass", PROTECTION, Class)
    }
}

struct Fields<const KIND: u32>;
macro_rules! record {
    ($kind:literal, $ty:ident, $($ctor:ident)::+, $($i:literal => $field:ident),+) => {
        impl Fields<$kind> {
            const NAMES: &'static [&'static str]=&[$(stringify!($field)),+];
        }
        impl<'de> Visitor<'de> for Fields<$kind> {
            type Value=$ty;
            fn expecting(&self,f:&mut fmt::Formatter)->fmt::Result {f.write_str(&expectation($kind,false))}
            fn visit_map<A:serde::de::MapAccess<'de>>(self,mut a:A)->Result<$ty,A::Error> {
                let mut seen=[0];
                $(let mut $field=None;)+
                while let Some(Key(index))=a.next_key::<Key<$kind>>()? {
                    match k::doc_fields($kind,0,index,&mut seen).unwrap(){
                        $($i => $field=Some(a.next_value()?),)+
                        4=>{a.next_value::<serde::de::IgnoredAny>()?;},
                        c @ 5..=8=>return Err(A::Error::duplicate_field(Self::NAMES[(c-5) as usize])),
                        _=> unreachable!(),
                    }
                }
                match k::doc_fields($kind,1,0,&mut seen).unwrap() {
                    13 => Ok($($ctor)::+ {$($field:$field.unwrap()),+}),
                    c => Err(A::Error::missing_field(Self::NAMES[(c-9) as usize])),
                }
            }
            fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut a:A)->Result<$ty,A::Error>{
                let mut seen=[0];
                $(let mut $field=None;)+
                loop {
                    match k::doc_fields($kind,2,0,&mut seen).unwrap() {
                        $($i => $field=Some(a.next_element()?.ok_or_else(||
                            A::Error::invalid_length($i,&expectation($kind,true).as_str()))?),)+
                        13=>return Ok($($ctor)::+ {$($field:$field.unwrap()),+}),
                        _=>unreachable!(),
                    }
                }
            }
        }
    };
}
macro_rules! send {
    ($dst:ident,$kind:literal,$($i:literal => $value:expr),+) => {{
        let mut seen=[0];
        loop {
            match k::doc_fields($kind,2,0,&mut seen).unwrap() {
                $($i => $dst.serialize_field(Fields::<$kind>::NAMES[$i],$value)?,)+
                13 => break $dst.end(),
                _=>unreachable!(),
            }
        }
    }}
}
macro_rules! plain {
    ($kind:literal,$ty:ident,$($i:literal => $field:ident),+) => {
        record!($kind,$ty,$ty,$($i => $field),+);
        impl Serialize for $ty {
            fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{
                let mut dst=s.serialize_struct(stringify!($ty),k::doc_arity($kind).unwrap() as usize)?;
                send!(dst,$kind,$($i => &self.$field),+)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
                d.deserialize_struct(stringify!($ty),Fields::<$kind>::NAMES,Fields::<$kind>)
            }
        }
    };
}
plain!(6,KeptDocumentEntry,0=>doc_number,1=>display_name,2=>read_write,3=>identity);
plain!(12,FileStoragePolicy,0=>ios_protection,1=>exclude_from_icloud_backup);

macro_rules! variants {
    ($($tag:literal,$kind:literal,$name:ident,{$($i:literal=>$field:ident),+});+) => {
        $(record!($kind,KeptDocumentIdentity,KeptDocumentIdentity::$name,$($i=>$field),+);)+
        impl Serialize for KeptDocumentIdentity {
            fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{
                match self {
                    $(Self::$name{$($field),+}=>{
                        let tag=k::doc_variant(7,$tag).unwrap();
                        let mut dst=s.serialize_struct_variant("KeptDocumentIdentity",tag,IDENTITIES[tag as usize],k::doc_arity($kind).unwrap() as usize)?;
                        send!(dst,$kind,$($i=>$field),+)
                    },)+
                }
            }
        }
        impl<'de> Deserialize<'de> for KeptDocumentIdentity {
            fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
                struct Identity;
                impl<'de> Visitor<'de> for Identity {
                    type Value=KeptDocumentIdentity;
                    fn expecting(&self,f:&mut fmt::Formatter)->fmt::Result{f.write_str(&expectation(7,false))}
                    fn visit_enum<A:serde::de::EnumAccess<'de>>(self,a:A)->Result<Self::Value,A::Error>{
                        let (Key(tag),v)=a.variant::<Key<7>>()?;
                        match tag {
                            $($tag=>v.struct_variant(Fields::<$kind>::NAMES,Fields::<$kind>),)+
                            _=>unreachable!(),
                        }
                    }
                }
                d.deserialize_enum("KeptDocumentIdentity",IDENTITIES,Identity)
            }
        }
    }
}
variants! {
    0,8,Posix,{0=>device,1=>inode};
    1,9,WindowsNtfs,{0=>volume_serial,1=>file_index};
    2,10,AndroidSaf,{0=>persistable_uri,1=>is_tree};
    3,11,LinuxXdgPortal,{0=>portal_doc_id}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStoragePolicy {
    pub ios_protection: FileProtectionClass,
    pub exclude_from_icloud_backup: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeptDocumentIdentity {
    /// POSIX `(st_dev, st_ino)`.
    Posix { device: u64, inode: u64 },
    /// Windows NTFS `(volume_serial, file_index_high, file_index_low)`.
    WindowsNtfs { volume_serial: u32, file_index: u64 },
    /// Android SAF persistable content URI (`takePersistableUriPermission`).
    AndroidSaf {
        persistable_uri: String,
        is_tree: bool,
    },
    /// Linux XDG Document Portal handle ID.
    LinuxXdgPortal { portal_doc_id: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptDocumentEntry {
    pub doc_number: u64,
    pub display_name: String,
    pub read_write: bool,
    pub identity: KeptDocumentIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentsError {
    InvalidSafUri(String),
    InvalidPortalId(String),
    IdentityMismatch { expected: String, actual: String },
    EmptyBoundary,
    Io(String),
}
pub enum MultipartPart {
    Text {
        name: String,
        value: String,
    },
    Stream {
        name: String,
        filename: String,
        content_type: String,
        reader: Box<dyn Read + Send>,
    },
}

use DocumentsError::*;
use std::sync::OnceLock;
fn capacity() -> DocumentsError {
    Io("document storage exceeds K capacity".into())
}
fn grow<T: Default + Clone>(loan: &mut Vec<T>) -> Result<(), DocumentsError> {
    let n = loan.len().saturating_mul(2).min(u32::MAX as usize);
    if n <= loan.len() {
        return Err(capacity());
    }
    loan.try_reserve_exact(n - loan.len())
        .map_err(|_| capacity())?;
    loan.resize(n, T::default());
    Ok(())
}
fn io_error(e: io::Error) -> DocumentsError {
    Io(e.to_string())
}
fn string(s: &[u8]) -> String {
    String::from_utf8(s.to_vec()).unwrap()
}
pub fn validate_android_saf_uri(uri: &str) -> Result<bool, DocumentsError> {
    match k::doc_saf(uri.as_bytes()).unwrap() {
        0 => Err(InvalidSafUri(uri.into())),
        x => Ok(x == 2),
    }
}

pub fn atomic_write_synced(target: &Path, bytes: &[u8]) -> Result<(), DocumentsError> {
    let mut file = None::<File>;
    let mut staged = PathBuf::new();
    let mut parent = Path::new("");
    let mut error = None;
    let mut request = 1;
    loop {
        let result = match request {
            1 => target
                .parent()
                .map(|p| parent = p)
                .ok_or_else(|| io::Error::other("target has no parent directory")),
            2 => fs::create_dir_all(parent),
            3 => {
                let name = target
                    .file_name()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .as_bytes();
                let mut dst = vec![0; name.len() + 32];
                let n = k::doc_stage(std::process::id(), name, &mut dst).unwrap();
                staged = parent.join(string(&dst[..n as usize]));
                File::create(&staged).map(|f| file = Some(f))
            }
            4 => file.as_mut().unwrap().write_all(bytes),
            5 => file.as_ref().unwrap().sync_all(),
            6 | 10 => {
                drop(file.take());
                Ok(())
            }
            7 => fs::rename(&staged, target),
            8 => File::open(parent).and_then(|d| d.sync_all()),
            9 => return Ok(()),
            0 => return Err(error.unwrap()),
            _ => unreachable!(),
        };
        request = k::doc_write(request, result.is_ok(), cfg!(unix)).unwrap();
        if let Err(e) = result {
            error = Some(io_error(e));
        }
    }
}

// Read a wide file in bounded windows. If even the compact
// payload is large, use the generic field visitor with one typed row per
// projection. K still selects fields, checks the segmented digest and
// maps the sorted, last-wins index back to input ordinals.
const PART: usize = 64 * 1024;
const COMPACT: usize = 16 * 1024 * 1024;

struct PersistedManifest {
    version: u32,
    next_number: u64,
    entries: Vec<KeptDocumentEntry>,
    sha256: String,
}
plain!(5,PersistedManifest,0=>version,1=>next_number,2=>entries,3=>sha256);

struct HashWriter([u32; 26]);
impl Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for piece in bytes.chunks(PART) {
            assert!(k::doc_hash_part(&mut self.0, piece).unwrap());
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn digest(
    next: u64,
    entries: impl Serialize,
    version: u32,
    supplied: &[u8],
) -> Result<(bool, String), DocumentsError> {
    let mut output = HashWriter([0; 26]);
    assert!(k::doc_hash_begin(next, &mut output.0).unwrap());
    let mut writer = io::BufWriter::with_capacity(PART, &mut output);
    serde_json::to_writer(&mut writer, &entries).map_err(|e| Io(e.to_string()))?;
    writer.flush().map_err(io_error)?;
    drop(writer);
    let mut hex = [0; 64];
    // One extra byte suffices to distinguish every overlong digest.
    let ok = k::doc_hash_end(
        &mut output.0,
        version,
        &supplied[..supplied.len().min(65)],
        &mut hex,
    )
    .unwrap();
    Ok((ok, string(&hex)))
}

struct Snapshot<'a> {
    next: u64,
    entries: Vec<&'a KeptDocumentEntry>,
    sha256: String,
}
impl Serialize for Snapshot<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut dst = s.serialize_struct("PersistedManifest", k::doc_arity(5).unwrap() as usize)?;
        send!(dst,5,0=>&1u32,1=>&self.next,2=>&self.entries,3=>&self.sha256)
    }
}

pub struct CrossPlatformKeptStore {
    paged: bool,
    path: PathBuf,
    index: Vec<u64>,
    blob: Vec<u8>,
    views: Vec<OnceLock<KeptDocumentEntry>>,
}
impl CrossPlatformKeptStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DocumentsError> {
        let path = path.as_ref().to_path_buf();
        let exists = path.exists();
        let raw = if exists {
            let mut file = File::open(&path).map_err(io_error)?;
            if file.metadata().map_err(io_error)?.len() > COMPACT as u64 {
                return Self::from_parts(path, file, PART, COMPACT);
            }
            let mut raw = Vec::new();
            file.read_to_end(&mut raw).map_err(io_error)?;
            raw
        } else {
            vec![]
        };

        Self::from_bytes(path, exists, &raw)
    }
    fn from_bytes(path: PathBuf, exists: bool, raw: &[u8]) -> Result<Self, DocumentsError> {
        if raw.len() > COMPACT {
            return Self::from_parts(path, io::Cursor::new(raw), PART, COMPACT);
        }
        Self::from_compact(path, exists, raw)
    }

    fn from_parts(
        path: PathBuf,
        mut input: impl Read + io::Seek,
        width: usize,
        limit: usize,
    ) -> Result<Self, DocumentsError> {
        let mut compact = Vec::new();
        let mut buf = vec![0; width];
        let mut dst = vec![0; width];
        let mut state = [0];
        loop {
            let size = match input.read(&mut buf) {
                Ok(0) => {
                    if let Ok(store) = Self::from_compact(path.clone(), true, &compact) {
                        return Ok(store);
                    }
                    // Recover diagnostics against the original bytes.
                    break;
                }
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(io_error(e)),
            };
            let n = k::doc_manifest_part(&mut state, &buf[..size], &mut dst).unwrap();
            assert_ne!(n, u32::MAX);
            if compact.len() + n as usize > limit {
                break;
            }
            compact.extend_from_slice(&dst[..n as usize]);
        }
        input.rewind().map_err(io_error)?;
        // serde_json's reader counts a peeked byte in some errors.
        // Use the original slice token positions on this second pass.
        let mut raw = Vec::new();
        input.read_to_end(&mut raw).map_err(io_error)?;
        Self::from_pages(path, &raw)
    }

    fn from_pages(path: PathBuf, raw: &[u8]) -> Result<Self, DocumentsError> {
        let m: PersistedManifest = serde_json::from_slice(raw).map_err(|e| Io(e.to_string()))?;
        if !digest(m.next_number, &m.entries, m.version, m.sha256.as_bytes())?.0 {
            return Err(Io("kept document manifest checksum mismatch".into()));
        }
        let keys: Vec<_> = m.entries.iter().map(|row| row.doc_number).collect();
        let mut index = vec![0; keys.len() * 2 + 3];
        if !k::doc_pages(m.next_number, &keys, &mut index).map_err(|_| capacity())? {
            return Err(capacity());
        }
        let mut source: Vec<_> = m.entries.into_iter().map(Some).collect();
        let views = (0..k::doc_count(&index).unwrap())
            .map(|i| {
                let ordinal = k::doc_at(&index, i).unwrap();
                OnceLock::from(source[ordinal as usize - 1].take().unwrap())
            })
            .collect();
        Ok(Self {
            path,
            index,
            views,
            blob: vec![0; 128],
            paged: true,
        })
    }

    fn save_pages(&self) -> Result<(), DocumentsError> {
        let next = self.index[0];
        let entries: Vec<_> = self.views.iter().map(|row| row.get().unwrap()).collect();
        let (_, sha256) = digest(next, &entries, 1, &[])?;
        let bytes = serde_json::to_vec(&Snapshot {
            next,
            entries,
            sha256,
        })
        .map_err(|e| Io(e.to_string()))?;
        atomic_write_synced(&self.path, &bytes)
    }

    fn from_compact(path: PathBuf, exists: bool, raw: &[u8]) -> Result<Self, DocumentsError> {
        debug_assert!(raw.len() <= COMPACT);
        let size = raw.len() as u32;
        let mut index = vec![0; raw.len() / 16 + 5];
        let mut blob = vec![0; size.saturating_mul(2).saturating_add(128) as usize];
        let mut text = vec![0; raw.len()];
        loop {
            match k::doc_open(exists, raw, &mut index, &mut blob, &mut text).unwrap() {
                0 => break,
                1 => {
                    let mut diagnostic = vec![0; size.saturating_add(512) as usize];
                    let n = k::doc_diagnostic(raw, &mut diagnostic).unwrap();
                    if n == u32::MAX {
                        return Err(capacity());
                    }
                    return Err(Io(string(&diagnostic[..n as usize])));
                }
                2 => return Err(Io("kept document manifest checksum mismatch".into())),
                3 => {
                    grow(&mut blob)?;
                    grow(&mut index)?;
                }
                _ => unreachable!(),
            }
        }
        let views = (0..k::doc_count(&index).unwrap())
            .map(|_| OnceLock::new())
            .collect();
        Ok(Self {
            paged: false,
            path,
            index,
            blob,
            views,
        })
    }
    pub fn len(&self) -> usize {
        k::doc_count(&self.index).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn get(&self, number: u64) -> Option<&KeptDocumentEntry> {
        let span = k::doc_get(&self.index, number).unwrap();
        if span == 0 {
            return None;
        }
        let i = k::doc_find(&self.index, number).unwrap();
        Some(self.views.get(i as usize)?.get_or_init(|| {
            debug_assert_eq!(span, k::doc_at(&self.index, i).unwrap());
            let entry = &self.blob[(span >> 32) as usize..][..span as u32 as usize];
            let mut row = [0; 7];
            let mut text = vec![0; entry.len()];
            assert!(k::doc_decode(entry, &mut row, &mut text).unwrap());
            let (n, m) = (row[5] as usize, row[6] as usize);
            let id = string(&text[n..n + m]);
            use KeptDocumentIdentity::*;
            KeptDocumentEntry {
                doc_number: row[0],
                display_name: string(&text[..n]),
                read_write: row[1] != 0,
                identity: match row[2] {
                    0 => Posix {
                        device: row[3],
                        inode: row[4],
                    },
                    1 => WindowsNtfs {
                        volume_serial: row[3] as u32,
                        file_index: row[4],
                    },
                    2 => AndroidSaf {
                        persistable_uri: id,
                        is_tree: row[3] != 0,
                    },
                    3 => LinuxXdgPortal { portal_doc_id: id },
                    _ => unreachable!(),
                },
            }
        }))
    }

    pub fn keep(
        &mut self,
        display_name: &str,
        read_write: bool,
        identity: KeptDocumentIdentity,
    ) -> Result<String, DocumentsError> {
        use KeptDocumentIdentity::*;
        let (kind, a, b, id) = match identity {
            Posix { device, inode } => (0, device, inode, String::new()),
            WindowsNtfs {
                volume_serial,
                file_index,
            } => (1, volume_serial as u64, file_index, String::new()),
            AndroidSaf {
                persistable_uri,
                is_tree,
            } => (2, is_tree as u64, 0, persistable_uri),
            LinuxXdgPortal { portal_doc_id } => (3, 0, 0, portal_doc_id),
        };
        let size = u32::try_from(display_name.len() + 32).map_err(|_| capacity())?;
        u32::try_from(id.len()).map_err(|_| capacity())?;
        let mut url = vec![0; size as usize];
        let mut wrap = false;
        let n = loop {
            let result = k::doc_keep_mode(
                &mut self.index,
                &mut self.blob,
                display_name.as_bytes(),
                read_write,
                kind,
                a,
                b,
                id.as_bytes(),
                &mut url,
                wrap,
                self.paged,
            )
            .unwrap();
            match result >> 32 {
                0 => break result as usize,
                1 => return Err(InvalidSafUri(id)),
                2 => {
                    return Err(InvalidSafUri(
                        "SAF tree flag does not match URI shape".into(),
                    ));
                }
                3 => return Err(InvalidPortalId(id)),
                4 => {
                    grow(&mut self.index)?;
                    grow(&mut self.blob)?;
                }
                5 => {
                    // K requests the caller's actual integer overflow semantics
                    // after validation and before publishing any mutation.
                    std::hint::black_box(self.index[0] + 1);
                    wrap = true;
                }
                _ => unreachable!(),
            }
        };
        let change = k::doc_view_change(&self.index, self.views.len() as u32).unwrap();
        let slot = change as u32 as usize;
        match change >> 32 {
            0 => self.views[slot] = OnceLock::new(),
            1 => self.views.insert(slot, OnceLock::new()),
            _ => unreachable!(),
        }
        if self.paged {
            // Materialize the one changed projection before reusing
            // the per-entry scratch blob on the next insertion.
            self.get(self.index[0].wrapping_sub(1)).unwrap();
            self.save_pages()?;
            return Ok(string(&url[..n]));
        }
        // Retry serialization only. The successful insertion is already live.
        let mut bytes = vec![0; self.blob.len().saturating_add(160).min(u32::MAX as usize)];
        loop {
            let written = k::doc_save(&self.index, &self.blob, &mut bytes).unwrap();
            if written != u32::MAX {
                atomic_write_synced(&self.path, &bytes[..written as usize])?;
                break;
            }
            grow(&mut bytes)?;
        }
        Ok(string(&url[..n]))
    }
}

pub struct StreamingMultipartReader {
    boundary: String,
    parts: Vec<Option<MultipartPart>>,
    kinds: Vec<u8>,
    cursor: [u32; 3],
    frame: Vec<u8>,
}
impl StreamingMultipartReader {
    pub fn new(
        boundary: impl Into<String>,
        parts: Vec<MultipartPart>,
    ) -> Result<Self, DocumentsError> {
        let boundary = boundary.into();
        if u32::try_from(boundary.len()).is_err() || !k::doc_boundary(boundary.as_bytes()).unwrap()
        {
            return Err(EmptyBoundary);
        }
        u32::try_from(parts.len()).map_err(|_| capacity())?;
        let kinds = parts
            .iter()
            .map(|p| match p {
                MultipartPart::Text { name, .. } => k::doc_part(false, name.as_bytes()).unwrap(),
                MultipartPart::Stream { name, .. } => k::doc_part(true, name.as_bytes()).unwrap(),
            })
            .collect();
        Ok(Self {
            boundary,
            parts: parts.into_iter().map(Some).collect(),
            kinds,
            cursor: [0; 3],
            frame: vec![],
        })
    }
    fn header(&self, kind: u32, name: &str, value: &str, mime: &str) -> Vec<u8> {
        let size = u32::try_from(name.len() + value.len() + mime.len() + 256)
            .expect("multipart frame exceeds K capacity");
        let mut dst = vec![0; size as usize];
        let n = k::doc_header(
            kind,
            self.boundary.as_bytes(),
            name.as_bytes(),
            value.as_bytes(),
            mime.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as usize);
        dst
    }
    pub fn content_type_header(&self) -> String {
        string(&self.header(3, "", "", ""))
    }
}
impl Read for StreamingMultipartReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let part = self.cursor[2] as usize;
        let kind = k::doc_frame(
            &self.cursor,
            &self.kinds,
            buf.len().min(u32::MAX as usize) as u32,
        )
        .unwrap();
        match kind {
            0 | 1 => {
                self.frame = match self.parts[part].as_ref().unwrap() {
                    MultipartPart::Text { name, value } => self.header(kind, name, value, ""),
                    MultipartPart::Stream {
                        name,
                        filename,
                        content_type,
                        ..
                    } => self.header(kind, name, filename, content_type),
                };
            }
            2 => self.frame = self.header(kind, "", "", ""),
            3 => {}
            _ => unreachable!(),
        }
        let mut result =
            k::doc_read(&mut self.cursor, &self.kinds, &self.frame, false, 0, buf).unwrap();
        if result == 1 << 32 {
            let Some(MultipartPart::Stream { reader, .. }) = &mut self.parts[part] else {
                unreachable!()
            };
            let n = reader.read(buf)?;
            result = k::doc_read(
                &mut self.cursor,
                &self.kinds,
                &self.frame,
                true,
                n.try_into().unwrap(),
                buf,
            )
            .unwrap();
            if self.cursor[0] != 1 {
                self.parts[part] = None;
            }
        }
        if self.cursor[2] as usize != part {
            self.parts[part] = None;
        }
        Ok(u32::try_from(result).unwrap() as usize)
    }
}
