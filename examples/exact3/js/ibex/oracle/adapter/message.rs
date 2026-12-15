fn message_bytes(text: &str, reply: bool) -> String {
    let size = k::ibx_message(text.as_bytes(), reply, &mut []).unwrap();
    let mut dst = vec![0; usize::try_from(size).unwrap()];
    assert_eq!(k::ibx_message(text.as_bytes(), reply, &mut dst).unwrap(), size);
    String::from_utf8(dst).unwrap()
}
