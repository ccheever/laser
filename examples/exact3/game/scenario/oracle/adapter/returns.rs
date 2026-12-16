fn finish<T:Copy+std::fmt::Display+std::str::FromStr>(name:&'static str,result:Result<T,LaserError>)->Result<T,LaserError>{
    use std::io::Write;
    static TARGET:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if TARGET.get_or_init(||std::env::var("SC_REPLACE").ok()).as_deref()==Some(name){
        let path=std::env::var_os("SC_VALUES").unwrap();
        if std::env::var_os("SC_PLAY").is_some(){
            // The generated call already ran. Discard its scalar and return
            // the same successful driver's recorded answer from Rust.
            static VALUES:std::sync::OnceLock<std::sync::Mutex<std::vec::IntoIter<String>>>=std::sync::OnceLock::new();
            let values=VALUES.get_or_init(||std::sync::Mutex::new(std::fs::read_to_string(path).unwrap()
                .lines().map(str::to_owned).collect::<Vec<_>>().into_iter()));
            let word=values.lock().unwrap().next().unwrap();
            static ONCE:std::sync::Once=std::sync::Once::new();
            ONCE.call_once(||eprintln!("SC_DISCARD {name}"));
            return Ok(word.parse().ok().unwrap())
        }
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(file,"{}",result.as_ref().ok().unwrap()).unwrap();
    }
    observe(name);
    result
}
