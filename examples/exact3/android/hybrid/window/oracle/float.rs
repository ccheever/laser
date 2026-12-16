// Insert the two original methods verbatim below. Observe only the engine
// boundary so the oracle exercises every f32 before engine validation.
use super::*;
use exact_engine_api::{ViewportSample, Verdict};
use exact_core_engine::KeyboardPolicy;

struct Recorder {
    policy: Option<KeyboardPolicy>,
    sample: ViewportSample,
    call: u32,
    gap: f32,
    pumps: u32,
}

impl Recorder {

    fn keyboard_policy(&self) -> Option<KeyboardPolicy> { self.policy }
    fn viewport_sample(&self) -> ViewportSample { self.sample }
    fn pump_loader(&mut self, now: u64) { assert_eq!(now, 17); self.pumps+=1; }
    fn resize(&mut self, v: Viewport, e: SafeAreaInsets, now: u64) {
        assert_eq!(now, 17);
        self.call=1;
        self.sample=ViewportSample::from_viewport(v);
        self.sample.safe_area=e;
    }
    fn resize_placed(&mut self, s: ViewportSample, gap: f32) -> Verdict {
        self.call=2;
        self.sample=s;
        self.gap=gap;
        Verdict::Accepted
    }
    fn resize_with_sample(&mut self, s: ViewportSample) -> Verdict {
        self.sample=s;
        Verdict::Accepted
    }
}
struct Capture { engine: Recorder }
impl Capture {
    fn engine(&self) -> &Recorder { &self.engine }
    fn engine_mut(&mut self) -> &mut Recorder { &mut self.engine }
    fn resize(&mut self,v: Viewport,e: SafeAreaInsets,now: u64) { self.engine.resize(v,e,now); }
    fn pump_loader(&mut self,now: u64) { self.engine.pump_loader(now); }
    // STOCK_METHODS
}

fn same(got: u32, expected: u32) -> bool {
    got==expected || (f32::from_bits(got).is_nan() && f32::from_bits(expected).is_nan())
}

pub(crate) fn generated(n: usize) -> String {
    use KeyboardPolicy::*;
    const EDGE: [u32;12]=[0,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc00021,
                             0xff800024,0x7f7fffff,0x00800000,0x3f800000,0xbf800000];
    let mut seed=0xafca221du32;
    let mut rand=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
    let mut calls=[0;3];
    let mut folds=[0;3];
    for case in 0..n {
        let mut x=[0u32;10];
        x[0]=391f32.to_bits();
        x[1]=845f32.to_bits();
        if case<8*EDGE.len()*8 {
            x[(case/8)%8]=EDGE[case/64];
        } else {
            for word in &mut x[..8] {
                *word=match rand()%4 {
                    0 => EDGE[rand() as usize%EDGE.len()],
                    1 => rand(),
                    _ => ((rand()%2048) as f32).to_bits(),
                }
            }
        }
        x[8]=case as u32%4;
        x[9]=((case as u32>>2)&1) | ((cfg!(target_arch="aarch64") as u32)<<1);
        let v=loan::view(&x);
        let bars=loan::insets(&x);
        let mut recorded=Capture { engine: Recorder {
            policy:[None,Some(ResizeContent),Some(ResizeVisual),Some(Overlay)][x[8] as usize],
            sample:ViewportSample::from_viewport(v),call:0,gap:0.,pumps:0,
        }};
        let result=recorded.resize_window(v,bars,f32::from_bits(x[7]),x[9]&1!=0,17);
        let mut y=[0u32;9];
        let actual=k::ah_window_resize_window(&x,&mut y).unwrap();
        assert_eq!(actual, recorded.engine.call,"resize {case} {x:x?}");
        calls[actual as usize]+=1;
        assert_eq!(recorded.engine.pumps, (actual==2) as u32);
        if let Some(bottom)=result {
            let s=recorded.engine.sample;
            let b=s.safe_area;
            let expected=[s.width,s.height,s.font,b.top,b.right,b.bottom,b.left,bottom,recorded.engine.gap];
            for (i,f) in expected.iter().enumerate() {
                assert!(same(y[i],f.to_bits()),"resize {case} {x:x?} output {i}: {y:x?} != {expected:?}");
            }
        }
        let mut z=[x[0],x[1],(case%3!=0) as u32,(case%3==2) as u32,rand(),rand(),rand(),rand()];
        if case%5==0 { z[4..].copy_from_slice(&[0,0,1,1]); }
        if case%5==1 { z[4..].copy_from_slice(&[1,1,1,1]); }
        recorded.engine.sample=ViewportSample::from_viewport(v);
        recorded.set_viewport_fold(z[2]!=0,z[3]!=0,z[4],z[5],z[6],z[7]);
        let want=fold_words(recorded.engine.sample.fold);
        let mut got=[0;25];
        assert!(k::ah_window_set_viewport_fold(&z,&mut got).unwrap());
        folds[case%3]+=1;
        for (i,&word) in want.iter().enumerate() {
            let equal=if i<4 || i==8 {word==got[i]} else {same(word,got[i])};
            assert!(equal,"fold {case} {z:x?} output {i}: {got:x?} != {want:x?}");
        }
        let mut flags=[0;5];
        let native=case%2==0;
        let len=if case%3==0 {0} else {rand() as u64+1};
        let kept=rand() as u64;
        let saved=rand() as u64;
        let chosen=k::ah_window_borrow(&mut flags,&x[3..7],native,len,kept,saved).unwrap();
        assert_eq!(chosen,(len==0) as u32,"route {case}");
        assert_eq!(flags[1]!=0,native && bars!=SafeAreaInsets::default(),"insets {case} {x:x?}");
        assert_eq!([flags[0],flags[2],flags[3],flags[4]],[len,kept,saved,47]);
    }
    assert_eq!(calls.iter().sum::<usize>(),n);
    assert_eq!(folds.iter().sum::<usize>(),n);
    format!("resize {n} {} {} {}\nfold {n} {} {} {}\nborrow {n}\n",
            calls[0],calls[1],calls[2],folds[0],folds[1],folds[2])
}
