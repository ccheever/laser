use exact_game_core::*;
use exact_game_post::{self as post, *};
use exact_game_render_core::Renderer;
use exact_gpu_device::{Handle, PresentTarget};
use std::io::{self, Write};

#[derive(Clone, Copy, PartialEq, Debug, Default, Data)]
struct Mode(u32);
components! {resources:[Mode],}

struct Scene;
impl Game for Scene {
    type Args = Mode;
    fn registration() -> Registration {
        Registration::new().list(list()).list(post::list()).list(grade_list()).list(ao_list())
            .list(bloom_list()).list(outline_list()).list(contact_shadows_list())
            .list(tone_map_list()).list(scene_scale_list())
    }
    fn setup(w: &mut World, mode: &Mode) { w.insert_resource(*mode); }
    fn tick(_: &mut World, _: &Input, _: &Mode) {}
    fn view(w: &Read, view: &mut ViewTick) {
        view.camera(Camera::new(math::Pose::IDENTITY, Lens::orthographic(2.0)));
        match w.resource::<Mode>().0 {
            0 => (),
            1 => view.post(Grade::default()),
            2 => view.post(Outline::default()),
            3 => LookPreset::night(-9.5).contact_shadows(Default::default()).apply(view),
            4 => LookPreset::twilight(-12.6).apply_builtins(view),
            5 => view.post(Bloom::default()),
            6 => view.post(Grade::exposed(1.5)),
            percent => scene_scale(view, (percent-10) as u8),
        }
    }
}

fn packet(bytes:&[u8]) {
    let mut output=io::stdout().lock();
    output.write_all(&u32::try_from(bytes.len()).expect("frame length").to_le_bytes()).unwrap();
    output.write_all(bytes).unwrap();
}

fn main(){
    for (lit,scale) in [(false,false),(true,false),(false,true)] {
        let mut renderer=Renderer::new(Default::default(),1,1);
        if scale {renderer.add(ScaledScene::default());}
        else {renderer.add(Post::builtins().lit().effect::<Bloom>().effect::<AmbientOcclusion>()
                           .effect::<ContactShadows>().effect::<AgX>().effect::<AerialPerspective>());}
        for shader in renderer.shaders(){packet(shader.text.as_bytes());}
        let mut sim=Sim::new::<Scene>(Mode(0),1,Identity::default()).unwrap();
        for (id,size) in [(0,32.),(1,1.),(0,96.)] {
            let mut v=View::new(ViewId(id),Size{width:size,height:size},1.);
            if lit {v=v.lit();}
            let modes:&[u32]=if scale {&[110,60,60,90,11,110]} else {&[0,1,2,1,6,6,3,4,5,0]};
            for &mode in modes {
                sim.edit(|w|w.insert_resource(Mode(mode)));
                renderer.advance(&mut sim,&mut [&mut v],0,&Settings::default());
                for phase in [0.,0.5,1.] {
                    let frame=renderer.frame(&sim,&v,phase,PresentTarget::SharedTexture(Handle::new(0,1)));
                    packet(&exact_gpu_device::encode(&frame));
                }
            }
            renderer.forget(ViewId(id));
        }
    }
}
