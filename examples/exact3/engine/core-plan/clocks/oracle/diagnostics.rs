    use crate::clock_abi::cp_clocks_boot_wire as encode;
    let mut count=0;
    for error in std::iter::once(TimerActionError::MissingRouter)
        .chain(errors.into_iter().map(TimerActionError::Trap)) {
        let (words,text) = timer_wire(&error);
        let expected = format!("timer boot: {error:?}");
        let mut bytes=vec![0; expected.len()+1];
        for size in [0,expected.len()-1,expected.len(),expected.len()+1] {
            let n=encode(&words,text.as_bytes(),&mut bytes[..size]).unwrap();
            if size<expected.len() {
                assert_eq!(n,u32::MAX-2,"short {error:?}");
            } else {
                assert_eq!(n as usize,expected.len());
                assert_eq!(&bytes[..n as usize],expected.as_bytes());
            }
        }
        count+=1;
    }
    for bad in [&[0; 4][..], &[26,0,0,0], &[4,0,u64::MAX,0], &[1], &[1,0,0,0,0,0,0,0], &[1,0,0,0,11,0,0,0]] {
        assert_eq!(encode(bad,b"",&mut [0;128]),Ok(u32::MAX));
    }
    assert_eq!(encode(&[],b"unexpected",&mut [0;128]),Ok(u32::MAX));
    println!("TIMER_ERRORS {count}");
