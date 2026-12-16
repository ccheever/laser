fn sufficient(entries: &[Binding], binding: u32, minimum: u64) -> bool {
    entries.iter().any(|entry| {
        let (buffer, size) = match entry.resource {
            BindingResource::Buffer(_, _, size) => (true, size),
            _ => (false, 0),
        };
        gm_preflight::gm_minimum(binding, entry.binding, minimum, size, buffer).unwrap()
    })
}
