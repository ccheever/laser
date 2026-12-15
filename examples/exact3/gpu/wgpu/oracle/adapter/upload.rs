use crate::k;
use std::sync::mpsc;

pub(crate) struct UploadBelt {
    words: [u64; 10],
    free: Vec<wgpu::Buffer>,
    tx: mpsc::Sender<Option<wgpu::Buffer>>,
    rx: mpsc::Receiver<Option<wgpu::Buffer>>,
    staged: Vec<u8>,
    ops: Vec<[u64; 5]>,
}
impl UploadBelt {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            words: [0; 10],
            tx,
            rx,
            free: vec![],
            staged: vec![],
            ops: vec![],
        }
    }
    #[cfg(debug_assertions)]
    pub fn seed(&mut self, option: u32, enabled: bool) {
        k::wg_seed_belt(&mut self.words, option, enabled).unwrap();
    }
    fn keep(&self) -> bool {
        self.counter(9) != 0
    }
    fn event(&mut self, event: u32, count: u64) -> u64 {
        let keep = self.keep();
        k::wg_belt(&mut self.words, event, count, keep).unwrap()
    }
    pub fn pending(&self) -> bool {
        self.counter(3) != 0
    }
    pub fn counter(&self, slot: u32) -> u64 {
        k::wg_meter(&self.words, slot).unwrap()
    }
    pub fn reclaim(&mut self) {
        while let Ok(ret) = self.rx.try_recv() {
            let event = if ret.is_some() { 4 } else { 5 };
            match self.event(event, 0) {
                0 => (),
                1 => self.free.push(ret.unwrap()),
                _ => panic!("unexpected completion"),
            }
        }
        let n = self.event(6, 0);
        self.free.truncate(n as usize);
    }
    pub fn write(
        &mut self,
        queue: &wgpu::Queue,
        target_id: u32,
        target: &wgpu::Buffer,
        offset: u64,
        bytes: &[u8],
    ) {
        let excess = self.counter(7) != 0;
        let mut cursor = [0; 4];
        loop {
            let mut op = [0; 5];
            match k::wg_feed(
                &mut self.words,
                &mut cursor,
                &mut op,
                target_id,
                offset,
                bytes.len() as u64,
                cfg!(target_arch = "wasm32"),
                excess,
            )
            .unwrap()
            {
                0 => return,
                1 => queue.write_buffer(target, offset, bytes),
                2 => {
                    self.staged.resize(self.words[0] as usize, 0);
                    assert!(
                        k::wg_copy(
                            &bytes[cursor[2] as usize..cursor[0] as usize],
                            &mut self.staged[cursor[3] as usize..]
                        )
                        .unwrap()
                    );
                    self.ops.push(op);
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn flush(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        buffers: &crate::store::Store<u32, wgpu::Buffer>,
    ) {
        let mut cursor = [0; 10];
        let mut staging = Vec::new();
        let mut encoder = None;
        let keep = self.keep();
        loop {
            match k::wg_flush(&mut self.words, &mut cursor, keep).unwrap() {
                0 => return,
                1 => self.reclaim(),
                action @ (2 | 3) => {
                    let buf = match action {
                        3 => self.free.pop().unwrap(),
                        _ => device.create_buffer(&wgpu::BufferDescriptor {
                            label: None,
                            size: k::wg_chunk_size().unwrap(),
                            usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                            mapped_at_creation: true,
                        }),
                    };
                    let data = &self.staged[cursor[5] as usize..cursor[1] as usize];
                    buf.get_mapped_range_mut(..cursor[6])
                        .expect("belt owns mapped chunk")
                        .copy_from_slice(data);
                    buf.unmap();
                    staging.push(buf);
                }
                4 => encoder = Some(device.create_command_encoder(&Default::default())),
                5 => {
                    let [chunk, src, target, dst, len] = self.ops[cursor[3] as usize - 1];
                    encoder.as_mut().unwrap().copy_buffer_to_buffer(
                        &staging[chunk as usize],
                        src,
                        &buffers[&(target as u32)],
                        dst,
                        len,
                    );
                }
                6 => {
                    queue.submit([encoder.take().unwrap().finish()]);
                }
                7 => {
                    let buf = &staging[cursor[4] as usize - 1];
                    let (tx, ready) = (self.tx.clone(), buf.clone());
                    buf.map_async(wgpu::MapMode::Write, .., move |result| {
                        let _ = tx.send(result.ok().map(|()| ready));
                    });
                }
                8 => (),
                9 => break,
                _ => unreachable!(),
            }
        }
        self.ops.clear();
        self.staged.clear();
        let actions = k::wg_trim(
            self.staged.capacity() as _,
            self.ops.capacity() as _,
            self.free.capacity() as _,
            keep,
        )
        .unwrap();
        if actions & 1 != 0 {
            self.staged = vec![]
        }
        if actions & 2 != 0 {
            self.ops = vec![]
        }
        if actions & 4 != 0 {
            self.free.shrink_to(k::wg_pool_limit().unwrap() as usize)
        }
    }
    #[cfg(debug_assertions)]
    pub fn retained(&mut self) -> (usize, usize, usize) {
        self.reclaim();
        (
            self.counter(10) as usize,
            self.staged.capacity(),
            self.ops.capacity(),
        )
    }
}
