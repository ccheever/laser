        packet.0.truncate(start);
        let paths=packet.strings(&paths);
        let row=lit["row"].as_str().map_or(u32::MAX,|s|packet.string(s));
        let count=cli_k::cli_motion_instances(&packet.0,paths,row,line,col,&mut hits).unwrap();
        let found=&hits[..usize::try_from(count).unwrap()];
