fn caption(line:Line) {
    let (tag,a,b,key,detail,scope)=parts(&line);
    let r=Scenario::named("text").line(line).run::<GameClock>();
    let mut row=vec![tag as u8];
    row.extend(a.to_le_bytes());
    row.extend(b.to_le_bytes());
    for name in [&key,&detail,&scope]{append(&mut row,name);}
    row.extend(r.lines[0].text.as_bytes());
    vector("caption",&row);
}
