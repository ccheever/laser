use super::{single_edit_fix, DiagnosticFix, FixApplicability,TextReplacement};
use crate::CompileError;
use contract_syntax::Span;

fn replacement(id:Option<&str>,text:&str,s:Span) -> Option<(TextReplacement,String)> {
    let mut meta=[0;3];
    let mut stack=vec![0;16];
    let mut dst=vec![0;128];
    let mut tmp=vec![0;128];
    loop {
        let n=if let Some(id)=id {
            cli_k::slate::cli_slate_legacy_fix(id.as_bytes(),text.as_bytes(),s.line,s.col,s.end_col,
                &mut stack,&mut meta,&mut dst,&mut tmp)
        } else {
            cli_k::slate::cli_record_copy_replacement(text.as_bytes(),s.line,s.col,s.end_col,
                &mut stack,&mut meta,&mut dst)
        }.unwrap();
        if n==0 { return None; }
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            stack.resize(size.min(text.len()+1),0);
            dst.resize(size,0);
            tmp.resize(size,0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        let title=if id.is_some(){ dst.split_off(meta[2] as usize) }else{Vec::new()};
        return Some((TextReplacement{
            start:meta[0] as usize,end:meta[1] as usize,text:String::from_utf8(dst).unwrap()
        },String::from_utf8(title).unwrap()));
    }
}

pub(super) fn slate_legacy_fix(
    error:&CompileError, file_display:&str, text:&str, _range:Option<(usize,usize)>
) -> Option<DiagnosticFix> {
    let (r,title)=replacement(Some(&error.id),text,error.span)?;
    Some(single_edit_fix(title,FixApplicability::MachineApplicable,file_display,text,r.start,r.end,r.text))
}

pub(crate) fn record_copy_replacement(text:&str,span:Span) -> Option<TextReplacement> {
    Some(replacement(None,text,span)?.0)
}
