let style=TextStyle{white_space:WhiteSpace::Pre,..Default::default()};
for raw in ["", "abc ", "éñx", "aאבb", "🦋abc𠮷", "aa bb","é\t\nש"] {
    let flow=whitespace::phase_one(&Items::plain(raw),std::slice::from_ref(&style));
    for first in 0..=flow.text.len() {
        for last in first..=flow.text.len() {
            let mut row=vec![flow.text.len() as u32,flow.cells.len() as u32,first as u32,last as u32,
                flow.index(first) as u32,flow.index(last) as u32];
            row.extend(flow.text.as_bytes().iter().map(|&b|b as u32));
            emit(&row);
        }
    }
}
