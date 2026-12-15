use crate::template::{ScreenSession, TemplateError};
use exact_sdui_wire::{ScalarValue, KEEPALIVE_PING};
use std::collections::{hash_map::RandomState, BTreeMap};
use std::hash::{BuildHasher, Hasher};
use std::sync::{
    mpsc::{self, Receiver, SyncSender, TrySendError},
    Mutex, MutexGuard,
};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_HISTORY: usize = 64;
pub const MAX_SUBSCRIBER_QUEUE: usize = 32;

fn entropy(salt: u64) -> u64 {
    let mut h = RandomState::new().build_hasher();
    h.write_u128(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
    );
    h.write_u64(salt);
    h.finish()
}
fn framed(b: &[u8]) -> Vec<u8> {
    let mut dst = vec![0; b.len() + 4];
    assert_eq!(
        push_ffi::ss_push_frame(b, &mut dst).unwrap() as usize,
        dst.len()
    );
    dst
}
pub struct PushSubscription {
    pub epoch: u64,
    pub catchup_frames: Vec<Vec<u8>>,
    pub rx: Receiver<Vec<u8>>,
}
struct ChannelState {
    epoch: u64,
    kind: u32,
    init: Vec<u8>,
    skel: Vec<u8>,
    done: Vec<u8>,
    session: Option<ScreenSession>,
    log: ChannelReplay,
    subscribers: Listeners,
}
impl ChannelState {
    fn new(epoch: u64) -> Self {
        Self {
            epoch,
            kind: 1,
            init: vec![],
            skel: vec![],
            done: vec![],
            session: None,
            log: ChannelReplay::new(),
            subscribers: Listeners::default(),
        }
    }
    fn cold(&self, request: u32) -> Vec<Vec<u8>> {
        let mut frames = vec![self.init.clone(), self.skel.clone()];
        match request {
            11 => frames.extend(self.log.checkpoint()),
            12 => match self.session.as_ref().unwrap().checkpoint_deltas() {
                Ok(v) => frames.extend(v.iter().map(|d| framed(d))),
                Err(_) => return vec![],
            },
            _ => unreachable!(),
        }
        frames.push(self.done.clone());
        frames
    }
    fn publish(&mut self, seq: u64, raw: &[u8]) {
        let frame = framed(raw);
        self.log.record(seq, &frame);
        self.subscribers.dispatch(&frame);
    }
}
pub struct PushHub {
    epoch: u64,
    channels: Mutex<Channels>,
}
impl Default for PushHub {
    fn default() -> Self {
        Self::new()
    }
}
impl PushHub {
    pub fn new() -> Self {
        Self::with_epoch(entropy(0xE3_1222))
    }
    pub fn with_epoch(epoch: u64) -> Self {
        Self {
            epoch: push_ffi::ss_push_hub_with_epoch(epoch).unwrap(),
            channels: Mutex::new(Channels::new()),
        }
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    fn request(&self, op: u32, key: &str, id: u64) -> (MutexGuard<'_, Channels>, [u64; 5], u32) {
        let mut tx = [0; 5];
        assert_eq!(push_ffi::ss_push_start(op, &mut tx).unwrap(), 1);
        let map = self.channels.lock().unwrap();
        let (kind, old) = map.get(key).map_or((0, 0), |st| (st.kind, st.epoch));
        let mut request = push_ffi::ss_push_locked(&mut tx, kind, self.epoch, old, id).unwrap();
        if request == 2 {
            let sample = entropy(tx[3]);
            request = push_ffi::ss_push_complete(&mut tx, sample).unwrap();
        }
        (map, tx, request)
    }
    fn install(
        &self,
        op: u32,
        key: &str,
        id: u64,
        seq: u64,
        init: Vec<u8>,
        skel: Vec<u8>,
        done: Vec<u8>,
        session: Option<ScreenSession>,
    ) -> u64 {
        let (mut map, tx, request) = self.request(op, key, id);
        assert_eq!(request, 3);
        let mut state = ChannelState::new(tx[2]);
        state.kind = tx[4] as u32;
        state.log.reset(id, seq);
        state.init = init;
        state.skel = skel;
        state.done = done;
        state.session = session;
        map.enter(key, Some(state), self.epoch);
        tx[2]
    }
    pub fn attach_session(&self, channel: &str, session: ScreenSession) -> u64 {
        let c = session.compiled();
        self.install(
            0,
            channel,
            c.skeleton_id,
            session.seq(),
            framed(&c.init_bytes),
            framed(&c.skeleton_bytes),
            framed(&c.done_bytes),
            Some(session),
        )
    }
    pub fn publish_skeleton(
        &self,
        channel: &str,
        skeleton_id: u64,
        seq: u64,
        init_frame: &[u8],
        skeleton_frame: &[u8],
    ) {
        let mut done = [0; 14];
        let r = push_ffi::ss_screen_done(skeleton_id, false, &mut done).unwrap();
        self.install(
            1,
            channel,
            skeleton_id,
            seq,
            framed(init_frame),
            framed(skeleton_frame),
            framed(&done[..(r >> 32) as usize]),
            None,
        );
    }
    pub fn update_session(
        &self,
        channel: &str,
        updates: &[(&str, ScalarValue)],
    ) -> Result<(u64, Option<(u64, Vec<u8>)>), TemplateError> {
        let (mut map, mut tx, request) = self.request(2, channel, 0);
        if request != 6 {
            let mut buf = vec![0; channel.len() + 256];
            let r = push_ffi::ss_push_error(request, channel.as_bytes(), &mut buf).unwrap();
            let (s, f) = buf[..(r >> 32) as usize].split_at(r as u32 as usize);
            return Err(TemplateError {
                code: match request {
                    4 => "UNKNOWN_CHANNEL",
                    5 => "UNATTACHED_CHANNEL",
                    _ => unreachable!(),
                },
                message: std::str::from_utf8(s).unwrap().into(),
                fix: Some(std::str::from_utf8(f).unwrap().into()),
            });
        }
        let st = map.get_mut(channel).unwrap();
        let session = st.session.as_mut().unwrap();
        let delta = session.diff(updates)?;
        match push_ffi::ss_push_complete(&mut tx, delta.is_some() as u64).unwrap() {
            8 => Ok((tx[2], None)),
            16 => {
                let seq = session.seq();
                let bytes = delta.unwrap();
                st.publish(seq, &bytes);
                Ok((tx[2], Some((seq, bytes))))
            }
            _ => unreachable!(),
        }
    }
    pub fn publish_delta(
        &self,
        channel: &str,
        skeleton_id: u64,
        seq: u64,
        delta_frame: &[u8],
    ) -> bool {
        let (mut map, _, request) = self.request(3, channel, 0);
        if request != 7 {
            return false;
        }
        let st = map.get_mut(channel).unwrap();
        let mut words = vec![0; 196];
        if !push_ffi::ss_push_accept(
            delta_frame,
            skeleton_id,
            seq,
            st.log.ring[3],
            st.log.ring[2],
            false,
            true,
            &mut words,
        )
        .unwrap()
        {
            return false;
        }
        st.log
            .merge(delta_frame, &words[4..4 + words[3] as usize * 3]);
        st.publish(seq, delta_frame);
        true
    }
    pub fn snapshot_stream_for_channel(
        &self,
        channel: &str,
        client_epoch: Option<u64>,
        client_skeleton_id: Option<u64>,
        client_last_seq: Option<u64>,
        latest_delta: Option<&[u8]>,
    ) -> Option<(u64, Vec<u8>)> {
        let (map, tx, request) = self.request(4, channel, 0);
        if request != 9 {
            return None;
        }
        let st = map.get(channel).unwrap();
        let session = st.session.as_ref().unwrap();
        let c = session.compiled();
        let present = client_epoch.is_some() as u32
            + 2 * client_skeleton_id.is_some() as u32
            + 4 * client_last_seq.is_some() as u32
            + 8 * latest_delta.is_some() as u32;
        let stream = if push_ffi::ss_push_shortcut(
            tx[2],
            c.skeleton_id,
            st.log.ring[2],
            client_epoch.unwrap_or(0),
            client_skeleton_id.unwrap_or(0),
            client_last_seq.unwrap_or(0),
            present,
        )
        .unwrap()
        {
            c.encode_delta_stream(latest_delta.unwrap())
        } else {
            c.encode_stream_with_deltas(&session.checkpoint_deltas().ok()?)
        };
        Some((tx[2], stream))
    }
    pub fn subscribe(
        &self,
        channel: &str,
        epoch: Option<u64>,
        id: Option<u64>,
        seq: u64,
    ) -> PushSubscription {
        let (mut map, tx, request) = self.request(5, channel, 0);
        let (sender, rx) = mpsc::sync_channel(tx[4] as usize);
        let st = map.enter(channel, None, self.epoch);
        let catchup_frames = match request {
            10 => vec![],
            11 | 12 => st
                .log
                .replay(tx[2], epoch, id, seq)
                .unwrap_or_else(|| st.cold(request)),
            _ => unreachable!(),
        };
        st.subscribers.push(sender);
        PushSubscription {
            epoch: tx[2],
            catchup_frames,
            rx,
        }
    }
    pub fn send_keepalive(&self, channel: &str) {
        let (mut map, _, request) = self.request(6, channel, 0);
        if request == 13 {
            map.get_mut(channel)
                .unwrap()
                .subscribers
                .dispatch(&KEEPALIVE_PING)
        }
    }
    pub fn subscriber_count(&self, channel: &str) -> usize {
        let (map, _, request) = self.request(7, channel, 0);
        if request == 14 {
            map.get(channel).unwrap().subscribers.len()
        } else {
            0
        }
    }
    pub fn channel_epoch(&self, channel: &str) -> u64 {
        self.request(8, channel, 0).1[2]
    }
}
