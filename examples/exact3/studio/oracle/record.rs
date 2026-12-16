// Observation only. Cargo test and the scripted clients link this over
// the generated bindings in scratch. A trace is one call, both loans,
// and the exact returned words. No input comes from a saved answer.
mod raw {
    include!(concat!(env!("K_ABI"), "/studio.rs"));
}
mod ffi {
    use super::raw::ffi as k;
    pub use k::{
        studio_capacity, studio_code, studio_digest, studio_fits, studio_io, studio_io_error,
        studio_path, studio_size, studio_publication, studio_key_size, studio_verdict,
        studio_compare_window, studio_hash_chunk, studio_hash_text, studio_piece,
    };
    use std::{
        fs::File,
        io::Write,
        sync::{Mutex, OnceLock},
    };
    type R<T> = Result<T, k::LaserError>;
    fn save(tag: u32, args: &[u64], fields: &[&[u8]], before: &[u64], after: &[u64], result: u32) {
        static SINK: OnceLock<Mutex<File>> = OnceLock::new();
        let Some(path) = std::env::var_os("STUDIO_TRACE") else {
            return;
        };
        let sink = SINK.get_or_init(|| {
            Mutex::new(
                File::options()
                    .create(true)
                    .append(true)
                    .open(path)
                    .unwrap(),
            )
        });
        let line = format!("[{tag},{args:?},{fields:?},{before:?},{after:?},{result}]\n");
        sink.lock().unwrap().write_all(line.as_bytes()).unwrap();
    }
    pub fn studio_new(b: &mut [u64], live: u64, refresh: u64, r: &[u8]) -> R<bool> {
        let before = b.to_vec();
        let ret = k::studio_new(b, live, refresh, r)?;
        save(0, &[live, refresh], &[r], &before, b, ret as u32);
        Ok(ret)
    }
    pub fn studio_call(
        b: &mut [u64],
        x: u64,
        y: u64,
        z: u64,
        w: u64,
        a: &[u8],
        c: &[u8],
    ) -> R<u32> {
        let before = b.to_vec();
        let ret = k::studio_call(b, x, y, z, w, a, c)?;
        save(1, &[x, y, z, w], &[a, c], &before, b, ret);
        Ok(ret)
    }
    pub fn studio_worker(
        s: &mut [u64],
        x: u64,
        y: u64,
        m: &[u8],
        u: &[u8],
        v: &[u8],
        t: &[u8],
    ) -> R<u32> {
        let before = s.to_vec();
        let ret = k::studio_worker(s, x, y, m, u, v, t)?;
        save(2, &[x, y], &[m, u, v, t], &before, s, ret);
        Ok(ret)
    }
    pub fn studio_text(
        r: u32,
        fix: bool,
        n: &[u8],
        h: &[u8],
        d: &[u8],
        v: u64,
        out: &mut [u8],
    ) -> R<i64> {
        let ret = k::studio_text(r, fix, n, h, d, v, out)?;
        save(
            3,
            &[r as u64, fix as u64, v],
            &[n, h, d, &out[..usize::try_from(ret).unwrap()]],
            &[],
            &[],
            u32::try_from(ret).unwrap(),
        );
        Ok(ret)
    }
}
