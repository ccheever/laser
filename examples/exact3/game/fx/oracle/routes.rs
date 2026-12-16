// Compiled twice from the same source, with the original and the K adapter.
// Setup happens before arm(), so a call in a constructor cannot vouch for
// the method under test. Each list names the answers that must matter.
use exact_game_core::{math::Pose, Entity, Owner};
use fx::definition::*;
use fx::*;

pub fn answer(which: &str) -> String {
    macro_rules! probe {
        ($entry:ident, [$($name:ident),+], $expr:expr $(,)?) => {
            if which == stringify!($entry) {
                arm();
                return format!("{:?}", $expr);
            }
        };
    }

    probe!(fx_sub, [fx_sub], fx_sub(3, 5));
    probe!(fx_mul, [fx_mul], fx_mul(7, 13));
    probe!(fx_mix, [fx_mix], fx_mix(19));
    probe!(fx_draw, [fx_draw], fx_draw(13, 3, 7, 1));
    probe!(fx_fraction, [fx_fraction], fx_fraction(12123).to_bits());
    probe!(fx_admit, [fx_admit], fx_admit(12, 42));
    probe!(fx_div, [fx_div], fx_div(9, 3, 1, 21, false));
    probe!(fx_offset, [fx_offset], fx_offset(3, 2, 1));
    probe!(
        fx_slot,
        [fx_slot],
        fx_slot(9, 0, 1, 1, 0, 0, 0, 0, false, 2, 7, false, true)
    );
    probe!(fx_a, [fx_a], fx_a(0.25, 1.).to_bits());
    probe!(fx_b, [fx_b], fx_b(0.25, 1.).to_bits());
    probe!(
        fx_motion,
        [fx_motion],
        fx_motion(3., 4., 5., 0.25, 1.).to_bits()
    );
    probe!(
        fx_velocity,
        [fx_velocity],
        fx_velocity(3., 4., 0.25, 1.).to_bits()
    );
    probe!(fx_life, [fx_life], fx_life(30., 0.5, 23).to_bits());
    probe!(
        fx_origin,
        [fx_origin],
        fx_origin(1, 1, 3, 1., 2., 3., 0.5, 0.3, 0.2).to_bits()
    );
    probe!(
        fx_direction,
        [fx_direction],
        fx_direction(1, 3, 0.5, 0.1, 0.9).to_bits()
    );
    probe!(fx_frame, [fx_frame], fx_frame(4, 3, 0.5));
    probe!(
        fx_initial,
        [fx_initial],
        fx_initial(3, 4, 5, 0, 3, 0.5, 1., 2.).to_bits()
    );
    probe!(
        fx_place,
        [fx_place],
        fx_place(3, 4, 5, 0, 3, 1, 1., 2., 3., 1., 0.5, 2., 0.25, 1.).to_bits()
    );
    probe!(fx_tint_channel, [fx_tint_channel], fx_tint_channel(1, 22));
    probe!(fx_tint, [fx_tint], fx_tint(0xff00ff, 0xffff1234));
    probe!(
        compact,
        [fx_compact],
        text::compact::<32>("dimensions  + +", true)
    );
    probe!(text, [fx_text], text::text(&(*b"hello", 4)));

    let owner = Owner::Entity(Entity {
        index: 0,
        generation: 0,
    });
    let emit = Emit::burst(Id(1)).since(Tick(1));
    let g = emit.now;
    probe!(density_word, [fx_density], g.density_word());
    probe!(seed_word, [fx_seed], g.seed_word(&owner));
    probe!(generation_payload, [fx_look], g.payload(&owner, None));
    probe!(stream, [fx_emit], Emit::stream(Id(5)));
    probe!(burst, [fx_emit], Emit::burst(Id(5)));
    probe!(at, [fx_generation_edit], emit.at(Tick(2)));
    probe!(since, [fx_generation_edit], emit.since(Tick(5)));
    probe!(until, [fx_generation_edit], emit.until(Tick(7)));
    probe!(seed, [fx_generation_edit], emit.seed(123));
    probe!(earlier, [fx_earlier], emit.earlier(Emit::stream(Id(2))));
    probe!(phase, [fx_generation_edit], emit.phase(33));
    probe!(density, [fx_generation_edit], emit.density(0.5));
    probe!(extent, [fx_generation_edit], emit.extent(0.25));
    probe!(scale, [fx_generation_edit], emit.scale(2.));
    probe!(tint, [fx_generation_edit], emit.tint([1, 2, 3, 4]));
    probe!(layer, [fx_generation_edit], emit.layer(-7));
    probe!(key, [fx_generation_edit], emit.key(13));
    probe!(order_y, [fx_generation_edit], emit.order_y());
    probe!(of, [fx_trail_of], Trail::of(Id(5)));
    let t = Trail::of(Id(5));
    probe!(trail_payload, [fx_trail], t.payload());

    let mut candidates = [3, 0, 1].map(|index| Candidate {
        owner: Owner::Entity(Entity {
            index,
            generation: 9,
        }),
        part: 0,
        slots: index + 1,
        rings: 1,
    });
    probe!(admit, [fx_admission], {
        let mask = admit(&mut candidates, 3, 2);
        (mask, candidates.map(|r| r.slots))
    });
    probe!(default, [fx_depth], Build::default().restore_depth);
    const ROW: Named = Named::new(
        "one",
        Effect::burst(1).frames(&[Frame::Cell(1)]).definition(),
    );
    static CHECKED: Constants<1> = match Constants::new([ROW], 60) {
        Ok(v) => v,
        Err(_) => panic!(),
    };
    let style = TrailEffect::points(3);
    let inputs = [Named::new("trail", style.definition()), ROW];
    let slice = inputs.as_slice();
    let describe = |t: Table| t.rows().iter().map(|(_, c)| c.longest).collect::<Vec<_>>();
    probe!(
        build,
        [append_row],
        describe(Table::build(slice, 60, 2).unwrap())
    );
    // Borrowed views are observed across the operation that fills them.
    probe!(rows, [append_row], {
        let t = Table::build(slice, 60, 2).unwrap();
        t.rows().iter().map(|(_, c)| c.longest).collect::<Vec<_>>()
    });
    let build = Build::default();
    probe!(
        build_with,
        [append_row],
        describe(Table::build_with(slice, 60, 2, build).unwrap())
    );
    probe!(
        valid,
        [fx_run_valid, fx_validate_frames],
        Table::build(slice, 60, 2).is_ok()
    );
    probe!(slice_regions, [fx_regions], slice.regions());
    probe!(array_regions, [fx_regions], (&inputs).regions());
    probe!(constant_regions, [fx_regions], (&CHECKED).regions());
    probe!(
        slice_compile,
        [append_row],
        describe(slice.compile(60, 2).unwrap().into_parts().0)
    );
    probe!(
        array_compile,
        [append_row],
        describe((&inputs).compile(60, 2).unwrap().into_parts().0)
    );
    probe!(
        constant_compile,
        [append_row],
        describe((&CHECKED).compile(60, 2).unwrap().into_parts().0)
    );
    let prepared = slice.compile(60, 2).unwrap();
    probe!(into_parts, [publish], prepared.into_parts().1);
    let table = prepared.into_parts().0;
    probe!(effect, [lookup], table.effect(Id(1)).map(|c| c.longest));
    probe!(trail, [lookup], table.trail(Id(0)).map(|t| t.points));
    probe!(
        table_ring,
        [lookup, create_history],
        table.ring(Id(1)).unwrap().capacity()
    );
    probe!(
        table_trail_points,
        [lookup, create_history],
        table.trail_points(Id(0)).unwrap().payload()
    );
    probe!(
        generation_deadline,
        [generation_deadline],
        g.deadline(&table)
    );
    probe!(pack_regions, [frame_runs, fx_request, fx_complete], {
        let mut packets = vec![[0; 48]; 8];
        table.pack_regions(&mut packets, |_| [12; 48]);
        packets
    });
    let c = table.effect(Id(1)).unwrap();
    probe!(reach, [fx_reach], c.reach(1.).map(f32::to_bits));
    probe!(compiled_payload, [fx_payload], c.payload());
    let pose = Pose::IDENTITY;
    let report = Particles {
        effect: c,
        look: &g,
        owner: &owner,
        pose,
        ring: None,
        dimensions: 3,
    };
    probe!(
        particle_at,
        [fx_particle],
        report.at(
            0,
            Time {
                tick: Tick(2),
                phase: 1
            }
        )
    );
    probe!(ring_new, [create_history], Ring::new(4).capacity());
    probe!(
        ring_with_depth,
        [fx_words, create_history],
        Ring::with_depth(4, 2).capacity()
    );
    let mut ring = Ring::with_depth(4, 2);
    probe!(
        capacity,
        [create_history],
        Ring::with_depth(7, 3).capacity()
    );
    probe!(ring_base, [change], {
        ring.sample(Tick(7), Tick(0), pose, 13, true);
        ring.base().copied()
    });
    probe!(ring_earliest_restore, [change], {
        ring.sample(Tick(7), Tick(0), pose, 13, true);
        ring.earliest_restore()
    });
    probe!(writes, [change], {
        ring.sample(Tick(7), Tick(0), pose, 13, true);
        ring.writes()
    });
    probe!(visits, [change], {
        ring.sample(Tick(7), Tick(0), pose, 13, true);
        ring.visits()
    });
    probe!(markers, [change], {
        ring.sample(Tick(7), Tick(0), pose, 13, true);
        ring.markers()
    });
    probe!(ring_sample, [change, fx_at], {
        ring.sample(Tick(1), Tick(0), pose, 123, false);
        ring.entry(Tick(1)).copied()
    });
    ring.sample(Tick(1), Tick(0), pose, 123, false);
    probe!(sample_density, [change], {
        ring.sample_density(Tick(2), 456);
        ring.entry(Tick(2)).copied()
    });
    probe!(ring_restore, [change], ring.restore(Some(Tick(1))));
    probe!(birth, [fx_query], ring.birth(Tick(2), 0, pose, 17));
    probe!(entry, [fx_entry], ring.entry(Tick(1)).copied());
    let entry = *ring.entry(Tick(1)).unwrap();
    probe!(entry_payload, [fx_entry_payload], entry.payload());
    probe!(ring_payload, [fx_records, fx_pack], ring.payload());
    probe!(ring_clone, [copy_history], ring.clone().payload());
    probe!(reset_work, [change], {
        ring.reset_work();
        ring.writes()
    });
    probe!(
        trail_new,
        [create_history],
        TrailPoints::new(style).payload()
    );
    probe!(
        trail_with_depth,
        [fx_trail_life, fx_trail_valid, create_history],
        {
            let mut h = TrailPoints::with_depth(style, 2);
            h.sample(Tick(3), pose, true);
            h.deadline()
        }
    );
    let mut trail = TrailPoints::with_depth(style, 2);
    probe!(trail_base, [change], {
        trail.sample(Tick(7), pose, true);
        trail.base().copied()
    });
    probe!(trail_earliest_restore, [change], {
        trail.sample(Tick(7), pose, true);
        trail.earliest_restore()
    });
    probe!(points, [fx_visible], {
        trail.sample(Tick(7), pose, true);
        trail.points().copied().collect::<Vec<_>>()
    });
    probe!(trail_sample, [change, fx_visible], {
        trail.sample(Tick(4), pose, true);
        trail.points().copied().collect::<Vec<_>>()
    });
    trail.sample(Tick(4), pose, true);
    probe!(trail_restore, [change], trail.restore(Some(Tick(4))));
    probe!(trail_points_payload, [fx_records, fx_pack], trail.payload());
    probe!(trail_clone, [copy_history], trail.clone().payload());
    probe!(
        trail_deadline,
        [fx_deadline_valid, fx_last_tick],
        trail.deadline()
    );
    panic!("unknown entry {which}")
}
