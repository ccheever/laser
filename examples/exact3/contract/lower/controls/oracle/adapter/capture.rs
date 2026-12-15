impl Packet {
    pub fn record(&mut self,op:u32,answer:Result<Vec<u8>,LowerError>){
        use std::{fmt::Write as _,io::Write as _};
        self.close(0);
        let mut bytes=match answer{
            Ok(data)=>data,
            Err(e)=>{
                let mut bytes=vec![255];
                let pos=self.spans.iter().find(|(_,s)|*s==e.span).unwrap().0;
                bytes.extend(u32::try_from(pos).unwrap().to_le_bytes());
                bytes.extend(e.id.as_bytes());
                bytes.push(0);
                bytes.extend(e.message.as_bytes());
                bytes
            }
        };
        let mut row=format!("{op}\t");
        for b in &self.data {write!(row,"{b:02x}").unwrap()}
        row.push('\t');
        for b in bytes.drain(..){write!(row,"{b:02x}").unwrap()}
        row.push('\n');
        std::fs::OpenOptions::new().append(true).create(true).open(std::env::var("CL_TRACE").unwrap()).unwrap().write_all(row.as_bytes()).unwrap();
    }
}
