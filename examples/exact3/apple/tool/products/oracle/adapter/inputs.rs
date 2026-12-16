// Synchronous loan. Typed provider slots are private to this invocation.
// K issues each operation and decides whether to transfer or release.
use super::*;
type Worlds = BTreeMap<String, String>;
type Inputs<'a> = (&'a Path, contract::Manifest, bool, Worlds, Vec<String>);

pub(super) fn acquire(source: &Path) -> Result<Inputs<'_>> {
    let mut j = [0u64; 23];
    j[0] = 1;
    j[7] = 5;
    let mut answer = [0u64; 8];
    let mut parent = None;
    let mut manifest: Option<contract::Manifest> = None;
    let mut launch = None;
    let mut surfaces = None;
    let mut contacts = None;
    let mut error = None;
    loop {
        match products::k::at_products_inputs(&mut j, &answer).unwrap() {
            0 => {
                if j[4] != 0 {
                    return Err(error.unwrap());
                }
                assert_eq!(&j[17..22], &[0, 1, 2, 3, 4]);
                assert_eq!(j[8], 1);
                return Ok((
                    parent.unwrap(),
                    manifest.unwrap(),
                    launch.unwrap(),
                    surfaces.unwrap(),
                    contacts.unwrap(),
                ));
            }
            1 => (),
            _ => unreachable!(),
        }
        answer = [0; 8];
        answer[..4].copy_from_slice(&j[9..13]);
        let result: Result<()> = (|| {
            match j[11] {
                28 => {
                    parent = Some(
                        source
                            .parent()
                            .ok_or("app source needs a parent directory")?,
                    )
                }
                29 => {
                    assert_eq!(j[12], 0);
                    manifest = Some(contract::Manifest::read(parent.unwrap())?);
                }
                30 => {
                    assert_eq!(j[12], 1);
                    launch = Some(launch_link(&manifest.as_ref().unwrap().json)?);
                }
                31 => {
                    assert_eq!(j[12], 1);
                    surfaces = Some(worlds(&manifest.as_ref().unwrap().json)?);
                }
                32 => {
                    assert_eq!((j[12], j[13]), (1, 3));
                    contacts = Some(contact_surfaces(
                        &manifest.as_ref().unwrap().json,
                        surfaces.as_ref().unwrap(),
                    )?);
                }
                33 => {
                    assert_eq!(j[12], j[13]);
                    match j[13] {
                        0 => parent = None,
                        1 => manifest = None,
                        2 => launch = None,
                        3 => surfaces = None,
                        4 => contacts = None,
                        _ => unreachable!(),
                    }
                    return Ok(());
                }
                _ => unreachable!(),
            }
            answer[6] = j[11] - 28;
            Ok(())
        })();
        if let Err(reason) = result {
            error = Some(reason);
            answer[5] = 1;
        }
    }
}
