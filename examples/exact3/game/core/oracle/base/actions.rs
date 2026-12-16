#![allow(dead_code, unused_imports)]
use exact_game_core::{Data, Player, Tick, InputEvent, InputKind, Pointer, PointerPhase, Inbound,
    data::{self, DecodeError, Reader, Writer, OrderedMap}};
use std::cell::RefCell;
type QueuedArgs = ();
include!("input_fixture.rs");

// A mixed registration order, including equal names on different players,
// the empty name, a prefix and non-ASCII UTF-8. Input owns the stored strings.
const KEYS:[(u8,&str);6]=[(2,"turn"),(0,"up"),(0,"u"),(0,"é"),(2,""),(2,"up")];
fn edge_order(edges:&[Edge]) -> u64 {
    edges.iter().fold(0u64,|h,(pl,s)|{
        let at=KEYS.iter().position(|(p,a)|*p==pl.0 && *a==s).unwrap();
        h*7+(at as u64+1)
    })
}
fn main() {
    let mut input=Input::default();
    for (pl,key) in KEYS {
        eprintln!("{pl}");
        eprintln!("{}",key.len());
        for b in key.as_bytes() { eprintln!("{b}"); }
    }
    // key index times three, plus 0 press, 1 release or 2 axis.
    let turns:&[(u64,bool,u8,&[usize])]=&[
        (0,false,6,&[0,3,4,0,9,12,2,17]),
        (1,false,0,&[15,6,6,5,8,2]),
        (2,true,6,&[16,13,1,7,3,9,10,3]),
        (3,true,6,&[0,1,0,4,3,14]),
        (4,false,1,&[4,3,4,3,15,2]),
        (5,false,6,&[7,7,4,10,13,1]),
        (6,false,6,&[6,7,3,12,10,11]),
        (7,false,2,&[]),
        (64,false,6,&[]),
        (65,false,6,&[13,16]),
        (66,true,6,&[3,4,15]),
        (67,false,6,&[]),
    ];
    for &(tick,fold,consume,events) in turns {
        for word in [tick,u64::from(fold),u64::from(consume),events.len() as u64] { eprintln!("{word}"); }
        for (i,&e) in events.iter().enumerate() {
            eprintln!("{e}");
            let (pl,s)=KEYS[e/3];
            let kind=match e%3 {
                0=>InputKind::Pressed(s.into()),
                1=>InputKind::Released(s.into()),
                _=>InputKind::Axis(s.into(),[f32::from_bits(0x80000000+i as u32), f32::from_bits(0x7fc00100+tick as u32)])
            };
            input.pending.queue.push(InputEvent{at:Tick(tick),player:Player(pl),kind});
        }
        input.admit(Tick(tick),fold,&mut vec![]);
        if consume<6 {
            let (pl,s)=KEYS[usize::from(consume)];
            input.player(Player(pl)).consume(s);
            input.player(Player(pl)).consume(s);
        }
        println!("{}",edge_order(&input.pressed));
        println!("{}",edge_order(&input.released));
        for (pl,s) in KEYS {
            let p=input.player(Player(pl));
            let (mut flags,a)=(0u64,p.axis(s));
            for b in [p.held(s),p.pressed(s),p.released(s),p.pressed_within(s,0),p.pressed_within(s,1),p.pressed_within(s,60)] {
                flags=flags*2+u64::from(b);
            }
            println!("{flags}");
            println!("{}",u64::from(a[0].to_bits())+(u64::from(a[1].to_bits())<<32));
        }
        input.finish_tick();
        println!("{}",input.pending.presses.len());
    }
}
