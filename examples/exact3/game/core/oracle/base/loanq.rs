use exact_game_core::{InputEvent, InputKind, Player, Pointer, PointerPhase, Tick};

#[derive(PartialEq)]
enum InputFault { AdmissionKeepsHeldMove }
#[derive(Default)]
struct Pending { queue: Vec<InputEvent> }
#[derive(Default)]
struct Queue { pending: Pending, moves: Vec<InputEvent>, fault: Option<InputFault> }
include!("loanq_def.rs");

fn sample(rows:&[InputEvent]){
    let mut total=0u64;
    for event in rows {
        let v=match &event.kind {
            InputKind::Pointer(p)=>p.position[0] as u64,
            InputKind::Arguments(bytes)=>bytes[0] as u64,
            _=>unreachable!()
        };
        total=total.wrapping_mul(65599).wrapping_add(v);
    }
    println!("{}\n{total}",rows.len());
}

fn main(){
    let mut rows=vec![];
    for (i,(tick,player,view,tag)) in [
        (9,0,2,3),(8,0,2,3),(9,1,2,3),(9,0,3,3),(9,0,2,3),(0,0,0,3),
        (9,0,2,4),(12,1,3,4),(7,1,0,4),(9,0,2,3),(9,0,2,4),(8,1,2,3),
        (0,0,0,3),(9,1,2,3),(9,0,3,3),(u64::MAX,0,1,4),(8,0,2,3),(9,0,2,4),
    ].into_iter().enumerate(){
        let mut event=pointer(tick,PointerPhase::Move,(i+1) as i32);
        event.player=Player(player);
        if tag==4 {event.kind=InputKind::Arguments(vec![(i+1) as u8]);}
        if let InputKind::Pointer(p)=&mut event.kind { p.view=view; }
        for word in [tick,player as u64,view as u64,tag,(i+1) as u64] {eprintln!("{word}");}
        rows.push(event);
    }
    for keep in [false,true] {
        let mut queue=Queue {moves:rows[..6].to_vec(),fault:keep.then_some(InputFault::AdmissionKeepsHeldMove),..Default::default()};
        for event in &rows[6..] {
            println!("{}",queue.push(event.clone()));
            sample(&queue.pending.queue);
            sample(&queue.moves);
        }
        queue.pending.arguments().nth(2).unwrap()[0]=83;
        sample(&queue.pending.queue);
        let mut snapshot=queue.pending.queue.clone();
        snapshot.remove(2);
        sample(&snapshot);
    }
}
