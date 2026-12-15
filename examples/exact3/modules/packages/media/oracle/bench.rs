use std::hint::black_box;
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let mut cap = exact_pkg_media::CaptureSession::new(2);
    let mut s = [0; 13];
    k::med_capture(&mut s, 0, 2, 0, 0, 0).unwrap();
    let t = std::time::Instant::now();
    let mut count = 0u64;
    for i in 0..500000 {
        let now = black_box(i);
        let result = if use_k {
            assert_eq!(k::med_capture(&mut s, 1, now, 1, 0, 0).unwrap(), 0);
            assert_eq!(k::med_capture(&mut s, 2, now + 500, 0, 0, 0).unwrap(), 0);
            let mut dst = [0; 3];
            assert_eq!(k::med_metadata(0, &mut dst).unwrap(), 3);
            exact_pkg_media::RecordingOutput {
                container: String::from_utf8(dst.to_vec()).unwrap(),
                duration_ms: s[5],
                has_audio: s[2] != 0,
                has_video: s[3] != 0,
                fragmented_mp4: s[4] != 0,
            }
        } else {
            cap.start_recording(true, false, exact_pkg_media::AudioCodec::Rfc6716Voice, now)
                .unwrap();
            cap.stop_recording(now + 500).unwrap()
        };
        count += black_box(result).duration_ms;
    }
    println!("{} {}", t.elapsed().as_nanos(), count);
}
