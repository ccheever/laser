// The host owns opaque channel objects, locks and mpsc endpoints.
// K assigns handles, retains the directory and drives send requests.
use ss_bindings::routes::ffi as hub_ffi;
struct Channels {
    keys: Vec<u8>,
    directory: Vec<u32>,
    handles: Vec<ChannelState>,
}
impl Channels {
    fn new() -> Self {
        Self {
            keys: vec![],
            directory: vec![0; 3],
            handles: vec![],
        }
    }
    fn find(&self, key: &str) -> Option<usize> {
        let id = hub_ffi::ss_channel_find(key.as_bytes(), &self.keys, &self.directory).unwrap();
        (id as usize).checked_sub(1)
    }
    fn get(&self, key: &str) -> Option<&ChannelState> {
        Some(&self.handles[self.find(key)?])
    }
    fn get_mut(&mut self, key: &str) -> Option<&mut ChannelState> {
        let index = self.find(key)?;
        Some(&mut self.handles[index])
    }
    fn enter(
        &mut self,
        key: &str,
        replacement: Option<ChannelState>,
        base: u64,
    ) -> &mut ChannelState {
        self.keys.resize(self.keys.len() + key.len(), 0);
        self.directory.extend([0; 5]);
        let r =
            hub_ffi::ss_channel_enter(key.as_bytes(), &mut self.keys, &mut self.directory).unwrap();
        assert_ne!(r, 0);
        self.keys.truncate(self.directory[0] as usize);
        self.directory.truncate(self.directory[1] as usize * 5 + 3);
        let index = r as u32 as usize - 1;
        if r >> 32 != 0 {
            assert_eq!(index, self.handles.len());
            self.handles
                .push(replacement.unwrap_or_else(|| ChannelState::new(base)));
        } else if let Some(st) = replacement {
            self.handles[index] = st;
        }
        &mut self.handles[index]
    }
}

#[derive(Default)]
struct Listeners {
    state: [u32; 3],
    handles: Vec<SyncSender<Vec<u8>>>,
}
impl Listeners {
    fn len(&self) -> usize {
        self.state[0] as usize
    }
    fn push(&mut self, tx: SyncSender<Vec<u8>>) {
        self.handles.reserve(1);
        let id = hub_ffi::ss_listen(&mut self.state, self.handles.capacity() as u32).unwrap();
        assert_eq!(id as usize, self.handles.len() + 1);
        self.handles.push(tx);
    }
    fn dispatch(&mut self, bytes: &[u8]) {
        let mut step = hub_ffi::ss_fanout(&mut self.state, 0).unwrap();
        while step as u32 != 0 {
            let pos = step as u32 as usize - 1;
            let result = match self.handles[pos].try_send(bytes.to_vec()) {
                Ok(()) => 1,
                Err(TrySendError::Full(_)) => 2,
                Err(TrySendError::Disconnected(_)) => 3,
            };
            step = hub_ffi::ss_fanout(&mut self.state, result).unwrap();
            let keep = (step >> 32) as usize;
            if keep != 0 {
                self.handles.swap(keep - 1, pos);
            }
        }
        self.handles.truncate(self.len());
    }
}
