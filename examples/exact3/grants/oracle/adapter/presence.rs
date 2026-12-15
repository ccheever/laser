use crate::ffi::*;
pub const PRESENCE_PREFIX: &str = "exact.presence.";
pub const PLATFORM_WORDS: [&str; 5] = [
    "apple.accessible=whenPasscodeSetThisDeviceOnly",
    "apple.accessible=whenUnlockedThisDeviceOnly",
    "apple.orWatch",
    "apple.orCompanion",
    "android.strongBox",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Policy {
    UserPresence,
    BiometryAny,
    BiometryCurrentSet,
    DeviceCredential,
}
impl Policy {
    pub const ALL: [Policy; 4] = [
        Self::UserPresence,
        Self::BiometryAny,
        Self::BiometryCurrentSet,
        Self::DeviceCredential,
    ];
    pub fn from_word(s: &str) -> Option<Self> {
        let n = gr_policy(s.as_bytes()).unwrap();
        n.checked_sub(1).map(|k| Self::ALL[k as usize])
    }
    pub fn word(self) -> &'static str {
        static WORDS: std::sync::OnceLock<[String; 4]> = std::sync::OnceLock::new();
        &WORDS.get_or_init(|| {
            Self::ALL.map(|v| {
                let mut buf = vec![0; 64];
                let n = gr_policy_word(v as u32 + 1, &mut buf, 0).unwrap();
                buf.truncate(n as usize);
                String::from_utf8(buf).unwrap()
            })
        })[self as usize]
    }
    pub fn may_use_biometry(self) -> bool {
        gr_may_use_biometry(self as u32 + 1).unwrap()
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Presence {
    pub policy: Policy,
    pub optional: bool,
    pub words: Vec<String>,
}
impl Presence {
    pub(crate) fn unpack(v: u32) -> Self {
        let words = (1..=4)
            .filter_map(|i| ((v >> (i * 4)) & 15).checked_sub(1))
            .map(|n| PLATFORM_WORDS[n as usize].into())
            .collect();
        Self {
            policy: Policy::ALL[((v & 7) - 1) as usize],
            optional: v & 8 != 0,
            words,
        }
    }
    fn pack(&self) -> u32 {
        let mut v = self.policy as u32 + 1 | ((self.optional as u32) << 3);
        for (i, w) in self.words.iter().enumerate() {
            v |= gr_platform(w.as_bytes()).unwrap() << (4 * (i + 1));
        }
        v
    }
    pub fn line_words(&self) -> String {
        let mut buf = vec![0; 256];
        let n = gr_line_words(self.pack(), &mut buf).unwrap();
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }
    pub fn has(&self, word: &str) -> bool {
        gr_has(self.pack(), word.as_bytes()).unwrap()
    }
}
pub fn presence_words(words: &[&str]) -> Result<Option<Presence>, String> {
    let mut v = 0;
    for word in words {
        let mut buf = vec![0; word.len() + 512];
        let n = gr_presence_push(v, word.as_bytes(), &mut buf).unwrap();
        if n >> 32 != 0 {
            buf.truncate((n >> 32) as usize);
            return Err(String::from_utf8(buf).unwrap());
        }
        v = n as u32;
    }
    Ok((v != 0).then(|| Presence::unpack(v)))
}
pub fn line_presence(line: &str) -> Option<(&str, Presence)> {
    let n = gr_line_presence(line.as_bytes(), &mut vec![0; line.len()]).unwrap();
    if n == 0 {
        return None;
    }
    let a = gr_presence_name(line.as_bytes()).unwrap() as usize;
    Some((&line[a..a + (n >> 32) as usize], Presence::unpack(n as u32)))
}
