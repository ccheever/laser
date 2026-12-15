    fn measure_paragraph(
        &self,
        text: &str,
        style: ResolvedStyle,
        _runs: &[u8],
        max_width: f32,
    ) -> Metrics {
        let row=crate::ah_text_marshal::style(style,0);
        let mut key=[0;32];
        let mut selected=[0];
        let n=crate::ah_k::ah_measure_measure_paragraph(&[],&row,0,max_width.to_bits(),&mut key,&mut selected).unwrap();
        assert_eq!(n,32);
        let word=|i:usize|u32::from_le_bytes(key[i..i+4].try_into().unwrap());
        self.measure_styled(text,f32::from_bits(word(0)),word(4) as u16,word(8)as u16,
          word(12)!=0,f32::from_bits(word(16)),word(20)!=0,f32::from_bits(word(24)))
    }
