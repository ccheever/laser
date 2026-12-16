    // The Rust oracle supplies both the final sum and simulated replies
    // for the polynomial unavailable on this processor.
    for ieee in [true,false] {
        let chunks=[left, &[][..], right];
        let reference=|s:&[&[u8]]| if ieee {web::crc32(s)} else {format::checksum(s)};
        let expected=reference(&chunks);
        let hw=(a&2)!=0;
        let mut state=[0,0,0,7,0];
        let ask=if hw {2} else {1};
        assert_eq!(k::sw_a_stream(&mut state,3,0,ieee,hw,&[],0).unwrap(),ask);
        for (index,bytes) in chunks.iter().enumerate() {
            assert_eq!(state[1],index as u64);
            let reply=if hw {!reference(&chunks[..=index])} else {0};
            let op=k::sw_a_stream(&mut state,3,bytes.len() as u64,ieee,hw,bytes,reply).unwrap();
            assert_eq!(op,if index==2 {0} else {ask});
        }
        assert_eq!(state[2],expected as u64);
        assert_eq!(state[3],7+if ieee {entry.len() as u64} else {0});
        let mut req=[0;3];
        let mut at=0;
        let sample=&random[..i as usize%24];
        while at<sample.len() {
            let word=sample.len()-at>=8;
            let value=if word {format::u64_at(sample,at).unwrap()} else {u64::from(sample[at])};
            let op=k::sw_a_register(ieee,sample,expected,&mut req).unwrap();
            assert_eq!(op,1+2*u32::from(ieee)+u32::from(word));
            at+=if word {8} else {1};
            assert_eq!(req,[at as u64,value,u64::from(expected)]);
        }
        assert_eq!(k::sw_a_register(ieee,sample,expected,&mut req).unwrap(),0);
    }
