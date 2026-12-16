    pub(crate) fn from_plain_text(s: &str) -> Self {
        let mut cells = Vec::with_capacity(s.len());
        let mut page = [0u32; 512];
        let mut start = 0;
        while (start as usize) < s.len() {
            let got = engine_k::te_flow_plain_page(s.as_bytes(), start, &mut page).unwrap();
            let packet = u64::try_from(got).expect("refused plain flow");
            start = packet as u32;
            for pair in page[..(packet >> 32) as usize * 2].chunks_exact(2) {
                cells.push(Cell {byte:pair[0],ch_and_tag:pair[1]});
            }
        }
        let mut flow = Self {
            cells,
            text: exact_layout::ShapeParagraph::from(s),
            ..Default::default()
        };
        flow.finish_indices();
        flow
    }

    pub(crate) fn finish_indices(&mut self) {
        self.cells.shrink_to_fit();
        let n = u32::try_from(self.cells.len()).unwrap();
        let len = u32::try_from(self.text.len()).unwrap();
        if engine_k::te_flow_needs_indices(len, n).unwrap() {
            self.indices.resize(self.text.len(),0);
            let size = engine_k::te_flow_finish_indices(self.text.as_bytes(), n, &mut self.indices).unwrap();
            assert_eq!(size, i64::from(len));
        }
    }

    pub fn styles_valid(&self, styles: &[TextStyle]) -> bool {
        let available=styles.len().try_into().unwrap();
        if self.columns.flags&2==0 {
            return engine_k::te_flow_styles_valid(&[],self.cells.len().try_into().unwrap(),available).unwrap();
        }
        self.columns.pages(|page| {
            let mut styles=[0;128];
            for (slot,row) in styles.iter_mut().zip(page.chunks_exact(5)) { *slot=row[4]; }
            let n=page.len()/5;
            engine_k::te_flow_styles_valid(&styles[..n],n as u32,available).unwrap()
        })
    }
    pub fn index(&self, byte: usize) -> usize {
        engine_k::te_flow_index(self.text.as_bytes(), self.cells.len().try_into().unwrap(),
            byte.try_into().unwrap_or(u32::MAX), &self.indices).unwrap() as usize
    }
    pub fn style(&self, i: usize) -> usize {
        if self.columns.flags&2!=0 { return self.columns.row(i)[4] as usize; }
        engine_k::te_flow_style(&[], i.try_into().unwrap_or(u32::MAX)).unwrap() as usize
    }
