// Rust holds the contract provider's opaque payload and the K byte
// loan. Convert to Swift and link types only at their respective calls.
use super::*;
pub(super) struct Selection(Vec<u8>);

impl Selection {
    fn boundary(&self) -> usize {
        let end = self.0.len() - 1;
        u32::from_le_bytes(self.0[end - 4..end].try_into().unwrap()) as usize
    }
    pub fn launch(&self) -> bool {
        *self.0.last().unwrap() != 0
    }
    fn pairs(&self) -> &[u8] {
        &self.0[self.boundary()..self.0.len() - 5]
    }
    pub fn is_empty(&self) -> bool {
        self.pairs().is_empty()
    }
    pub fn has_contacts(&self) -> bool {
        self.boundary() != 0
    }
    pub fn contacts(&self) -> Vec<String> {
        k::strings(&self.0[..self.boundary()])
    }
    pub fn first(&self) -> Option<String> {
        k::frames(self.pairs())
            .first()
            .map(|s| std::str::from_utf8(s).unwrap().to_owned())
    }
    pub fn for_link(&self) -> BTreeMap<String, String> {
        k::frames(self.pairs())
            .chunks_exact(2)
            .map(|p| {
                (
                    std::str::from_utf8(p[0]).unwrap().into(),
                    std::str::from_utf8(p[1]).unwrap().into(),
                )
            })
            .collect()
    }
}

pub(super) fn acquire(source: &Path) -> Result<(&Path, contract::Manifest, Selection)> {
    let mut j = [0u64; 23];
    j[0] = 1;
    j[7] = 5;
    let mut c = [0u64; 8];
    let mut parent = None;
    let mut payload = None;
    let mut error = None;
    let mut status = k::at_products_inputs(&mut j, &c).unwrap();
    while status == 1 {
        c = [0; 8];
        c[..4].copy_from_slice(&j[9..13]);
        let effect: Result<()> = (|| {
            match j[11] {
                28 => {
                    parent = Some(
                        source
                            .parent()
                            .ok_or("app source needs a parent directory")?,
                    )
                }
                29 => payload = Some(contract::Manifest::read_with_source(parent.unwrap())?),
                33 => match j[13] {
                    0 => parent = None,
                    1 => payload = None,
                    2..=4 => (), // K projection died with the call.
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
            Ok(())
        })();
        match effect {
            Ok(()) => c[6] = j[11] - 28,
            Err(e) => {
                error = Some(e);
                c[5] = 1;
            }
        }
        status = k::at_products_inputs(&mut j, &c).unwrap();
        if status == 1 && j[11] == 30 {
            let bytes = &payload.as_ref().unwrap().1;
            let mut keys = vec![0; bytes.len()];
            match k::tape(bytes.len(), |e, t, d| {
                k::at_products_manifest(&mut j, bytes, e, t, &mut keys, d)
            }) {
                Ok(data) => {
                    assert_eq!((j[2], j[4], j[8]), (6, 0, 1));
                    return Ok((parent.unwrap(), payload.unwrap().0, Selection(data)));
                }
                Err(e) => {
                    error = Some(e);
                    assert_eq!(j[11], 33);
                }
            }
        }
    }
    assert_eq!((status, j[22]), (0, 0));
    Err(error.unwrap())
}
