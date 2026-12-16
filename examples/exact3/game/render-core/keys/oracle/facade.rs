// A hostless positive client for the diagnostic query and snippet paths.
// Run unchanged against both shipping Rust and the joined renderer.
use exact_game_core::Data;
use exact_game_render_core::*;

struct Probe(&'static str);
impl Producer for Probe {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name(self.0);
        r.shader("@vertex fn v() -> @builtin(position) vec4f { return vec4f(0.0); } @fragment fn f() -> @location(0) vec4f { return vec4f(1.0); }");
        r.pipeline(Pipeline::new(Role::Color, "v", &[]).procedural().fragment("f"));
    }
    fn sync(&mut self, _: &Changes<'_>, _: &mut Records<'_>) {}
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

#[derive(Clone, Copy, Data)]
struct Params { value: f32 }

fn main() {
    let mut renderer = Renderer::new(Default::default(), 1, 1);
    renderer.add(Probe("first"));
    renderer.add(Probe("second"));
    let source = &renderer.shaders()[1].text;
    assert_eq!(renderer.shader_origin("unknown"), None);
    let origin = renderer.shader_origin(source).unwrap();
    assert_eq!(origin.0, "first");
    println!("{origin:?}");
    let unrecorded = renderer.prepare_shader_keys(ShaderKeys::default()).err().unwrap();
    assert!(unrecorded.contains("without its selection recorded"));
    println!("{unrecorded}");
    let mut declared = Renderer::new(Default::default(), 1, 1);
    declared.record_selections().unwrap();
    declared.add(Probe("undeclared"));
    let missing = declared.prepare_shader_keys(ShaderKeys::default()).err().unwrap();
    assert!(missing.contains("no recorded selection"));
    println!("{missing}");
    let snippet = ShaderSnippet::new::<Params>("probe", "fn effect(){}", &[
        SnippetField { name: "value", blend: FieldBlend::Blend },
    ]);
    let assembled = snippet.assemble("test");
    let bytes = snippet.pack::<2>(&[[1.0; 4]], &[[3.0; 4]]);
    let value = snippet.blend::<2>(&bytes, 0.25)[0].value;
    println!("{assembled:?} {bytes:?} {value:?}");
}
