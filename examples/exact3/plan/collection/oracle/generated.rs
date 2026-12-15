// Each reader sees every generated envelope, including readers whose
// product links intentionally exclude the selected declaration.
struct Seed(u64);

impl Seed {
    fn draw(&mut self, n:usize)->usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize)%n
    }

    fn envelope(&mut self, stock:&[&[u8]], i:usize) -> Vec<u8> {
        let wire=stock[self.draw(stock.len())];
        let block_len=u32_at(wire,12);
        let name=u32_at(wire,17);
        let fields=21+name;
        let end=16+block_len;
        let mut bytes=wire.to_vec();
        let byte=i as u8;
        match self.draw(32) {
            0=>bytes.truncate(self.draw(wire.len())),
            1=>bytes[self.draw(12)]=byte,
            2=>bytes[12..16].copy_from_slice(&(self.draw(end) as u32).to_le_bytes()),
            3=>bytes[16]=byte,
            4=>bytes[17..21].copy_from_slice(&[byte;4]),
            5=>bytes[end..end+4].copy_from_slice(&[byte;4]),
            6=>bytes.extend([byte;4]),
            7=>bytes[fields+8]=byte,
            8=>bytes[fields+9]=byte,
            9=>bytes[fields+10]=byte,
            10=>{
                let other=stock[self.draw(stock.len())];
                bytes[4..12].copy_from_slice(&other[4..12]);
            }
            11=>{
                let other=stock[self.draw(stock.len())];
                bytes.truncate(end);
                bytes.extend(&other[16+u32_at(other,12)..]);
            }
            12..=16=>{
                let names=["","😀","\0","a\r\nb","é","a\"b","~1","\x60","\\","🍓","\u{301}","雪","\u{7f}"];
                let mut fresh=format!("row-{i}").into_bytes();
                if self.draw(2)==0 {fresh.clear();}
                for _ in 0..self.draw(9) {fresh.extend(names[self.draw(names.len())].as_bytes());}
                if self.draw(4)==0 {fresh.push(byte);}
                bytes[12..16].copy_from_slice(&((block_len-name+fresh.len()) as u32).to_le_bytes());
                bytes[17..21].copy_from_slice(&(fresh.len() as u32).to_le_bytes());
                bytes.splice(21..fields,fresh);
            }
            17=>{
                let prefix=self.draw(block_len+1);
                bytes[12..16].copy_from_slice(&(prefix as u32).to_le_bytes());
                bytes.drain(16+prefix..end);
            }
            18=>{
                let k=self.draw(20);
                bytes[12..16].copy_from_slice(&((block_len+k) as u32).to_le_bytes());
                bytes.splice(end..end,vec![byte;k]);
            }
            19=>{
                let at=fields+14+wire[fields+9] as usize;
                let bits=[0,1,1u64<<63,0x7ff0000000000000,0x7ff8000000000001,0x4080000000000000];
                bytes[at..at+8].copy_from_slice(&bits[self.draw(bits.len())].to_le_bytes());
            }
            _=>{
                for _ in 0..1+self.draw(4) {
                    let at=17+self.draw(block_len-1);
                    bytes[at]=self.draw(256) as u8;
                }
            }
        }
        bytes
    }
}

thread_local! {
    static LAST: std::cell::RefCell<Vec<u8>> = const {std::cell::RefCell::new(Vec::new())};
}

fn generated(raw:&[u8]) -> [[u32;4];4] {
    let mut stock=Vec::new();
    let mut pos=0;
    while pos<raw.len() {
        let n=u32_at(raw,pos+4);
        stock.push(&raw[pos+8..pos+8+n]);
        pos+=8+n;
    }
    let previous=std::panic::take_hook();
    std::panic::set_hook(Box::new(move |message| {
        LAST.with(|last| {
            let frame=last.borrow();
            let _=std::fs::write("different.bin",&*frame);
            eprintln!("first differing frame {frame:?}");
        });
        previous(message);
    }));
    let mut seed=Seed(0xc15cf82197bc8839);
    let mut runs:[Cases;4]=Default::default();
    for i in 0..1000000 {
        let bytes=seed.envelope(&stock,i);
        LAST.with(|last|last.borrow_mut().clone_from(&bytes));
        let purpose=if seed.draw(4)==0 {1+seed.draw(2) as u8} else {0};
        for (reader,run) in runs.iter_mut().enumerate() {
            run.check(&bytes,reader as u8,purpose);
        }
    }
    runs.map(|c|c.counts)
}
