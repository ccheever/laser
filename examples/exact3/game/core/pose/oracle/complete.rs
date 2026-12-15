include!(env!("POSE_REPLAY_ABI"));
use std::io::Read;

fn main() {
    let mut total = 0;
    let mut buf = vec![0; 264 * 256];
    let mut paths: Vec<_> = std::fs::read_dir("complete")
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 4);
    for path in paths {
        let mut file = std::fs::File::open(&path).unwrap();
        let size = usize::try_from(file.metadata().unwrap().len()).unwrap();
        assert_eq!(size % 264, 0);
        for at in (0..size).step_by(buf.len()) {
            let n = (size - at).min(buf.len());
            file.read_exact(&mut buf[..n]).unwrap();
            let fail = gc_pose_packets(&buf[..n]).unwrap();
            assert_eq!(fail, 0, "{path:?}, byte offset {at}");
        }
        total += size / 264;
        println!("{} {}", path.display(), size / 264);
    }
    println!("total {total}");
}
