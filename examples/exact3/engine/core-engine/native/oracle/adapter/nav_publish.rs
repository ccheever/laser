impl Navigation {
    pub fn publish(
        &self,
        reader: &ReaderProjection,
        numbers: &NodeNumbers,
        sides: &mut Sides,
        pushed: &BTreeSet<u64>,
    ) -> Result<(), String> {
        let p = self.packet(reader, numbers, sides)?;
        let n = p.words.len() / 32;
        let mut ids = vec![0; n];
        let mut facts = vec![0; n];
        let mut ends = vec![0; n];
        let mut stack = vec![0; 2 * n];
        let mut shape = vec![0; 10 + 3 * n];
        let mut dst = vec![0; p.words.len()];
        let mut text = vec![0; p.pool.len() + p.words.len()];
        let mut buf = vec![0; text.len()];
        let pushed: Vec<_> = pushed.iter().copied().collect();
        sides.chrome.clear();
        sides.chrome_items.clear();
        sides.covered.clear();
        loop {
            let status = ce_native_abi::ce_navigation_publish(
                &p.words,
                &p.edges,
                &p.pool,
                &pushed,
                cfg!(exact_host_appkit),
                &mut ids,
                &mut facts,
                &mut ends,
                &mut stack,
                &mut shape,
                &mut dst,
                &mut text,
                &mut buf,
            )
            .map_err(|e| format!("{e:?}"))?;
            let arg = (status >> 32) as u32;
            match status as u32 {
                0=>break,
                1=>{text.resize(text.len()*2,0);buf.resize(buf.len()*2,0);}
                10=>return Err(format!("navigationScroll `{}` names multiple nodes in its route; give exactly one scroll node that id",p.read(arg))),
                11=>return Err(format!("navigationScroll `{}` is not a scroll node; name a scroll",p.read(arg))),
                _=>return Err(format!("navigation projection refused {status}"))
            }
        }
        let string =
            |a: u32, n: u32| String::from_utf8(buf[a as usize..(a + n) as usize].to_vec()).unwrap();
        for (&node, &i) in &p.ids {
            let a = &dst[i as usize..];
            if a[0] != 0 {
                insert(
                    sides,
                    exact_scene::Chrome::new(node, a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]),
                    string(a[9], a[10]),
                );
            }
            if a[11] != 0 {
                side(sides, exact_scene::Covered::new(node, a[11]));
            }
            if a[12] != 0 {
                insert(
                    sides,
                    exact_scene::ChromeItem::new(node, a[12], a[13], a[14], a[15], a[16]),
                    string(a[17], a[18]),
                );
            }
        }
        Ok(())
    }
}
