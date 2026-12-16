pub(crate) fn ordered(rows: &[PreflightDiagnostic]) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| for d in rows {
        w.frame(8, |w| {
            w.string(&d.code);
            w.frame(6, |w| for part in d.file.components() {
                use std::path::Component::*;
                let tag=match part {
                    Prefix(_)=>"0", RootDir=>"1", CurDir=>"2", ParentDir=>"3", Normal(_)=>"4"
                };
                let bytes=part.as_os_str().as_encoded_bytes();
                let text=bytes.iter().map(|x| format!("{x:02x}")).collect::<String>();
                w.string(&format!("{tag}{text}"));
            });
            w.string(&d.pointer);
            w.string(&d.remedy);
            w.option(d.name.as_deref());
        });
    });
    buffer.0
}
