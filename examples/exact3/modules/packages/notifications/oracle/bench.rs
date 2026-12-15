const ROUNDS: usize = 20000;
fn once(laser: bool) -> String {
    let raw = "https://notes.example:443/n/%34%32";
    let schemes = vec![String::from("https")];
    let hosts = vec![String::from("notes.example")];
    if laser {
        let mut buf = [0; 128];
        let n = k::nt_validate_tap_url(
            raw.as_bytes(),
            b"\x05\0\0\0https",
            b"\x0d\0\0\0notes.example",
            &mut buf,
        )
        .unwrap();
        assert_eq!(buf[0], b'Y');
        String::from_utf8(buf[1..n as usize].to_vec()).unwrap()
    } else {
        exact_pkg_notifications::native::validate_tap_url(raw, &schemes, &hosts).unwrap()
    }
}
