pub(crate) fn parse_ops(ops:&Value,design:&str)->Result<Vec<(String,Op)>,Value>{
    use crate::fe_packet::{pack,Reader};
    let mut data=Vec::new();
    pack(&mut data,ops);
    let bytes=crate::fe_packet::try_write(data.len(),|dst|crate::fe::cli_parse_ops(&data,design.as_bytes(),dst)).map_err(|message|serde_json::json!({"message":message}))?;
    let mut r=Reader::result(&bytes)?;
    let mut out=Vec::new();
    while !r.0.is_empty(){
        let file=r.string();
        let op=match r.byte(){
            1=>Op::SetDial{name:r.string(),value:r.string()},
            2=>Op::SetToken{name:r.string(),when:r.pairs(),value:r.string(),at:None,comment:r.opt()},
            3=>Op::UnsetTokenWhen{name:r.string(),when:r.pairs()},
            4=>Op::AddToken{name:r.string(),kind:r.opt(),value:r.string(),meta:r.strings(),
                whens:(0..r.word()).map(|_|(r.pairs(),r.string(),r.opt())).collect(),
                comment:r.opt(),before:r.opt()},
            5=>Op::RenameToken{from:r.string(),to:r.string()},
            6=>Op::RemoveToken{name:r.string()},
            7=>Op::AddAxisValue{axis:r.string(),value:r.string(),before:r.opt()},
            8=>Op::AddAxis{name:r.string(),values:r.strings(),under_dark:r.byte()!=0},
            9=>Op::SetParam{name:r.string(),when:r.pairs(),value:r.string(),respell:None},
            10=>Op::UnsetParam{name:r.string(),when:r.pairs(),respell:None},
            11=>Op::RemoveAxisValue{axis:r.string(),value:r.string()},
            tag=>panic!("invalid K operation tag {tag}"),
        };
        out.push((file,op));
    }
    Ok(out)
}
