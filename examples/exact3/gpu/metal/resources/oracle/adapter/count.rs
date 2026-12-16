fn count_indexed_indirect(commands: &[Command]) -> usize {
    let mut tags = [0; 256];
    let mut total = 0;
    for chunk in commands.chunks(tags.len()) {
        for (tag, cmd) in tags.iter_mut().zip(chunk) {
            *tag = match cmd {
                Command::SetIndexBuffer(..) => 16,
                Command::DrawIndexedIndirect(..) => 22,
                _ => 0,
            };
        }
        total += gm_resources::gm_indirect_count(&tags[..chunk.len()]).unwrap() as usize;
    }
    total
}
