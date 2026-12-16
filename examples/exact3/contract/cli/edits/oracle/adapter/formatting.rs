use crate::{app_root, cx::CompileCx, sources, CompileError};
use contract_syntax::fmt::{format_canonical, format_checked, format_scoped};
use contract_syntax::{parse_source_partial_raw, File};
use std::path::Path;

/// Format a file with the import scope selected by K.
pub fn format_source_at(
    path: &Path,
    src: &str,
    canonical: bool,
    check: impl Fn(&File) -> Result<(), CompileError>,
) -> Result<String, CompileError> {
    let step = |op, ok, id: &str, uses, members: &[u32]| {
        cli_k::formatting::cli_format_source_at(op,canonical,ok,id.as_bytes(),uses,members).unwrap()
    };
    let first = step(0,true,"",0,&[]);
    let standalone = match first {
        1 => format_canonical(src).map_err(CompileError::from),
        2 => format_checked(src,&check),
        _ => unreachable!(),
    };
    let id = standalone.as_ref().err().map_or("", |e|e.id.as_str());
    match step(first as u32,standalone.is_ok(),id,0,&[]) {
        0 => return standalone,
        3 => (),
        _ => unreachable!(),
    }
    let raw = parse_source_partial_raw(src,0);
    let (uses,members) = raw.as_ref().map(|file| (
        file.uses.len().try_into().unwrap(),
        file.components.iter().map(|c|u32::try_from(c.members.lines.len()).unwrap()).collect::<Vec<_>>()
    )).unwrap_or_default();
    match step(3,raw.is_ok(),"",uses,&members) {
        0 => return standalone,
        4 => (),
        _ => unreachable!(),
    }
    let root = app_root(path);
    let root = match step(4,root.is_ok(),"",0,&[]) {
        5 => root.unwrap(),
        8 => return Err(root.err().unwrap().remove(0)),
        _ => unreachable!(),
    };
    let mut cx=CompileCx::empty();
    format_scoped(src,canonical,|text|{
        assert_eq!(step(5,true,"",0,&[]),6);
        let loaded=sources::load_in(&mut cx,path,text,&root);
        match step(6,loaded.is_ok(),"",0,&[]) {
            7 => check(&loaded.map_err(|mut e|e.remove(0))?.0),
            8 => Err(loaded.err().unwrap().remove(0)),
            9 => Ok(()),
            _ => unreachable!(),
        }
    })
}
