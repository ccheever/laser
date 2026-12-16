#[derive(Clone, Copy, PartialEq)]
enum Stages {
    Vertex,
    Fragment,
}
struct Entry {
    stage: Stages,
    name: String,
}
struct Reflection {
    entries: Vec<Entry>,
}
struct Variant {
    held: bool,
    reflection: Reflection,
}
struct Stage<'a> {
    entry: &'a Entry,
}
impl Variant {
    fn stage(&self, _: &[u8], _: Stages) -> Option<Stage<'_>> {
        self.held.then(|| Stage {
            entry: &self.reflection.entries[0],
        })
    }
}
enum BindingResource {
    Buffer(u32, u32, u64),
    Other,
}
struct Binding {
    binding: u32,
    resource: BindingResource,
}

fn preflight_cases() {
    for vertex in [false, true] {
        let kind = if vertex {
            Stages::Vertex
        } else {
            Stages::Fragment
        };
        for (held, reflected) in [(true, true), (false, true), (false, false)] {
            let name = if reflected { "main" } else { "other" };
            let variant = Variant {
                held,
                reflection: Reflection {
                    entries: vec![Entry {
                        stage: kind,
                        name: name.into(),
                    }],
                },
            };
            let code = match stage_case(&variant, kind) {
                Ok(_) => 0,
                Err(s)
                    if s == "baked shader vertex entry; fix: choose a reflected vertex entry" =>
                {
                    1
                }
                Err(s)
                    if s == "Metal variant holds no vertex entry `main`: its vertex layouts do not supply every location it reads; fix: supply each input location" =>
                {
                    2
                }
                Err(s)
                    if s == "baked shader fragment entry; fix: choose a reflected fragment entry" =>
                {
                    3
                }
                Err(s) => panic!("{s}"),
            };
            let queried = !held && reflected;
            println!("gm_stage(held: {held}, vertex: {vertex}, reflected: {queried})=={code}");
        }
    }
    for (minimum, size) in [
        (0, 0),
        (1, 0),
        (1, 2),
        (u64::MAX, u64::MAX),
        (u64::MAX, u64::MAX - 1),
    ] {
        for binding in [0, u32::MAX] {
            for actual in [0, u32::MAX] {
                for buffer in [false, true] {
                    let loan = if buffer {
                        BindingResource::Buffer(0, 0, size)
                    } else {
                        BindingResource::Other
                    };
                    let entries = [Binding {
                        binding: actual,
                        resource: loan,
                    }];
                    let result = sufficient(&entries, binding, minimum);
                    assert_eq!(result, compute_sufficient(&entries, binding, minimum));
                    println!(
                        "gm_minimum(binding: {binding}, actual: {actual}, minimum: {minimum}, size: {size}, buffer: {buffer})=={result}"
                    );
                }
            }
        }
    }
}
