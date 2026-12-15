    if st_k::st_refresh(held.as_ref().map_or(&[][..],|(b,_)|b.as_slice()), &bytes,
        held.is_some(), seeds.has(Seed::DescriptionHeld)).unwrap(){
