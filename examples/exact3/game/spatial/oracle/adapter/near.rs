// A Front holds the generated state plus two reusable loans. The view
// supplies the index borrows and forwards the user's callbacks.
use crate::{Seed,index::Key,members::Members,query::{Nearest,View,Scratch},
    search::Held,shape::{grid,span,wide,wide3,triple}};
use game_k::shape as k;
#[derive(Default,Clone)]
pub(crate) struct Front{f:k::SpaceFront,words:Vec<u64>,heap:Vec<u64>}
impl Front{
    fn answers(&self)->impl Iterator<Item=(u64,u32)>+'_{
        self.words.chunks_exact(2).take(self.f.used as usize).map(|p|(p[0],p[1] as u32))
    }
    pub fn chosen(&mut self,mut each:impl FnMut(f64,u32)){
        for (d,i) in self.answers(){each(f64::from_bits(d),i);}
        self.f.used=0;
    }
    pub fn candidates(&self,mut each:impl FnMut(u32)){
        for (d,i) in self.answers(){if k::game_space_candidate(&self.f,d).unwrap(){each(i);}}
    }
}
impl View<'_>{
    fn offer_run(&self,key:Key,front:&mut Front,q:&Nearest,cell:&Members,select:bool,walked:u8){
        let mut exact=0;
        let cut=!self.index.seeded(Seed::CollectThenCut);
        let ties=self.index.seeded(Seed::TiesByArrival);
        let by_near=self.index.seeded(Seed::NearByNear);
        let force=self.index.seeded(Seed::ExactEach);
        let narrow=self.narrow();
        self.walk(cell,&q.filter,|items|for v in items{
            let d=k::game_space_offer(&front.f,triple(v.min),triple(v.max),select,narrow,force,v.sides,walked).unwrap();
            exact+=u64::from(d.exact);
            if !d.admit || !self.kept(v,&q.filter){continue;}
            let spread=v.spread();
            if spread && !select{
                let (a,b)=self.index.entry(v.index).expect("an entry").span.expect("a spread box is in cells");
                if !k::game_space_first_copy(&front.f,grid(key),grid(a),grid(b)).unwrap(){continue;}
            }
            loop{
                let next=k::game_space_front_take(&front.f,v.index,&d,spread,select,cut,ties,by_near,&mut front.words,&mut front.heap).unwrap();
                match next.status{
                    0=>{front.f=next;break;}
                    1=>front.words.extend([0,0]),
                    2=>front.heap.push(0),
                    _=>panic!("invalid search front"),
                }
            }
        });
        self.index.count(|w|{
            if select {w.selected=w.selected.max(u64::from(front.f.used));}
            w.exact+=exact;
        });
    }
    fn offer_cell(&self,key:&Key,front:&mut Front,q:&Nearest,(cell,layers):Held,select:bool){
        if !self.names(layers,&q.filter){return;}
        let all=self.index.seeded(Seed::Unpruned)||self.index.seeded(Seed::QueryScansAll);
        let mask=if select{k::game_space_front_visit(&front.f,grid(*key),self.index.size,all,self.index.seeded(Seed::SkipUnread)).unwrap()}else{0};
        if mask==256 {return self.index.count(|w|w.pruned+=1);}
        self.offer_run(*key,front,q,cell,select,mask as u8);
    }
    pub(crate) fn search(&self,requests:&[Nearest],s:&mut Scratch,select:bool){
        let (fallback,stored,homes)=(&mut s.fallback,&mut s.fronts,&mut s.homes);
        if stored.len()<requests.len(){stored.resize_with(requests.len(),Front::default);}
        let fronts=&mut stored[..requests.len()];
        homes.clear();
        for (i,(front,r)) in fronts.iter_mut().zip(requests).enumerate(){
            self.point("the point a nearest query asks about",r.point);
            let max=self.greatest("a nearest query's greatest distance",r.max);
            front.f=k::game_space_front(&wide3(wide(r.point)),self.index.size,max,r.k as u64,self.occupied.is_some()).unwrap();
            let c=front.f.c;
            if front.f.open{homes.push([c.x as u32,c.y as u32,c.z as u32,u32::try_from(i).expect("nearest request index")]);}
        }
        if let Some(coarse)=self.coarse(){
            for (front,q) in fronts.iter_mut().zip(requests){
                if front.f.k>0{self.offer_run([0;3],front,q,coarse,select,0);}
            }
        }
        assert!(k::game_space_job_order(homes.as_flattened_mut()).unwrap());
        let home=|v:&[u32;4]|grid([v[0] as i32,v[1] as i32,v[2] as i32]);
        for group in homes.chunk_by(|a,b|k::game_space_same_key(home(a),home(b)).unwrap()){
            let (a,b)=self.occupied.expect("a grid that holds boxes");
            let bounds=k::SpaceCellSpan{lo:grid(a),hi:grid(b),ok:1};
            let c=fronts[group[0][3] as usize].f.c;
            let mut radius=k::game_space_apart(c,bounds.lo,bounds.hi).unwrap();
            let mut budget=self.occupied();
            loop{
                let plan=k::game_space_nearest_round(&bounds,c,radius,self.index.size,budget,self.index.seeded(Seed::QueryScansAll),self.index.seeded(Seed::Unbudgeted)).unwrap();
                let mut open=false;
                for &[_x,_y,_z,i] in group{
                    let f=&mut fronts[i as usize].f;
                    *f=k::game_space_open(f,&plan,radius,self.index.seeded(Seed::ClosedBound)).unwrap();
                    open|=f.open;
                    if f.last{fallback.push((i,None,(plan.skip.ok!=0).then(||span(plan.skip))));}
                }
                if !open{break;}
                budget=plan.remaining;
                self.index.count(|w|w.keys+=plan.keys);
                self.ring([c.x,c.y,c.z],radius,|key|if let Some(held)=self.held(&key){
                    for &[_x,_y,_z,i] in group{
                        let front=&mut fronts[i as usize];
                        if front.f.open{self.offer_cell(&key,front,&requests[i as usize],held,select);}
                    }
                });
                radius+=1;
            }
        }
        self.fallback(fallback,&mut |key,i,held|self.offer_cell(key,&mut fronts[i as usize],&requests[i as usize],held,select));
        fallback.clear();
        for f in fronts{
            f.f=k::game_space_finish_front(&f.f,select,!self.index.seeded(Seed::CollectThenCut),self.index.seeded(Seed::EmptyBound),&mut f.words).unwrap();
            assert_eq!(f.f.status,0,"k of them");
        }
    }
}
