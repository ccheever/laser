// Only the original tests construct an Observation with serde_json::from_value,
// mutate its named fields and pass it back to serde_json::to_string.
use super::*;
const NONE: u64 = u32::MAX as u64;

#[derive(Clone, Debug, Default)]

pub(crate) struct Observation {
    pub id: String,
    pub command: String,
    pub build_prepare: Option<String>,
    pub recording: String,
    pub provisional: bool,
    pub writes: Vec<String>,
    pub simctl: Option<Vec<String>>,
    pub slots: Option<usize>,
}

impl Observation {
    pub(super) fn pack(&self) -> (Vec<u64>, Vec<u8>) {
        let mut w = vec![NONE; 9];
        let mut text = vec![];
        for (i, v) in [
            Some(&self.id),
            Some(&self.command),
            self.build_prepare.as_ref(),
            Some(&self.recording),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = v {
                w[i] = w.len() as u64;
                w.push(put(&mut text, v));
            }
        }
        w[4] = self.provisional as u64;
        for (i, list) in [(5, Some(&self.writes)), (6, self.simctl.as_ref())] {
            if let Some(list) = list {
                w[i] = w.len() as u64;
                w.push(span(w.len() + 1, list.len()));
                w.extend(list.iter().map(|s| put(&mut text, s)));
            }
        }
        if let Some(n) = self.slots {
            w[7] = w.len() as u64;
            w.push(n as u64);
        }
        w[8] = w.len() as u64;
        (w, text)
    }
    pub(super) fn unpack(w: &[u64], text: &[u8]) -> Self {
        let string = |i: usize| get(text, w[w[i] as usize]);
        let list = |i: usize| {
            let s = w[w[i] as usize];
            let at = (s >> 32) as usize;
            w[at..at + s as u32 as usize]
                .iter()
                .map(|&v| get(text, v))
                .collect()
        };
        Self {
            id: string(0),
            command: string(1),
            build_prepare: (w[2] != NONE).then(|| string(2)),
            recording: string(3),
            provisional: w[4] != 0,
            writes: list(5),
            simctl: (w[6] != NONE).then(|| list(6)),
            slots: (w[7] != NONE).then(|| w[w[7] as usize] as usize),
        }
    }
    pub(crate) fn recording(&self) -> String {
        let (w, text) = self.pack();
        let mut dst = vec![0; 64];
        let mut scratch = vec![0; space(128 + text.len() * 6 + w.len() * 3)];
        let n = k::lo_trace_recording(&w, &text, &mut scratch, &mut dst).unwrap();
        assert_eq!(n, 64);
        sized(dst, n)
    }
    pub(crate) fn recorded_for(&self, (command, prepare): &(String, Option<&str>)) -> bool {
        let (w, text) = self.pack();
        let mut other = vec![];
        let c = put(&mut other, command);
        let p = prepare.map_or(u64::MAX, |s| put(&mut other, s));
        let mut scratch = vec![0; space(128 + text.len() * 6 + w.len() * 3)];
        match k::lo_trace_recorded_for(&w, &text, &other, c, p, &mut scratch).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("invalid row"),
        }
    }
}

pub(crate) fn parse(s: &[u8]) -> Result<Vec<Observation>, String> {
    let Table {
        words: w,
        text,
        count: n,
    } = decode(s)?;
    let mut at = 0;
    Ok((0..n)
        .map(|_| {
            let row = Observation::unpack(&w[at..], &text);
            at += w[at + 8] as usize;
            row
        })
        .collect())
}

// The input is an already decoded test Value. Forward the one-row document
// to K for field handling. Serialize only K's output for the caller.
impl<'de> serde::Deserialize<'de> for Observation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        let bytes = serde_json::to_vec(&[value]).map_err(serde::de::Error::custom)?;
        parse(&bytes)
            .map_err(serde::de::Error::custom)?
            .pop()
            .ok_or_else(|| serde::de::Error::custom("empty observation"))
    }
}
impl serde::Serialize for Observation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (words, text) = self.pack();
        let mut buf = vec![0; space(512 + 6 * text.len() + 12 * words.len())];
        let n = k::lo_trace_pretty(&words, &text, &mut buf)
            .map_err(|_| serde::ser::Error::custom("pretty"))?;
        let v: Value =
            serde_json::from_slice(&buf[..n as usize]).map_err(serde::ser::Error::custom)?;
        v.serialize(s)
    }
}
