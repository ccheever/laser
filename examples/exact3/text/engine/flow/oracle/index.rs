fn index_cases() {
    let mut data=Vec::new();
    for text in [String::new(), "plain ascii".into(), "a😀 z界".into(), "x".repeat(1025),
                 "界".repeat(1024), "𝄞".repeat(1025), "abé".repeat(359)] {
        let flow=phase::phase_one(&Items::plain(&text), &[TextStyle::default()]);
        assert_eq!(flow.text.as_str(),text);
        let mut row=vec![];
        words(&mut row,&[text.len() as u32,flow.cells.len() as u32]);
        row.extend(text.as_bytes());
        for c in &flow.cells {
            words(&mut row,&[c.byte() as u32,c.ch() as u32]);
        }
        for byte in 0..=text.len()+1 {
            words(&mut row,&[flow.index(byte) as u32]);
        }
        words(&mut data,&[row.len() as u32]);
        data.extend(row);
    }
    std::fs::write("indices.bin",data).unwrap();
}
