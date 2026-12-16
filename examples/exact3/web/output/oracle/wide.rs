// Read-only sparse file, with a single comment spanning the ABI boundary.
// Rust's checker and the actual production adapter see the same &str.
// Avoid allocating a 4 GiB Vec or manufacturing a slice with an invalid span.
fn wide()->Vec<usize>{
    use std::os::fd::AsRawFd;
    use std::io::{Seek,SeekFrom,Write};
    use std::ffi::c_void;
    unsafe extern "C" {
        fn mmap(p:*mut c_void,n:usize,protection:i32,flags:i32,fd:i32,off:i64)->*mut c_void;
        fn munmap(p:*mut c_void,n:usize)->i32;
    }
    let path=std::env::temp_dir().join(format!("script-{}.sparse",std::process::id()));
    let mut f=std::fs::File::options().create_new(true).write(true).read(true).open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let boundary=1usize<<32;
    f.write_all(b"let land; /*").unwrap();
    f.seek(SeekFrom::Start((boundary-1) as u64)).unwrap();
    let tail=b"*/land; carry";
    f.write_all(tail).unwrap();
    let len=usize::try_from(f.metadata().unwrap().len()).unwrap();
    // POSIX PROT_READ, MAP_PRIVATE on both supported hosts. No writer
    // can name the unlinked file. Keep the descriptor alive until unmap.
    let raw=unsafe{mmap(std::ptr::null_mut(),len,1,2,f.as_raw_fd(),0)};
    assert_ne!(raw as isize,-1);
    let mut results=vec![];
    {
        let all=std::str::from_utf8(unsafe{std::slice::from_raw_parts(raw.cast(),len)}).unwrap();
        for n in [boundary-1,boundary,len] {
            let s=&all[..n];
            let expected=original::check(s);
            assert_eq!(adapter::check(s),expected,"wide {n}");
            assert_eq!(expected.is_err(),n==len);
            results.push(s.len());
        }
    }
    assert_eq!(unsafe{munmap(raw,len)},0);
    results
}
