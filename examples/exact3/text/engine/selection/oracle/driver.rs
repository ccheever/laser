let observed=std::fs::read(std::path::Path::new(env!("TMPDIR")).join("observed.bin")).unwrap();
let words:Vec<_>=observed.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect();
let mut i=0;
while i<words.len() {
    let end=i+1+words[i]as usize;
    emit(&words[i+1..end]);
    i=end;
}
// Probe stale hints and equal-byte boundaries using the stock partition.
for ends in [&[][..], &[0][..], &[1,1,2,5,7,7,7,8], &[0,1,2,3,4,5,6,7]] {
    for byte in 0..=9 {
        for hint in 0..=ends.len()+1 {
            let mut row=vec![4,ends.len()as u32,hint as u32,byte,
                ends.partition_point(|&v| v<=byte)as u32,0];
            row.extend_from_slice(ends);
            emit(&row);
        }
    }
}
for origin in [0_f64,-0.5,1.25,1e15] {
    for first in [0_f64,-3.,0.015625] {
        for last in [0_f64,0.015625,1.,1e16] {
            let used=(origin+(last-first))-origin;
            let mut row=vec![5];
            for v in [origin,first,last,used,origin+used] {
                row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
            }
            emit(&row);
        }
    }
}
