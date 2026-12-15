// Keep the stock file model as an independent oracle. The callback
// returns the K answer after comparing it with that oracle.
#[derive(Default)]
struct FileHistory {
    calls: Vec<u64>,
    bytes: Vec<u8>,
    fault: Option<Refusal>,
}

#[derive(Clone, Default)]
pub(super) struct Files {
    model: Rc<RefCell<FileHistory>>,
    oracle: exact_store_faults::Files,
}

impl Files {
    fn request(
        &self,
        op: u64,
        file: u32,
        at: u64,
        length: u64,
        data: &[u8],
    ) -> Result<Vec<u8>, Refusal> {
        let mut h = self.model.borrow_mut();
        let start = h.bytes.len() as u64;
        h.calls.extend([op, file as u64, at, length, start, 0]);
        h.bytes.extend_from_slice(data);
        let mut reply = vec![0; 9];
        loop {
            let need = fh_k::fh_fault_model(&h.calls, &h.bytes, &mut reply).unwrap();
            assert_ne!(need, u32::MAX, "model command rejected");
            if need as usize <= reply.len() {
                reply.truncate(need as usize);
                break;
            }
            reply.resize(need as usize, 0);
        }
        match reply.remove(0) {
            0 => Ok(reply),
            1 => Err(Refusal::NotFound),
            2 => Err(Refusal::ShortRead),
            3 => Err(Refusal::NoSpace),
            4 => Err(Refusal::Host("file number already used".into())),
            5 => Err(h.fault.clone().unwrap()),
            code => panic!("bad model status {code}"),
        }
    }
    fn from_image(image: Image) -> Self {
        let files = Self {
            oracle: exact_store_faults::Files::from_image(image.clone()),
            ..Default::default()
        };
        for (id, b) in image {
            files.request(9, id, 0, b.len() as u64, &b).unwrap();
        }
        files
    }
    fn create(&self, id: u32) -> Result<(), Refusal> {
        let result = self.request(6, id, 0, 0, &[]).map(drop);
        assert_eq!(result, self.oracle.create(id));
        result
    }
    fn remove(&self, id: u32) -> Result<(), Refusal> {
        let result = self.request(7, id, 0, 0, &[]).map(drop);
        assert_eq!(result, self.oracle.remove(id));
        result
    }
    fn fail_at(&self, call: usize, refusal: Refusal) {
        let code = match refusal {
            Refusal::NotFound => 1,
            Refusal::ShortRead => 2,
            Refusal::NoSpace => 3,
            _ => 5,
        };
        self.model.borrow_mut().fault = Some(refusal.clone());
        self.request(8, 0, call as u64, code, &[]).unwrap();
        self.oracle.fail_at(call, refusal);
    }
}
impl FileInventory for Files {
    fn present(&self) -> Vec<u32> {
        let data = self.request(10, 0, 0, 0, &[]).unwrap();
        let mut words = data
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()));
        let n = words.next().unwrap();
        let value: Vec<u32> = words.collect();
        assert_eq!(data.len(), (n as usize + 1) * 4);
        assert_eq!(value, self.oracle.present());
        value
    }
}
impl FileLayer for Files {
    fn len(&mut self, id: u32) -> Result<u64, Refusal> {
        let result = self
            .request(1, id, 0, 0, &[])
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()));
        assert_eq!(result, self.oracle.len(id));
        result
    }
    fn read(&mut self, id: u32, at: u64, out: &mut [u8]) -> Result<(), Refusal> {
        let mut expected = out.to_vec();
        let result = self
            .request(2, id, at, out.len() as u64, &[])
            .map(|b| out.copy_from_slice(&b));
        assert_eq!(result, self.oracle.read(id, at, &mut expected));
        assert_eq!(out, expected);
        result
    }
    fn write(&mut self, id: u32, at: u64, b: &[u8]) -> Result<(), Refusal> {
        let result = self.request(3, id, at, b.len() as u64, b).map(drop);
        assert_eq!(result, self.oracle.write(id, at, b));
        result
    }
    fn truncate(&mut self, id: u32, len: u64) -> Result<(), Refusal> {
        let result = self.request(4, id, len, 0, &[]).map(drop);
        assert_eq!(result, self.oracle.truncate(id, len));
        result
    }
    fn flush(&mut self, id: u32) -> Result<(), Refusal> {
        let result = self.request(5, id, 0, 0, &[]).map(drop);
        assert_eq!(result, self.oracle.flush(id));
        result
    }
}
