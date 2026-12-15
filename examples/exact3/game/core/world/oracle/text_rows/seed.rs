use exact_game_core::*;
use exact_game_core::data::DecodeError;

#[derive(Clone, Data)]
struct Note(#[data(owned)] String);
#[derive(Clone, Copy, Data)]
struct Score(u32);
components! { saved: [Note, Score] }

struct Letters;
impl Game for Letters {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn schema() -> (Vec<u64>, Vec<u8>) {
    let mut saved=Vec::new();
    let mut widths=Vec::new();
    for (i,c) in exact_game_core::list().columns.iter().chain(list().columns).enumerate() {
        if c.class==Class::Saved {
            saved.push([c.id,i as u64,u64::from(c.writer==By::Game)]);
        }
        widths.push(if c.id==Note::ID {9} else if c.id==Score::ID {4} else {0});
    }
    saved.sort_unstable();
    (saved.into_iter().flatten().collect(),widths)
}

fn answer(s:&mut Staging<'_>,id:u64,k:u32,value:&[u8]) -> (u32,u32,String) {
    match s.stage(id,k,value) {
        Ok(()) => (0,0,String::new()),
        Err(Unstaged::Column(actual)) => { assert_eq!(actual,id); (1,0,String::new()) }
        Err(Unstaged::Row(e)) => {
            let text=e.to_string();
            let (code,at)=match e {
                DecodeError::End{at} => (2,at),
                DecodeError::Invalid{at,what:"the end of the value"} => (3,at),
                DecodeError::Invalid{at,what:"a row staged once"} => (4,at),
                DecodeError::Invalid{at,what:"a length within the bytes"} => (9,at),
                DecodeError::Invalid{at,what:"UTF-8"} => (10,at),
                other => panic!("{other:?}"),
            };
            (code,at as u32,text)
        }
    }
}
