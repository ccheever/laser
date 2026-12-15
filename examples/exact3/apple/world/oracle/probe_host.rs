#[test]
fn aw_capture_host() {
    let status=Status::default();
    for i in 0..12 {
        let before=lock(&status.untaken).len();
        status.refuse(Refusal(format!("refusal {i}")));
        let queued=lock(&status.untaken).len()>before;
        println!("AW aw_room({before})=={queued}");
        assert_eq!(status.refusal().unwrap().0,format!("refusal {i}"));
    }
    use exact_gpu_device::{Device,Frame,SubmissionId};
    let mut d=NullDevice::new(3);
    d.submit(SubmissionId(1),&Frame{commands:vec![],bytes:vec![0;1024]});
    println!("AW aw_submit(false)=={}",d.poll().len());
}
