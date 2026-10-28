//! Eight queries × 32 keys: SIMD-matrix QK/PV with an ordered online state.
//! The template owns its scratch for its lifetime; all barriers are unconditional.
use crate::lowered::*;
use crate::prefill_ir::PrefillInstruction as A;
use crate::{Access, ElementType as E, ThreadgroupProgram};
use std::fmt::Write;
pub(crate) const SCRATCH: [(&str, ScalarType, usize); 6] = [
    ("pfq", ScalarType::U16, 512),
    ("pfk", ScalarType::U16, 2048),
    ("pfp", ScalarType::U16, 256),
    ("pfs", ScalarType::F32, 256),
    ("pfo", ScalarType::F32, 512),
    ("pfml", ScalarType::F32, 24),
];
pub(crate) fn lower() -> ThreadgroupProgram {
    let pid = |a| Expression::Builtin(Builtin::ProgramId(a));
    let mul = |a: Expression, n| a.index(IndexOp::Mul, Expression::int(n));
    let qo = mul(pid(0), 8 * 2048).index(IndexOp::Add, mul(pid(1), 64));
    let buffers = [
        ("q", E::F32, [512, 2048], Access::Read),
        ("kc", E::F16, [4096, 64], Access::Read),
        ("vc", E::F16, [4096, 64], Access::Read),
        ("attn", E::F32, [512, 2048], Access::Write),
    ]
    .into_iter()
    .map(|(name, element, shape, access)| DeviceBuffer {
        name: name.into(),
        binding: name.into(),
        element,
        shape,
        access,
        output_tile: if access == Access::Write {
            Some([8, 64])
        } else {
            None
        },
    })
    .collect();
    ThreadgroupProgram {
        entry: "attend_prefill".into(),
        grid: [64, 32],
        options: LoweringOptions {
            threads_per_threadgroup: 32,
            matmul: MatmulLowering::Simdgroup,
        },
        device_buffers: buffers,
        threadgroup_buffers: SCRATCH
            .into_iter()
            .map(|(name, element, len)| ThreadgroupBuffer {
                name: name.into(),
                element,
                len,
            })
            .collect(),
        body: vec![
            A::Flash {
                query: "q".into(),
                keys: "kc".into(),
                values: "vc".into(),
                output: "attn".into(),
                query_offset: qo.clone(),
                cache_offset: mul(pid(1).index(IndexOp::Div, Expression::int(4)), 512 * 64),
                output_offset: qo,
                token_start: mul(pid(0), 8),
                scratch: SCRATCH.map(|(n, _, _)| n.into()),
                zero: Expression::Int(0),
            }
            .instruction(),
        ],
    }
}
pub(crate) fn print(out: &mut String, a: &A) {
    let A::Flash {
        query,
        keys,
        values,
        output,
        query_offset,
        cache_offset,
        output_offset,
        token_start,
        scratch,
        ..
    } = a
    else {
        unreachable!()
    };
    let [q, k, p, s, o, ml] = scratch;
    let e = crate::msl::expression;
    let (qo, co, oo, ts) = (
        e(query_offset),
        e(cache_offset),
        e(output_offset),
        e(token_start),
    );
    writeln!(
        out,
        "{{long tile_fa_q={qo},tile_fa_cache={co},tile_fa_out={oo};uint tile_fa_first={ts};"
    )
    .unwrap();
    writeln!(out,"for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32){{{q}[tile_fa_i]=as_type<ushort>(half({query}[tile_fa_q+(tile_fa_i/64)*2048+tile_fa_i%64]));{o}[tile_fa_i]=0.0f;}}if(tile_tid<8){{{ml}[tile_tid]=-INFINITY;{ml}[8+tile_tid]=0;}}threadgroup_barrier(mem_flags::mem_threadgroup);").unwrap();
    writeln!(
        out,
        "for(uint tile_fa_b=0;tile_fa_b<=tile_fa_first+7;tile_fa_b+=32){{"
    )
    .unwrap();
    writeln!(out,"for(uint tile_fa_i=tile_tid;tile_fa_i<2048;tile_fa_i+=32){k}[tile_fa_i]={keys}[tile_fa_cache+(tile_fa_b+tile_fa_i%32)*64+tile_fa_i/32];threadgroup_barrier(mem_flags::mem_threadgroup);").unwrap();
    writeln!(out,"for(uint tile_fa_j=0;tile_fa_j<4;tile_fa_j++){{simdgroup_float8x8 tile_fa_score=make_filled_simdgroup_matrix<float,8>(0.0f);for(uint tile_fa_d=0;tile_fa_d<8;tile_fa_d++){{simdgroup_half8x8 tile_fa_qa,tile_fa_kb;simdgroup_load(tile_fa_qa,(threadgroup half*){q}+tile_fa_d*8,64);simdgroup_load(tile_fa_kb,(threadgroup half*){k}+tile_fa_d*8*32+tile_fa_j*8,32);simdgroup_multiply_accumulate(tile_fa_score,tile_fa_qa,tile_fa_kb,tile_fa_score);}}simdgroup_store(tile_fa_score,{s}+tile_fa_j*8,32);}}threadgroup_barrier(mem_flags::mem_threadgroup);").unwrap();
    writeln!(out,"if(tile_tid<8){{float tile_fa_max=-INFINITY;for(uint tile_fa_j=0;tile_fa_j<32;tile_fa_j++){{float tile_fa_v=tile_fa_b+tile_fa_j<=tile_fa_first+tile_tid?{s}[tile_tid*32+tile_fa_j]*.125f:-INFINITY;{s}[tile_tid*32+tile_fa_j]=tile_fa_v;tile_fa_max=max(tile_fa_max,tile_fa_v);}}float tile_fa_next=max({ml}[tile_tid],tile_fa_max);float tile_fa_alpha=exp({ml}[tile_tid]-tile_fa_next),tile_fa_sum=0;for(uint tile_fa_j=0;tile_fa_j<32;tile_fa_j++){{float tile_fa_prob=exp({s}[tile_tid*32+tile_fa_j]-tile_fa_next);tile_fa_sum+=tile_fa_prob;{p}[tile_tid*32+tile_fa_j]=as_type<ushort>(half(tile_fa_prob));}}{ml}[tile_tid]=tile_fa_next;{ml}[8+tile_tid]={ml}[8+tile_tid]*tile_fa_alpha+tile_fa_sum;{ml}[16+tile_tid]=tile_fa_alpha;}}threadgroup_barrier(mem_flags::mem_threadgroup);").unwrap();
    writeln!(out,"for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32){o}[tile_fa_i]*={ml}[16+tile_fa_i/64];threadgroup_barrier(mem_flags::mem_threadgroup);").unwrap();
    writeln!(out,"for(uint tile_fa_d=0;tile_fa_d<8;tile_fa_d++){{simdgroup_float8x8 tile_fa_acc;simdgroup_load(tile_fa_acc,{o}+tile_fa_d*8,64);for(uint tile_fa_j=0;tile_fa_j<4;tile_fa_j++){{simdgroup_half8x8 tile_fa_pa,tile_fa_vb;simdgroup_load(tile_fa_pa,(threadgroup half*){p}+tile_fa_j*8,32);simdgroup_load(tile_fa_vb,(device const half*){values}+tile_fa_cache+(tile_fa_b+tile_fa_j*8)*64+tile_fa_d*8,64);simdgroup_multiply_accumulate(tile_fa_acc,tile_fa_pa,tile_fa_vb,tile_fa_acc);}}simdgroup_store(tile_fa_acc,{o}+tile_fa_d*8,64);}}threadgroup_barrier(mem_flags::mem_threadgroup);}}").unwrap();
    writeln!(out,"for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32){output}[tile_fa_out+(tile_fa_i/64)*2048+tile_fa_i%64]={o}[tile_fa_i]/{ml}[8+tile_fa_i/64];}}").unwrap();
}
