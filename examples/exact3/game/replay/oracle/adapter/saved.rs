// These references borrow the original validated save. Nothing derived
// from a short workspace is returned to the user.
pub(crate) struct Saved<'a> {
    pub tick: Tick,
    pub arguments: &'a [u8],
}
pub(crate) fn saved(bytes: &[u8], capsule: bool) -> Result<Saved<'_>, exact_game_core::LoadError> {
    use exact_game_core::{development::DELIVERY, LoadError};
    use exact_game_data::{refusal::Fragment, DecodeError};
    let mut rows = vec![0; 96];
    let mut nodes = vec![0; 512];
    let mut scratch = vec![0; 256];
    let mut reason = [0; 192];
    let p = loop {
        let r = grbindings::ffi::gr_saved(
            bytes,
            capsule,
            DELIVERY,
            cfg!(exact_game_two_contacts),
            &mut rows,
            &mut nodes,
            &mut scratch,
            &mut reason,
        )
        .unwrap();
        match r.code {
            12 => rows.resize(r.detail as usize, 0),
            13 => nodes.resize(r.detail as usize, 0),
            14 => scratch.resize(r.detail as usize, 0),
            _ => break r,
        }
    };
    let at = p.at as usize;
    let id = p.detail;
    let invalid = |what| LoadError::Decode(DecodeError::Invalid { at, what });
    Err(match p.code {
        0=>{
            let begin=p.args as usize;
            return Ok(Saved{tick:Tick(p.tick),arguments:&bytes[begin..begin+id as usize]});
        }
        1=>LoadError::NotASave,
        2=>LoadError::Version{saved:p.version},
        3=>DecodeError::End{at}.into(),
        4=>invalid(match p.why {
            2=>"a length within the bytes",
            3=>"a count within the bytes",
            4=>"UTF-8",
            5=>"the end of the value",
            6=>"a shape",
            7=>"a shape nested at most 64 deep",
            8=>"unique field tags; give each field its own tag",
            9=>"a count whose entries fit in the remaining bytes",
            10=>"resources in increasing id order; write each resource once in id order",
            11=>"valid compact save section",
            _=>unreachable!(),
        }),
        5=>LoadError::Chance{saved:id,current:exact_game_core::CHANCE_ID},
        6=>LoadError::UnknownStorage{id,storage:p.why as u8},
        7=>LoadError::DuplicateResource{id},
        8=>LoadError::ContentSection{id},
        9=>LoadError::DuplicateCapability{name:std::str::from_utf8(&bytes[at..at+p.why as usize]).unwrap().into()},
        10=>match p.why {
            1=>DecodeError::End{at}.into(),
            2=>invalid("a count within the bytes"),
            3=>invalid("UTF-8"),
            4=>invalid("a bool"),
            5..=7=>{
                let ty=match p.why {
                    5=>17533732182600729999,
                    6=>230576590181802929,
                    _=>12636697160415451601,
                };
                DecodeError::UnknownVariant{ty,tag:id as u32}.into()
            }
            8=>invalid("the end of the value"),
            10=>invalid("held contact slots must be unique, ordered and down"),
            11=>invalid("pending ticks in ascending order, none before the saved tick; queue through Sim::input"),
            12=>invalid("at most 256 buffered or queued actions per player; consume or reduce pending presses"),
            13=>invalid("held pointer moves for an unrun tick; queue other input through Sim::input"),
            14=>invalid("press anchor for a contact that is not held; queue pointer input through Sim::input"),
            15=>invalid("duplicate press anchor for one contact; queue pointer input through Sim::input"),
            16=>invalid("a length within the bytes"),
            760|761=>LoadError::Content(Fragment::new(String::from_utf8(reason[..id as usize].to_vec()).unwrap(),if p.why==760 {"E0760"} else {"E0761"},vec![])),
            _=>unreachable!()
        },
        _=>unreachable!()
    })
}
