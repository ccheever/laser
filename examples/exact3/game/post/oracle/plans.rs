// Crate-root observer in an otherwise unchanged scratch copy. Reach the
// private schedule function without exposing it in the shipping crate.
fn main() {
    parameter_observer::run();
    typed_vectors();
    let pixels=[31,37];
    for count in 0..5 {
        for mask in 0..256u32 {
            let flag=|b:u32| mask & (1<<b)!=0;
            let run=|f:fn(u32,[u32;2],bool,bool,bool,bool,bool,bool,bool)->Vec<ScheduledPass>|
                f(count,pixels,flag(1),flag(2),flag(3),flag(4),flag(5),flag(6),flag(7));
            let passes=if flag(0) {run(schedule::post_schedule::<true>)} else {run(schedule::post_schedule::<false>)};
            print!("post {count} {mask} {}",passes.len());
            for p in passes {
                if p.effect_ordinal().is_some() {
                    let destination=match p.target {
                        PassTarget::Color(name,_) | PassTarget::Linear(name,_)=>name,
                        PassTarget::View=>"view",
                        _=>unreachable!(),
                    };
                    eprintln!("pass {count} {mask} {destination}");
                }
                let kind=match p.name {
                    "post.depth"=>1, "post.scene"=>2, "post"=>3, "post.encoded"=>4, "post.hud"=>5, _=>0
                };
                let target=match p.target {PassTarget::Color(..)=>1,PassTarget::Linear(..)=>2,_=>0};
                let source=match p.reads.first(){Some(&"post.a")=>1,Some(&"post.b")=>2,_=>0};
                let depth=u32::from(p.reads.contains(&"post.depth"));
                let ordinal=p.effect_ordinal().unwrap_or(0);
                let clear=u32::from(kind==2 && p.clear_color==Some([0.;4]));
                print!(" {kind} {target} {source} {depth} {ordinal} {clear}");
            }
            println!();
        }
    }
    for width in [0,1,2,3,32,96,1280,u32::MAX] {
        let height=width.saturating_sub(1);
        for pct in [0,1,10,50,99,100] {
            for mask in 0..4 {
                let mut scene=ScaledScene::default();
                scale::set_fixture(&mut scene,pct);
                let passes=scene.schedule(exact_game_core::ViewId(7),[width,height],false,mask&1!=0,mask&2!=0).unwrap();
                assert!(scene.schedule(exact_game_core::ViewId(7),[width,height],false,mask&1!=0,mask&2!=0).is_none());
                let size=match passes[0].target {PassTarget::Color("scene",s)=>s,_=>[0,0]};
                print!("scale {width} {height} {pct} {mask} {} {} {}",size[0],size[1],passes.len());
                for p in passes {
                    let op=match (p.name,p.target) {("post.hud",_)=>4,("post",_)=>3,(_,PassTarget::Color(..))=>2,_=>1};
                    print!(" {op}");
                }
                println!();
            }
        }
    }
}
