use exact_plan::{collection::{Error,Refusal::*},PlanError};

fn put(bytes:&mut Vec<u8>,s:&str) {
    bytes.extend((s.len() as u32).to_le_bytes());
    bytes.extend(s.as_bytes());
}

fn main() {
    let source="host \'account`\n雪";
    let reasons=[Count,Name,Authority,Order,Pitch,Shape,Key,Region,Action,
        Statement,Argument,ResultSlot,StatusSlot,BodyGuard,TooLarge,NoPort,
        ReplaceWhole,SetFields,AccountPolicy,AccountSource,AccountProjection,
        AccountFetch(source.into()),Declaration(PlanError::UnknownEnum {
            table:"collection_sites",field:"operation",value:247}),Source];
    let mut trace=Vec::new();
    put(&mut trace,source);
    let names=["","notes","q\"\\\n\r\t\0","🍓雪\u{301}","a\u{7f}\u{2028}b"," ' /"];
    trace.extend((names.len() as u32).to_le_bytes());
    for name in names {
        put(&mut trace,name);
        for reason in reasons.iter().cloned() {
            put(&mut trace,&Error::Collection{name:name.into(),reason}.to_string());
        }
        put(&mut trace,&Error::ProductLinks{name:name.into()}.to_string());
        let truncated=PlanError::Truncated{needed:usize::MAX,available:394};
        put(&mut trace,&Error::Format(truncated).to_string());
        let digest=PlanError::FormatDigestMismatch{expected:179321045789,actual:u64::MAX};
        put(&mut trace,&Error::Collection{name:name.into(),reason:Declaration(digest)}.to_string());
    }
    std::fs::write("messages.bin",trace).unwrap();
}
