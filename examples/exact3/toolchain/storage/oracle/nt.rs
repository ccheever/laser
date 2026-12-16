#[allow(unused_imports, dead_code)]
mod xtc;
use std::{io as stdio, path::Path};
#[derive(Debug, PartialEq)]
pub(crate) struct Directory(String);
impl Directory {
    fn root(path: &str, create: bool) -> stdio::Result<Self> {
        assert!(!create);
        Ok(Self(path.into()))
    }
}
mod exact_filesystem {
    pub fn refuse(reason: &str) -> std::io::Error {
        std::io::Error::other(reason.to_owned())
    }
}

// Path facts and absolute() are those of the executing platform. Do
// not infer drive or UNC semantics from the portable corpus.
fn k_root(path: &Path) -> stdio::Result<Directory> {
    let allowed = xtc::xtc_win_root_allowed(
        path.as_os_str().is_empty(), path.is_absolute(), path.has_root(),
        matches!(path.components().next(), Some(std::path::Component::Prefix(_)))
    ).unwrap();
    if !allowed {
        return Err(exact_filesystem::refuse("use an absolute drive path or a relative path"));
    }
    Directory::root(text(&std::path::absolute(path)?)?, false)
}
use root as open_root;
fn k_parent(path: &Path) -> stdio::Result<(Directory, &str)> {
    let bytes = path.as_os_str().as_encoded_bytes();
    let mut span = [0; 3];
    // These spellings have no device or drive prefixes.
    if !xtc::xtc_win_parent(bytes, path.has_root() as u32, &mut span).unwrap() {
        return Err(exact_filesystem::refuse("expected a cache file name"));
    }
    let piece = |start: u32, n: u32| std::str::from_utf8(&bytes[start as usize..(start+n) as usize]).unwrap();
    let directory = if span[0]==0 { "." } else { piece(0,span[0]) };
    Ok((k_root(Path::new(directory))?, piece(span[1],span[2])))
}
fn main() {
    let mut roots = 0;
    let parts = ["", ".", "..", "a", "x.exe", "λ", "more", "a.b", "μ", "a b", "work"];
    for a in parts {
        for b in parts {
            for c in parts {
                let spelling = [a,b,c].join("/");
                let path = Path::new(&spelling);
                assert_eq!(root(path).map_err(|e| e.to_string()), k_root(path).map_err(|e| e.to_string()), "{path:?}");
                assert_eq!(parent(path).map_err(|e| e.to_string()), k_parent(path).map_err(|e| e.to_string()), "{path:?}");
                roots += 1;
            }
        }
    }
    assert_eq!(root(Path::new("")).unwrap_err().to_string(), k_root(Path::new("")).unwrap_err().to_string());
    println!("parents {roots}");
    println!("roots {}", roots+1);
}
