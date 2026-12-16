use std::{hint::black_box, time::Instant};

#[inline(never)]
fn prefix(q: &mut [u64]) -> u32 {
    if q.len() < 8 || q.len() % 2 != 0 || q[2] > ((q.len() - 8) / 2) as u64 {
        return 2;
    }
    let n = q[2] as usize;
    let (header, rows) = q.split_at_mut(8);
    header[3..].fill(0);
    let (flight, retired) = rows.split_at(2 * n);
    for f in flight.chunks_exact(2) {
        header[3] += 1;
        if f[1] != 1 {
            if f[1] != 0 && f[1] != 2 {
                header[7] = f[1];
            }
            break;
        }
        header[0] = f[0];
        header[4] += 1;
    }
    for r in retired.chunks_exact(2) {
        if r[0] > header[0] { break; }
        header[5] += 1;
        header[6] += u64::from(header[1] != 0 && r[1] == 2);
    }
    u32::from(header[7] != 0)
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "K";
    let mut rows = [[0u64; 26]; 4];
    for (q, status) in rows.iter_mut().zip([0, 1, 2, 4294967292]) {
        *q = [0,1,3,99,99,99,99,99,1,1,2,status,3,1,1,0,2,1,2,2,3,2,4,0,6,2];
        let mut a = *q;
        let mut b = *q;
        assert_eq!(prefix(&mut a), bridge::gv_queue_reap(&mut b).unwrap());
        assert_eq!(a,b);
    }
    let mut checksum = 0u64;
    let calls = 500_000;
    let start = Instant::now();
    for i in 0..calls {
        let mut row = rows[i % rows.len()];
        let q = black_box(&mut row[..]);
        let status = if k { bridge::gv_queue_reap(q).unwrap() } else { prefix(q) };
        checksum += u64::from(status) + black_box(row)[..8].iter().sum::<u64>();
    }
    println!("{calls} {checksum} {} {}", start.elapsed().as_nanos(), size_of_val(&rows[0]));
}
