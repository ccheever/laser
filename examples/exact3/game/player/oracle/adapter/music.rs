#[cfg(feature="music")]
pub struct MusicBridge {
    scheduler:exact_game_music::MusicScheduler,
    state:laser_k::PlyMusic,
    scratch_sfx:Vec<f32>,
    music_fifo:Vec<f32>,
}
#[cfg(feature="music")]
impl MusicBridge {
    pub fn new(scheduler:exact_game_music::MusicScheduler,bus:f32,master:f32)->Self {
        Self{scheduler,state:laser_k::ply_music_new(bus,master).unwrap(),
             scratch_sfx:Vec::new(),music_fifo:Vec::new()}
    }
    pub fn scheduler_mut(&mut self)->&mut exact_game_music::MusicScheduler {&mut self.scheduler}
    pub fn set_gains(&mut self,bus:f32,master:f32){
        self.state=laser_k::ply_music_gains(&self.state,bus,master).unwrap();
    }
    pub fn render_mixed(&mut self,player:&mut Player,frames:usize,
        mut make_queue:impl FnMut(usize)->exact_game_music::StreamQueue,out:&mut Vec<f32>)->u64 {
        let mut clipped=0;
        loop {
            let tick=exact_game_core::Tick(self.state.tick);
            self.state=laser_k::ply_music_step(&self.state,frames.try_into().unwrap(),
                self.music_fifo.len().try_into().unwrap(),clipped).unwrap();
            let s=self.state;
            match s.action {
                0=>return s.clipped,
                1=>{
                    player.mix(frames);
                    player.interleave(frames,&mut self.scratch_sfx);
                }
                2=>{self.scheduler.render_tick(tick,&mut self.music_fifo,&mut make_queue);}
                3=>{
                    let at=s.head as usize;
                    out.resize(s.needed as usize,0.);
                    let music=&self.music_fifo[at..at+out.len()];
                    clipped=laser_k::game_music_mix(&self.scratch_sfx,music,out,s.bus,s.master).unwrap() as u64;
                    player.gain=laser_k::ply_apply(player.gain,out,true).unwrap();
                }
                4=>{
                    let kept=laser_k::ply_compact(&mut self.music_fifo,s.trim).unwrap();
                    self.music_fifo.truncate(kept as usize);
                }
                5=>panic!("music output exceeds the K slice limit"),
                _=>unreachable!()
            }
        }
    }
}
