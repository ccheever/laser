// The unchanged module tests index bindings directly. This read-only
// view is absent from production and never participates in a decision.
#[cfg(test)]
struct BindingProbe { bindings:String }

fn provider_job(mode:u8,prefix:&[u8],rows:&[u8])->Vec<u8>{
    let mut request=Vec::new();
    provider_bytes(&mut request,prefix);
    request.extend_from_slice(rows);
    super::bridge::validated(|dst|super::bridge::ffi::at_packages_providers(mode,&request,dst))
}

fn provider_bytes(dst:&mut Vec<u8>,data:&[u8]){
    dst.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
    dst.extend_from_slice(data);
}

fn next_path<'a>(bytes:&mut &'a [u8])->&'a Path{
    use std::os::unix::ffi::OsStrExt;
    Path::new(std::ffi::OsStr::from_bytes(super::bridge::take(bytes)))
}

fn next_text<'a>(bytes:&mut &'a [u8])->&'a str{
    std::str::from_utf8(super::bridge::take(bytes)).unwrap()
}
