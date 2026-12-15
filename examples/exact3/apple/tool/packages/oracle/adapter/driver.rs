fn driver(out:&Path,mode:u8,help:&str,args:&[String])->Vec<String>{
    use super::bridge;
    let cache=swift_module_cache(out);
    let mut s=vec![];
    for v in [help,&cache.display().to_string(),&out.display().to_string()] {
        bridge::field(&mut s,v);
    }
    for v in args {bridge::field(&mut s,v);}
    bridge::strings(&bridge::write(|dst|bridge::ffi::at_packages_driver(mode,&s,dst)))
}
