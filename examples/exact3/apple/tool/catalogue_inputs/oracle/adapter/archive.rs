use crate::at_ci as ci;

// A window can end inside UTF-8. Decode only the complete argument.
const WINDOW:usize=64*1024;
fn archive_row(i:u32,inputs:[&str;3])->Vec<String>{
    let first=inputs.map(|s|s.as_bytes().chunks(WINDOW).next().unwrap_or_default());
    let bytes=ci::bytes(|dst|ci::at_catalogue_archive(i,false,first[0],first[1],first[2],dst));
    ci::frames(&bytes).map(|(source,inline)|{
        let mut value=inline.to_vec();
        if source!=0 {
            let input=inputs[source as usize-1].as_bytes();
            let mut offset=0;
            for part in input.chunks(WINDOW) {
                let next=ci::at_catalogue_part(offset,input.len() as u64,part).unwrap();
                assert_eq!(next-offset,part.len() as u64);
                if offset!=0 {value.extend_from_slice(part)}
                offset=next;
            }
            assert_eq!(offset,input.len() as u64);
        }
        String::from_utf8(value).unwrap()
    }).collect()
}
#[cfg(any(unix,test))]
fn rust_archive_args(target:&str,catalogue:&str,package:&str)->Vec<String>{
    archive_row(51,[target,catalogue,package])
}
fn rust_archive_in(target:&str,directory:&str,package:&str)->Vec<String>{
    archive_row(50,[target,directory,package])
}
fn catalogue_flags(flags:&mut Vec<&str>,catalogue:&str,images:bool){
    // At most one interned allocation per K token, shared across jobs.
    static TEXT:[std::sync::OnceLock<String>;7]=[const{std::sync::OnceLock::new()};7];
    let raw=catalogue.as_bytes();
    let mut chunks=raw.chunks(WINDOW);
    let mut bits=ci::at_catalogue_flags(chunks.next().unwrap_or_default(),images,0,0).unwrap();
    for (i,part) in chunks.enumerate(){
        bits=ci::at_catalogue_flags(part,images,((i+1)*WINDOW) as u64,bits).unwrap();
    }
    for i in 0.. {
        let token=ci::at_catalogue_cfg(bits,i).unwrap();
        if token==0{break}
        let text=TEXT[token as usize-1].get_or_init(||ci::write(|dst|ci::at_catalogue_token(token,dst)));
        flags.push(text);
    }
}
fn push_rustflags(args:&mut Vec<String>,flags:&[&str]){
    let mut value=Vec::new();
    for (i,s) in flags.iter().enumerate() {
        let bytes=s.as_bytes();
        for j in 0..bytes.len().div_ceil(WINDOW).max(1) {
            let part=&bytes[j*WINDOW..bytes.len().min((j+1)*WINDOW)];
            let first=i==0 && j==0;
            let last=i+1==flags.len() && j*WINDOW+part.len()==bytes.len();
            let frame=ci::bytes(|dst|ci::at_catalogue_rustflags(part,&[part.len() as u32],first,i!=0 && j==0,last,dst));
            let mut words=ci::frames(&frame);
            if first {args.push(String::from_utf8(words.next().unwrap().1.to_vec()).unwrap())}
            value.extend_from_slice(words.next().unwrap().1);
            assert!(words.next().is_none());
            if last {args.push(String::from_utf8(std::mem::take(&mut value)).unwrap())}
        }
    }
}
#[cfg(any(unix,test))]
fn archive_recipes(simulator:bool)->Vec<Vec<String>>{
    (0..).map(|i|{
        let row=ci::bytes(|dst|ci::at_catalogue_recipe(simulator,i,dst));
        ci::frames(&row).map(|(_,s)|String::from_utf8(s.to_vec()).unwrap()).collect::<Vec<_>>()
    }).take_while(|v|!v.is_empty()).collect()
}
