use exact_game_core::{Identity, Inbound, InputEvent, InputKind::*, Player, Pointer as Sample, PointerPhase, Ray, Tick};
use exact_game_playtest::{RecordedDrive, RecordedInput, RecordedPin};

fn vector(recorded: bool, row: (u32,[u64;16],&[u8],&[u8]), want: &[u8]) {
    let (tag,v,a,b) = row;
    let mut bytes = vec![tag as u8, recorded as u8, a.len() as u8, b.len() as u8];
    bytes.extend(v.into_iter().flat_map(u64::to_le_bytes));
    bytes.extend(a);
    bytes.extend(b);
    bytes.extend(want);
    super::emit("wire", &bytes);
}

pub fn run() {
    use exact_game_data::encode;
    let pin = RecordedPin { tick: Tick(u64::MAX), input_cursor: 0 };
    let drive = RecordedDrive {
        arguments: vec![0,255,1], seed: 201, identity: Identity { logic: 7, content: 8 },
        inputs: vec![], pins: vec![pin],
    };
    let raw = encode(&drive);
    let mut v = [0;16];
    v[..4].copy_from_slice(&[201,7,8,0]);
    vector(false, (7,v,&drive.arguments,&[]), &raw[..raw.len()-20]);
    v[..2].copy_from_slice(&[pin.tick.0,pin.input_cursor]);
    vector(false, (8,v,&[],&[]), &raw[raw.len()-20..]);
    let mut kinds = vec![
        Pressed("a".into()), Released(String::new()),
        Axis("xé".into(), [-0.0, f32::from_bits(0xffc00042)]),
        Arguments(vec![2,0,255]), Message(Inbound{topic:"x".into(),payload:vec![0,2]}),
        Content{resource:u64::MAX,digest:789},
    ];
    for phase in [PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel] {
        for ray in [None, Some(Ray{origin:[-1,2,-3],direction:[4,0,i32::MIN]})] {
            kinds.push(Pointer(Sample{position:[-500,32],view_size:[320,200],view:9,phase,ray}));
        }
    }
    for kind in kinds {
        let event=InputEvent{at:Tick(91),player:Player(255),kind};
        vector(false,super::input_wire::event(&event,None),&encode(&event));
        let input=RecordedInput{enqueue:Tick(56),event};
        vector(true,super::input_wire::event(&input.event,Some(56)),&encode(&input));
    }
}
