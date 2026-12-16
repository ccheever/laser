mod listing {
    use std::io;
    #[derive(Debug, PartialEq)]
    enum Refusal { Damage(&'static str), Host(String) }
    fn damage(text: &'static str) -> Refusal { Refusal::Damage(text) }
    fn host_error(e: io::Error) -> Refusal { Refusal::Host(e.to_string()) }

    mod original {
        use super::*;
        ORIGINAL
    }
    mod adapted {
        use super::*;
        ADAPTED
    }

    // A directory entry is never inspected. Each next() can yield a
    // value, an error or None, including None followed by another value.
    fn reply(word: u8, position: usize) -> Option<io::Result<()>> {
        match word {
            0 => None,
            1 => Some(Ok(())),
            2 => Some(Err(io::Error::new(io::ErrorKind::Interrupted, format!("read {position}")))),
            _ => unreachable!(),
        }
    }

    pub fn request(marked: bool, replies: &[u8]) -> u32 {
        let mut index = 0;
        let mut pending = None;
        let entries = std::iter::from_fn(|| {
            let position = index;
            index += 1;
            match replies.get(position) {
                Some(&word) => reply(word, position),
                None => {
                    pending = Some(index as u32);
                    reply(2, position)
                }
            }
        });
        let result = original::staged_entries(entries, marked);
        if let Some(op) = pending { return op; }
        match result {
            Ok(()) => 0,
            Err(Refusal::Damage(_)) => 3,
            Err(Refusal::Host(_)) => 4,
        }
    }

    pub fn compare(marked: bool, words: [u8; 2]) {
        let mut n = 0;
        let mut m = 0;
        let a = original::staged_entries(std::iter::from_fn(|| {
            n += 1;
            reply(words[n-1], n-1)
        }), marked);
        let b = adapted::staged_entries(std::iter::from_fn(|| {
            m += 1;
            reply(words[m-1], m-1)
        }), marked);
        assert_eq!((a,n), (b,m), "iteration mismatch {marked} {words:?}");
    }
}
