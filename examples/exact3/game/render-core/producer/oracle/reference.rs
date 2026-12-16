#![allow(dead_code, unused_variables, unused_imports, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use exact_game_render_core::{Adding, Renderer};
use exact_gpu_device::Capabilities;
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for w in v {
        print!(" {}", w)
    }
    println!()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    leases();
    batches();
    declarations();
    changes();
    for i in 0..64u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let mut p = Pipeline::new(if b(0) { Role::Color } else { Role::DepthOnly }, "v", &[]);
        p.cull_back = b(1);
        p.cull_front = b(2);
        p.depth_write = b(3);
        let samples = if b(5) {
            SampleCount::Four
        } else {
            SampleCount::One
        };
        row(
            "variant",
            vec![
                i,
                samples as u32,
                variant_index((samples, b(4))) as u32,
                p.cull_mode() as u32,
                p.writes_depth(b(4)) as u32,
            ],
        );
        let pass = ScheduledPass {
            role: if b(5) {
                p.role
            } else if b(0) {
                Role::DepthOnly
            } else {
                Role::Color
            },
            post: b(0).then_some(()),
            name: "test",
        };
        let mut reg = Registrar {
            registered: Registered {
                post: b(1).then_some(()),
                passes: if b(3) {
                    vec![]
                } else if b(4) {
                    vec!["test"]
                } else {
                    vec!["other"]
                },
                pipelines: vec![p],
                selection: None,
                record: b(2),
            },
        };
        row("draws", vec![i, reg.registered.draws(&pass, b(2)) as u32]);
        let vals = &[0, 9, 0xffffffff][..(i % 4) as usize];
        reg.shader_part(i, vals);
        let mut v = vec![i];
        let words = reg.registered.selection.unwrap_or_default();
        v.push(words.len() as u32);
        v.extend(words);
        row("part", v);
    }
    for bits in [0, 1, 512, u32::MAX] {
        let mut r = Renderer::new(Capabilities(bits), 1, 88);
        let a = Adding::new(&mut r);
        row("adding", vec![bits, a.capabilities().0]);
    }
    for tick in [0, 1, 17, 1 << 32, u64::MAX] {
        for phase in [
            0.0,
            0.0001,
            0.5,
            0.99999,
            1.0,
            -1.0,
            8388608.0,
            1.5e7,
            2e7,
            f32::NAN,
        ] {
            let mut v = vec![tick as u32, (tick >> 32) as u32, phase.to_bits()];
            v.extend(
                tail(exact_game_core::Tick(tick), phase)
                    .chunks_exact(4)
                    .map(|a| u32::from_le_bytes(a.try_into().unwrap())),
            );
            row("time", v);
        }
    }
    for src in ["", "x", ">,\n}", "abc>,\n}xyz>,\n}", ">,\n", "\0>,\n}α"] {
        let mut dst = src.to_string();
        splice_time(&mut dst);
        let mut v = vec![src.len() as u32, dst.len() as u32];
        v.extend(src.bytes().chain(dst.bytes()).map(u32::from));
        row("splice", v);
    }
    for (w, h) in [(0, 4), (4, 0), (1, 1), (5, 7), (5, 8), (8, 5), (4, 4), (8, 16), (128, 32)] {
        for fmt in [
            Format::Rgba8Unorm,
            Format::Rgba8UnormSrgb,
            Format::R8Unorm,
            Format::Astc4x4Unorm,
            Format::Astc8x8Unorm,
        ] {
            let a = Array {
                binding: 0,
                name: "a",
                size: [w, h],
                layers: 2,
                format: fmt,
                levels: 5,
                length: |_| 0,
            };
            for level in [0, 1, 2, 3, 4, 5, 9, 32] {
                let ([x, y], o) = a.mip(level);
                row("mip", vec![w, h, level, fmt as u32, x, y, o as u32]);
                for layers in [0, 1] {
                    row(
                        "array",
                        vec![
                            w,
                            h,
                            layers,
                            fmt as u32,
                            level,
                            array_ok::<false>([w, h], layers, fmt, level) as u32,
                            array_ok::<true>([w, h], layers, fmt, level) as u32,
                        ],
                    );
                }
            }
        }
    }
    for (w, h, s) in [
        (0, 1, vec![4]),
        (1, 0, vec![4]),
        (1, 1, vec![]),
        (1, 1, vec![4, 4]),
        (8, 2, vec![64]),
        (8, 2, vec![64, 16, 8, 4]),
        (8, 2, vec![64, 15]),
        (1, 4, vec![16, 8, 4]),
        (u32::MAX, 2, vec![4]),
        (1 << 29, 2, vec![4]),
    ] {
        let levels = s.iter().map(|&n| vec![0; n as usize]).collect();
        let n = std::panic::catch_unwind(|| mip_ok([w, h], levels)).unwrap_or(0);
        let mut v = vec![w, h, n as u32, s.len() as u32];
        v.extend(s);
        row("texture", v);
    }
    for i in 0..64u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let (held, placed) = route(b(0).then_some(&(i % 5)), (i % 7) as usize);
        row(
            "rows",
            vec![
                i,
                held as u32,
                placed as u32,
                source(b(0), b(1), b(2), b(3), b(4), b(5)),
            ],
        );
        for clip in [0, 1, 2] {
            let draw = Draw {
                clip_id: b(1).then_some(Id { slot: 1 }),
                clip,
                sort: if b(2) { u64::MAX } else { u64::MAX - 1 },
                ordered_by_pose: b(3),
            };
            row("check", vec![i, clip, refusal(b(0), draw, b(4))]);
        }
    }
    subscriptions();
    variants();
    uploads();
    loans();
    access();
    issue();
}

