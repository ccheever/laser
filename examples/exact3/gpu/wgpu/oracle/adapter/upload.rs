use crate::k;
use std::sync::mpsc;

pub(crate) struct UploadBelt {
    words: [u64; 7],
    free: Vec<wgpu::Buffer>,
    tx: mpsc::Sender<Option<wgpu::Buffer>>,
    rx: mpsc::Receiver<Option<wgpu::Buffer>>,
    staged: Vec<u8>,
    ops: Vec<[u64; 5]>,
    #[cfg(debug_assertions)]
    pub unpacked: bool,
    #[cfg(debug_assertions)]
    pub excess: bool,
    #[cfg(debug_assertions)]
    pub keep_all: bool,
}
impl UploadBelt {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            words: [0; 7],
            tx,
            rx,
            free: vec![],
            staged: vec![],
            ops: vec![],
            #[cfg(debug_assertions)]
            unpacked: false,
            #[cfg(debug_assertions)]
            excess: false,
            #[cfg(debug_assertions)]
            keep_all: false,
        }
    }
    fn keep(&self) -> bool {
        #[cfg(debug_assertions)]
        {
            self.keep_all
        }
        #[cfg(not(debug_assertions))]
        {
            false
        }
    }
    fn event(&mut self, event: u32, count: u64) -> u64 {
        let keep = self.keep();
        k::wg_belt(&mut self.words, event, count, keep).unwrap()
    }
    pub fn pending(&self) -> bool {
        self.words[3] != 0
    }
    #[cfg(debug_assertions)]
    pub fn counter(&self, slot: usize) -> u64 {
        self.words[slot]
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
        mut offset: u64,
        mut bytes: &[u8],
    ) {
        #[cfg(debug_assertions)]
        if self.excess {
            self.excess = false;
            self.write(queue, target_id, target, offset, bytes);
            self.excess = true;
        }
        if cfg!(target_arch = "wasm32") && !bytes.is_empty() {
            queue.write_buffer(target, offset, bytes);
            self.event(0, bytes.len() as u64);
            return;
        }
        while !bytes.is_empty() {
            let mut op = [0; 5];
            let start = self.words[0] as usize;
            let n = k::wg_upload(
                &mut self.words,
                &mut op,
                target_id,
                offset,
                bytes.len().try_into().unwrap(),
            )
            .unwrap() as usize;
            self.staged.resize(self.words[0] as usize, 0);
            assert!(k::wg_copy(&bytes[..n], &mut self.staged[start..]).unwrap());
            self.ops.push(op);
            bytes = &bytes[n..];
            offset += n as u64;
        }
    }
    pub fn flush(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        buffers: &crate::store::Store<u32, wgpu::Buffer>,
    ) {
        if self.words[1] == 0 {
            return;
        }
        self.reclaim();
        let size = k::wg_chunk_size().unwrap();
        let mut staging = Vec::with_capacity(self.words[0].div_ceil(size) as usize);
        let keep = self.keep();
        for data in self.staged.chunks(size as usize) {
            let buf = match k::wg_belt(&mut self.words, 1, data.len() as u64, keep).unwrap() {
                1 => self.free.pop().unwrap(),
                0 => device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size,
                    usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: true,
                }),
                _ => unreachable!(),
            };
            buf.get_mapped_range_mut(..data.len() as u64)
                .unwrap()
                .copy_from_slice(data);
            buf.unmap();
            staging.push(buf);
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        for [chunk, src, target, dst, len] in self.ops.drain(..) {
            encoder.copy_buffer_to_buffer(
                &staging[chunk as usize],
                src,
                &buffers[&(target as u32)],
                dst,
                len,
            );
        }
        queue.submit([encoder.finish()]);
        self.event(2, 0);
        for buf in staging {
            if self.event(3, 0) == 1 {
                let (tx, ready) = (self.tx.clone(), buf.clone());
                buf.map_async(wgpu::MapMode::Write, .., move |result| {
                    let _ = tx.send(result.ok().map(|()| ready));
                });
            }
        }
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
            self.free.shrink_to(4)
        }
    }
    #[cfg(debug_assertions)]
    pub fn retained(&mut self) -> (usize, usize, usize) {
        self.reclaim();
        (
            (self.words[2] + self.words[3]) as usize,
            self.staged.capacity(),
            self.ops.capacity(),
        )
    }
}
