fn hex(s:&[u8])->String{
    if s.is_empty(){"-".into()}else{encode_hex(s)}
}
fn main(){
    for name in ["save","settings","Slot","slot","whole-save","_","-",".hidden","/","..","",
        "é","a-b.c_d0","a\0b",&"a".repeat(64),&"b".repeat(65)]{
        let file=file_name(name);
        let decoded=logical_name(std::ffi::OsStr::new(&file));
        println!("name {} {} {}",hex(name.as_bytes()),hex(file.as_bytes()),decoded.is_some());
    }
    for file in ["","blob","blob-","blob-0","blob-ff","blob-2e","blob-6A","blob-6a","blob-6a0a",
        "blob-+1","blob-6g","blob-00","blob-2f","blob-7A","blob-4F","blob-6f","BLOB-61",".exact-lock"]{
        let decoded=logical_name(std::ffi::OsStr::new(file)).unwrap_or_default();
        println!("logical {} {}",hex(file.as_bytes()),hex(decoded.as_bytes()));
    }
    for s in ["","0","00","01ff","abcdef","ABCDEF","FaC0","g0","0g","!x","x","é","1é1","\n1","1\0","a1b2CD"] {
        let (status,bytes)=match decode_hex(s){
            Ok(v)=>(0,v),Err(e) if e=="odd-length hex string"=>(1,vec![]),
            Err(e)=>(2+e.strip_prefix("invalid hex byte: ").unwrap().parse::<u32>().unwrap(),vec![])
        };
        println!("unhex {} {status} {}",hex(s.as_bytes()),hex(&bytes));
    }
    for platform in [1,2,0]{
        for (home,xdg) in [("",""),("relative-home",""),("/a",""),("/a","relative-data"),
            ("/a","/d"),("","/d"),("relative-home","/d"),("/","/")] {
            for app in ["drift",".bad"]{
                unsafe {
                    std::env::set_var("HOME",home);
                    std::env::set_var("XDG_DATA_HOME",xdg);
                }
                let answer=match platform{1=>mac(app),2=>linux(app),_=>other(app)};
                let code=match answer{
                    Err(_) if valid_name(app).is_err()=>4,
                    Err(_)=>0,
                    Ok(p) if p.ends_with("Library/Application Support/drift")=>1,
                    Ok(p) if p.ends_with(".local/share/drift")=>2,
                    Ok(_)=>3,
                };
                println!("root {platform} {} {} {} {code}",hex(home.as_bytes()),hex(xdg.as_bytes()),hex(app.as_bytes()));
            }
        }
    }
    for s in ["","E","E074","E0000","E9999!","A0000","E:000","E000/","é0123"]{
        println!("coded {} {}",hex(s.as_bytes()),coded(s));
    }
    for n in [0,MAX_LINE_BYTES-1,MAX_LINE_BYTES,MAX_LINE_BYTES+1,usize::MAX]{
        println!("limit {n} {}",n<=MAX_LINE_BYTES);
    }
}
