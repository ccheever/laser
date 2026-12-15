from overlay import body, replace, root
from transaction import span

def install():
    f='selection.rs'
    replace('windows.rs','fn read(a:', 'pub(crate) fn read(a:')
    replace(f,'use rigid::{Endpoint, Feature,','use rigid::{Feature,')
    replace(f,'use exact_game_core::math::Vec3;', '''fn side(s:Sided)->u32{match s {Sided::Solid=>0,Sided::Front=>1,Sided::OneWay=>2}}''')
    span(f,'const SIDES:', 'fn tile(', '')
    body(f,'fn tile(', (root/'adapter/tile.rs').read_text())
    replace(f,'if forward { v } else { (v + 2) % 3 }','k::ps_fan(forward,true,v.into()).unwrap() as u8')
    replace(f,'(across.edge + if forward { 1 } else { 2 }) % 3','k::ps_fan(forward,false,across.edge.into()).unwrap() as u8')
    span(f,'let Some(across) = here.across','here = r','''let link=here.across(facet,edge);
            let action=k::ps_fan_action(link.is_some(),link.as_ref().is_some_and(|a|a.part==part),link.as_ref().is_some_and(|a|a.piece==piece)).unwrap();
            if action==0 {break;}
            let across=link.unwrap();
            points.push(across.ghost);
            if action==1{return Ok(points);}
            ''')
    body(f,'pub fn group(','''    let keys:Vec<_>=faces.iter().flat_map(|f|f.patch.words()).collect();
    let i=k::ps_group(&keys,&patch.words()).unwrap() as usize;
    if faces.get(i).is_none_or(|f|f.patch!=patch){
        faces.insert(i,Faces{platform:false,patch,segments:Vec::new(),triangles:Vec::new()});
    }
    &mut faces[i]''')
    replace(f,'let mut window = match','let window = match')
    span(f,'// At a coarse root','Ok(Some(window))','''let mut dst=[0;6];
        let extent=s.receipt.extent().map(windows::bounds);
        if !k::ps_query_window(&windows::motion(s.motion,false),&windows::bounds(window),
            extent.as_ref().map_or(&[][..],|a|a.as_slice()),&mut dst).unwrap(){return Ok(None);}
        let window=windows::read(&dst);
        ''')
    span(f,'match g.sided() {','for s in g.outline()', '''match k::ps_material(R::TILES,R::HEIGHTS,PLANAR,matches!(self.motion,SourceMotion::Jump{..}),
                    (0..6).any(|f|g.patch(0,f).is_some()),side(g.sided())).unwrap(){
                    1=>add(MaterialShape::Box(g.bounds()),None),
                    2=>{
                        ''')
    span(f,'Sided::OneWay if R::TILES =>','for i in 0..g.pieces() {','''3=>{
                        for t in 0..2{
                            let mut pick=[0;18];
                            k::ps_tile(3,t,&mut pick).unwrap();
                            add(MaterialShape::Facet(std::array::from_fn(|i|g.vertex(0,pick[6*i] as u8).unwrap())),Some(g.clone()));
                        }
                    }
                    0=>{}
                    _=>{
                        ''')
    span(f,'if R::TILES\n                    && (solid_volumes','if let Err(e) = closed','''let action=k::ps_query(R::TILES,solid_volumes,matches!(s.motion,SourceMotion::Jump{..}),g.sided()==Sided::Solid,
                    (0..g.pieces()).any(|i|(0..6).any(|f|g.patch(i,f).is_some()))).unwrap();
                if action&1!=0{
                    ''')
    span(f,'if solid_volumes {','match scratch.add(1, 512)','''}
                if action&2!=0 {
                    ''')
    replace(f,'if R::TILES && PLANAR {','let surface=k::ps_surface(R::TILES,R::HEIGHTS,PLANAR,g.sided()==Sided::Front).unwrap();\n            if surface==1 {')
    replace(f,'} else if R::HEIGHTS && (!R::TILES || g.sided() == Sided::Front) {','} else if surface==2 {')
    replace(f,'} else if R::TILES {','} else if surface==3 {')
    replace(f,'if refused.is_some() || !window.intersects(&g.bounds()) {','if !k::ps_visit(refused.is_some(),&windows::bounds(window),&windows::bounds(g.bounds())).unwrap() {')
    replace(f,'if g.pieces() != 2 {','if k::ps_facet(g.pieces().into(),0).unwrap()==0 {')
    span(f,'let v = (i % 3) as u8;', '*f = g.feature(piece, feature)', '''let tag=k::ps_facet(g.pieces().into(),i as u32).unwrap();
        let feature=match tag{1..=3=>Feature::Vertex((tag-1) as u8),8..=10=>Feature::Edge((tag-8) as u8),_=>unreachable!()};
        ''')
    replace(f,'face.platform |= g.sided() == Sided::OneWay;', 'face.platform=k::ps_face_platform(face.platform,side(g.sided())).unwrap();')
    replace(f,'let borrowed = listed.len() as u64 * 512;', 'let borrowed=listed.len() as u64;')
    replace(f,'scratch.used -= borrowed;', 'scratch.used=k::ps_release(scratch.used,borrowed).unwrap();')