// Exercise the public Adding loan repeatedly with the depth-only setup from
// displayed_tick. A renderer exposes exactly one shader per published slot.
struct Depth;
impl exact_game_render_core::Producer for Depth {
    fn register(&mut self, r: &mut exact_game_render_core::Registrar<'_>) {
        r.name("depth");
        r.pipeline(exact_game_render_core::Pipeline::new(Role::DepthOnly, "vertex", &[]));
    }
    fn sync(&mut self, _: &exact_game_render_core::Changes<'_>, _: &mut exact_game_render_core::Records<'_>) {}
    fn draw(&self, _: Role, _: &mut exact_game_render_core::Pass<'_>) {}
    fn report(&self, _: &exact_game_render_core::ViewMath, _: &mut exact_game_render_core::Reported<'_>) {}
}
fn leases() {
    for n in [0, 1, 2, 64] {
        let mut renderer = Renderer::new(Capabilities(7), 1, 88);
        let mut a = Adding::new(&mut renderer);
        for _ in 0..n { a.add(Depth); }
        row("leases", vec![n, a.capabilities().0, renderer.shaders().len() as u32]);
    }
}

fn batches() {
    let mut seed = 0x1c983baf_u32;
    for n in 0..=32 {
        let mut rows = Buckets { by: vec![], placed: vec![] };
        let mut words = vec![n];
        for j in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let route = (seed >> 24) % 9;
            words.push(route);
            push(&mut rows, (route < 8).then_some(&route), j);
        }
        words.push(rows.by.len() as u32);
        for group in rows.by {
            words.push(group.len() as u32);
            words.extend(group);
        }
        words.push(rows.placed.len() as u32);
        words.extend(rows.placed);
        row("buckets",words);
    }
}

fn declarations() {
    for i in 0..128u32 {
        let role = if i&1==0 {Role::Color} else {Role::DepthOnly};
        let mut p = Pipeline::new(role,"vertex",&[]);
        if i&2!=0 {p=p.procedural();}
        if i&4!=0 {p=p.back_to_front();}
        if i&8!=0 {p=p.lazy();}
        if i&16!=0 {p=p.linear();}
        if i&32!=0 {p=p.fragment("fragment");}
        let bias = if i&64!=0 {0x80000000} else {0x7fc00001};
        p=p.depth_bias(-1,f32::from_bits(bias)).depth_write(i&64==0);
        p=p.blend([Blend::Opaque,Blend::Alpha,Blend::Add][i as usize%3]);
        p=if i&4!=0 {p.cull_front().cull_back()} else {p.cull_back().cull_front()};
        p=p.samples(i,"shade",Sampled::Depth).samples(2,"color",Sampled::Color);
        row("descriptor", vec![i,bias,p.role as u32,p.procedural as u32,p.back_to_front as u32,
            p.lazy as u32,p.linear as u32,p.fragment.is_some() as u32,p.blend as u32,
            p.depth_write as u32,p.bias.0 as u32,p.bias.1,p.cull_back as u32,p.cull_front as u32,
            p.samples.len() as u32,p.samples[0].0,p.samples[0].2 as u32,p.samples[1].0,p.samples[1].2 as u32]);
    }
    for i in 0..64u32 {
        let mut t=StepPipelines::default();
        let mut data=vec![i];
        for id in [i%6,2,5,i%6] {
            let value=StepPipeline {color_only:i&1!=0,filter_binding:(i&2!=0).then_some(i+id)};
            t.insert(PipelineId(id),value);
            for j in 0..7 {
                let s=StepPipelines::get(Some(&t),j);
                data.extend([s.color_only as u32,s.filter_binding.is_some() as u32,s.filter_binding.unwrap_or(0)]);
            }
        }
        row("steps", data);
        let mut h=Hooks{registered:HookRow{post:None}};
        let mut data=vec![i];
        for shift in [0,2,4] {
            match (i>>shift)&3 {
                0=>h.post(),1=>h.lit(),2=>h.multi_post(),_=>h.post_steps::<false>()
            }
            data.push(h.registered.post.unwrap().id);
        }
        row("hooks",data);
    }
}

fn changes() {
    for i in 0..64u32 {
        let log = std::cell::Cell::new(0);
        let own = (i & 1 != 0).then_some(Restart::Restore(Tick(9)));
        let world = (i & 2 != 0).then_some(Restart::Restore(Tick(u64::MAX)));
        let c = Loan {
            looks: Lens { trace:&log, answer:own },
            restart: History {
                world: (i&4!=0).then_some(Lens { trace:&log, answer:world }),
                since: None
            },
            gone:i&8!=0,
        };
        let result=match c.restart() {
            None=>0,Some(Restart::AnotherHistory)=>1,
            Some(Restart::Restore(Tick(9)))=>2,Some(Restart::Restore(Tick(u64::MAX)))=>3,_=>unreachable!()
        };
        let len=[0,1,2,u32::MAX][(i>>4) as usize];
        let stride=[0,1,4,1<<32][i as usize%4];
        row("changes",vec![i,result,log.get(),len,stride as u32,(stride>>32) as u32,
            valid_payload(len,stride) as u32,valid_poses(len) as u32]);
    }
}

// Compare the hidden fields with the pinned Draw methods (including the
// actual installer presence), plus equality on the public Rust type.
fn subscriptions() {
    for bits in 0..64u32 {
        let mut d=stock_draw::Draw::new(9);
        let mut actual=exact_game_render_core::Draw::new(9);
        let mut v=vec![bits];
        for j in 0..3 {
            let tag=(bits>>(2*j))&3;
            let before=actual;
            if tag==0 {
                d=d.told_pose();
                actual=actual.told_pose();
            } else {
                let n=[0,0,u32::MAX,37][tag as usize];
                d=d.count(n);
                actual=actual.count(n);
            }
            v.extend([d.told_pose as u32,d.count.is_some() as u32,d.count.unwrap_or(0),
                d.install.is_some() as u32,(actual==before) as u32]);
        }
        row("subscriptions",v);
    }
}

fn variants() {
    for mask in 0..64u32 {
        let mut entries=Vec::new();
        for slot in 0..6 {
            if mask & (1<<slot)!=0 {
                let encoded=slot*2;
                entries.push((encoded,encoded+1));
            }
        }
        let mut data=vec![mask];
        for id in 0..13 {
            data.push(stock_variant(&entries,id).unwrap_or(u32::MAX));
        }
        let side=[0,1,2,3,4,9,1<<31,u32::MAX][mask as usize%8];
        data.extend([side,next_mip([side,1])[0]]);
        row("variants",data);
    }
}

fn uploads() {
    for i in 0..64u32 {
        let size=[if i&1==0 {0} else {8},if i&2==0 {0} else {4}];
        let mip=i&4!=0;
        let levels=if i&8==0 {1} else {3};
        let uniform=(i&8!=0).then_some((i,usize::MAX,()));
        let mut reg=PixelRegistration {registered:PixelSettings {pixel:None}};
        reg.pixel_view(size,i&16!=0,i&32!=0,uniform);
        let mut words=vec![i,size[0],size[1],levels];
        if let Some((_,c))=reg.registered.pixel {
            let (binding,n,_)=c.uniform.unwrap_or_default();
            words.extend([1,c.allow_integer_scale as u32,c.allow_snapping as u32,binding,n as u32,(n>>32) as u32]);
        } else {
            words.extend([0;6]);
        }
        let image=stock_image(i,size,levels,mip);
        words.extend([image.binding,image.size[0],image.size[1],image.levels,(image.make)() as u32]);
        let a=Array{binding:i,name:"x",size,layers:3,format:Format::Rgba8Unorm,levels,
            length:if mip {array_size::<true>()} else {array_size::<false>()}};
        words.push((a.length)(&a) as u32);
        row("uploads",words);
    }
}

fn loans() {
    let mut seed=29u32;
    for n in 0..33 {
        let mut rows=Buckets{by:vec![],placed:vec![]};
        let mut words=vec![n];
        for j in 0..n {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let id=(seed>>24)%7;
            push(&mut rows,(id<6).then_some(&id),j);
            words.extend([id,rows.by.len() as u32,rows.placed.len() as u32]);
        }
        words.push(rows.by.len() as u32);
        for group in rows.by {
            words.push(group.len() as u32);
            words.extend(group);
        }
        words.push(rows.placed.len() as u32);
        words.extend(rows.placed);
        row("loans",words);
    }
}

fn access() {
    for i in 0..64u32 {
        let generation=if i&1!=0 {u32::MAX} else {0};
        let len=if i&2!=0 {0} else {8};
        let lease=(generation^(i>>2&1),len^(i>>3&1));
        let counts=std::collections::BTreeMap::from([(0,i),(1,i*5),(3,i*13)]);
        let status=if i&32!=0 {0} else if i&16!=0 {1} else if i&8!=0 {2} else {0};
        row("access",vec![i,generation,len,lease.0,lease.1,live(lease,Lease{generation,len}) as u32,
            user_total(&counts),status]);
    }
}

fn issue() {
    for i in 0..32u32 {
        let indices=(i%2!=0).then(||vec![0;3*(i as usize+1)]);
        let (n,GeometryId(at,owner,epoch))=issued(i as usize+1,i+7,indices,17+i,(1u64<<40)+i as u64);
        row("issue",vec![i,n,at,owner,epoch as u32,(epoch>>32) as u32]);
    }
}
