#[repr(C)]
struct View<T> {
    ptr: T,
    len: u32,
}
fn read(s: &[u64]) -> View<*const u64> {
    View {
        ptr: s.as_ptr(),
        len: s.len() as u32,
    }
}
fn edit(s: &mut [u64]) -> View<*mut u64> {
    View {
        ptr: s.as_mut_ptr(),
        len: s.len() as u32,
    }
}
unsafe extern "C" {
    #[link_name = "study_split_scan"]
    fn scan(
        d: View<*const u64>,
        u: View<*const u64>,
        l: View<*mut u64>,
        a: View<*mut u64>,
        mid: u32,
        s: View<*mut u64>,
        r: *mut u64,
    ) -> u32;
}
fn main() {
    let mut x = 0xa39a3fdd13bc75fbu64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut count = 0;
    for n in (0..=68).chain([128, 512, 1024, 4096]) {
        let d: Vec<_> = (0..n).map(|_| next()).collect();
        let u: Vec<_> = (0..n).map(|_| next()).collect();
        let mut a = vec![0; n];
        let mut l = vec![0; n];
        let mut st = [0u64; 4];
        if n % 4 == 0 {
            for i in (0..n).rev() {
                a[i] = st[i % 4] & !d[i];
                st[i % 4] = a[i] | u[i];
                l[i] = st[i % 4];
            }
        }
        for cut in (0..=n as u32 + 1).chain([u32::MAX]) {
            let mut after = vec![44; n + 2];
            let mut live = vec![11; n + 2];
            let mut state = [77; 6];
            let mut result = 5;
            let valid = cut as usize <= n && n % 4 == 0 && cut % 4 == 0;
            let status = unsafe {
                scan(
                    read(&d),
                    read(&u),
                    edit(&mut live[1..=n]),
                    edit(&mut after[1..=n]),
                    cut,
                    edit(&mut state[1..5]),
                    &mut result,
                )
            };
            assert_eq!((status, result), (0, valid as u64));
            if valid {
                assert_eq!(after[1..=n], a);
                assert_eq!(live[1..=n], l);
                assert_eq!(state[1..5], st);
                assert_eq!(
                    (
                        after[0],
                        after[n + 1],
                        live[0],
                        live[n + 1],
                        state[0],
                        state[5]
                    ),
                    (44, 44, 11, 11, 77, 77)
                );
            } else {
                assert!(
                    after.iter().all(|x| *x == 44)
                        && live.iter().all(|x| *x == 11)
                        && state == [77; 6]
                );
            }
            count += 1;
        }
    }
    println!("{count} cases passed")
}
