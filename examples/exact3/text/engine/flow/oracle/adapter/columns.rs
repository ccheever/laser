// Only the session, its logical length and K's two presence bits survive
// projection. The builder with raw text, edge and checkpoint arenas drops.
#[derive(Default)]
struct MappedColumns {
    owner: Option<core::cell::RefCell<paragraph_k::host::Session>>,
    count: usize,
    flags: u32,
}

impl MappedColumns {
    fn append(&mut self, mode: u32, words: &[u32], count: usize) {
        let owner=self.owner.get_or_insert_with(|| {
            let mut s=paragraph_k::host::Session::new(1).unwrap();
            s.create(0).unwrap();
            core::cell::RefCell::new(s)
        });
        assert!(owner.get_mut().map_append(0,mode,words).unwrap());
        self.count+=count;
    }

    fn read(&self, start: usize, out: &mut [u32]) {
        assert!(self.owner.as_ref().unwrap().borrow_mut()
            .map_read(0,start.try_into().unwrap(),out).unwrap());
    }

    fn row(&self, i: usize) -> [u32;5] {
        let mut row=[0;5];
        self.read(i,&mut row);
        row
    }

    fn pages(&self, mut visit: impl FnMut(&[u32]) -> bool) -> bool {
        let mut page=[0;128*5];
        for first in (0..self.count).step_by(128) {
            let words=&mut page[..5*(self.count-first).min(128)];
            self.read(first,words);
            if !visit(words) { return false; }
        }
        true
    }

    fn push(&mut self, prefix:&[Cell], flags:u32, next:&[u32;7]) {
        self.flags |= flags & 3;
        if self.flags==0 {return;}
        if self.owner.is_none() {
            let mut page=[0;256];
            for cells in prefix.chunks(128) {
                for (row,c) in page.chunks_exact_mut(2).zip(cells) {
                    row.copy_from_slice(&[c.byte,c.ch_and_tag]);
                }
                self.append(1,&page[..2*cells.len()],cells.len());
            }
        }
        self.append(0,next,1);
    }
}

impl Clone for MappedColumns {
    fn clone(&self) -> Self {
        let mut copy=Self {flags:self.flags,..Self::default()};
        self.pages(|page| {
            copy.append(2,page,page.len()/5);
            true
        });
        copy
    }
}

impl PartialEq for MappedColumns {
    fn eq(&self, rhs:&Self) -> bool {
        if (self.flags,self.count)!=(rhs.flags,rhs.count) {return false;}
        let mut start=0;
        self.pages(|page| {
            let mut other=[0;128*5];
            rhs.read(start,&mut other[..page.len()]);
            start+=page.len()/5;
            page.chunks_exact(5).zip(other.chunks_exact(5)).all(|(a,b)|
                (self.flags&1==0 || a[2..4]==b[2..4]) && (self.flags&2==0 || a[4]==b[4]))
        })
    }
}

// Preserve the public Debug representation without retaining those vectors.
impl core::fmt::Debug for Flow {
    fn fmt(&self,f:&mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut sources=Vec::new();
        let mut styles=Vec::new();
        self.columns.pages(|page| {
            for row in page.chunks_exact(5) {
                if self.columns.flags&1!=0 {sources.push((row[2],row[3]));}
                if self.columns.flags&2!=0 {styles.push(row[4]);}
            }
            true
        });
        f.debug_struct("Flow").field("text",&self.text).field("cells",&self.cells)
            .field("edges",&self.edges).field("sources",&sources).field("cell_styles",&styles)
            .field("atomics",&self.atomics).field("has_paint_positions",&self.has_paint_positions)
            .field("space_or_hyphen_shapes",&self.space_or_hyphen_shapes)
            .field("has_place",&self.has_place).field("indices",&self.indices).finish()
    }
}
