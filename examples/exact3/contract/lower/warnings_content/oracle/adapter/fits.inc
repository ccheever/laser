#[cfg(test)]
fn fits(pieces:&[Piece],path:&str)->bool{
    let mut pattern=Vec::new();
    for piece in pieces{
        match piece{
            Piece::Hole=>pattern.push(255),
            Piece::Text(t)=>pattern.extend(t.as_bytes()),
        }
    }
    super::wc::fits(&pattern,path)
}
