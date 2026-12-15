fn write(chunk: &Chunk, from:usize, order:&mut Mirror)->u64 {
    let entries=&chunk.entries[from..];
    if entries.is_empty(){return 0}
    order.write_run(chunk.id*CHUNK+from as u32,entries.len() as u32,|data|{
        for (value,bytes) in entries.iter().zip(data.chunks_exact_mut(4)){
            bytes.copy_from_slice(&value.1.to_le_bytes());
        }
    })
}

