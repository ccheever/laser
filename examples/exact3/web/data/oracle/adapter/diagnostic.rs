// Convert the public range and the K record's borrowed spans at the ABI.
// The high word is the offset, with u32::MAX reserved for absence.
fn data_diagnostic(status:u32,id:&str,source:&str,detail:&str,range:Option<exact_diag::Range>)
    ->exact_diag::Diagnostic {
    use exact_diag::{Action,Applicability,Class,Diagnostic,Fix,HostFact,Range,Severity};
    let file=range.as_ref().map_or("",|r|r.file.as_str());
    let coords=range.as_ref().map(|r|[r.start as u64,r.end as u64,r.line as u64,r.column as u64]);
    let mut fields=[0u64;18];
    let mut out=vec![0;(1024+2*id.len()+source.len()+detail.len()+file.len()).min(u32::MAX as usize)];
    let n=k::web_data_report(status,id.as_bytes(),source.as_bytes(),detail.as_bytes(),file.as_bytes(),
        coords.as_ref().map_or(&[][..],|a|a.as_slice()),&mut fields,&mut out).unwrap();
    let out=&out[..usize::try_from(n).expect("K rejected diagnostic arguments")];
    let bytes=|slot:usize| {
        let start=(fields[slot]>>32) as u32;
        (start!=u32::MAX).then(||&out[start as usize..start as usize+fields[slot] as u32 as usize])
    };
    let text=|slot|bytes(slot).map(|s|std::str::from_utf8(s).unwrap().to_owned());
    let fixes=text(12).map(|title|{
        let mut args=bytes(14).unwrap();
        let mut argv=Vec::new();
        while !args.is_empty() {
            let len=u32::from_le_bytes(args[..4].try_into().unwrap()) as usize;
            argv.push(std::str::from_utf8(&args[4..4+len]).unwrap().to_owned());
            args=&args[4+len..];
        }
        let applicability=match fields[13] {
            1=>Applicability::MachineApplicable,2=>Applicability::PossiblyWrong,
            3=>Applicability::None,_=>panic!("bad applicability")
        };
        Fix{title,applicability,action:Action::Command{argv}}
    }).into_iter().collect();
    Diagnostic{
        id:text(2).unwrap(),
        class:match fields[0] {1=>Class::Finding,2=>Class::Usage,3=>Class::Environment,
            4=>Class::Internal,_=>panic!("bad class")},
        severity:match fields[1] {1=>Severity::Error,2=>Severity::Warning,_=>panic!("bad severity")},
        message:text(3).unwrap(),
        range:text(4).map(|file|Range{file,start:fields[5] as usize,end:fields[6] as usize,
            line:fields[7] as usize,column:fields[8] as usize}),
        lost:text(9),host_fact:text(10).map(|host|HostFact{host,fact:text(11).unwrap()}),
        fixes,doc:text(15).unwrap(),expected:text(16),actual:text(17),
        related:vec![],consequences:vec![],
    }
}
