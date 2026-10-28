//! Direct printing of checked collective operands; no post-check scheduling.
use crate::lowered::*;
use crate::msl::expression as e;
use crate::prefill_ir::PrefillInstruction as A;
use std::fmt::Write;
fn at(r: &TensorRegion, row: &str, col: &str) -> String {
    format!(
        "{}[(({})+({row}))*{}+({})+({col})]",
        r.buffer,
        e(&r.origin[0]),
        r.bounds[1],
        e(&r.origin[1])
    )
}
pub(crate) fn instruction(out: &mut String, a: &A) {
    match a {
        A::Flash { .. } => crate::prefill_attention::print(out, a),
        A::RopeCache {
            raw,
            trig,
            query,
            keys,
            values,
            raw_offset,
            trig_offset,
            query_offset,
            cache_offset,
        } => {
            let (ro, to, qo, co) = (
                e(raw_offset),
                e(trig_offset),
                e(query_offset),
                e(cache_offset),
            );
            writeln!(out,"for(uint tile_pf_i=tile_tid;tile_pf_i<1536;tile_pf_i+=128){{uint tile_pf_h=tile_pf_i/32,tile_pf_j=tile_pf_i%32,tile_pf_r=tile_pf_h*64+tile_pf_j;float tile_pf_a={raw}[({ro})+tile_pf_r],tile_pf_b={raw}[({ro})+tile_pf_r+32];if(tile_pf_h<40){{float tile_pf_c={trig}[({to})+tile_pf_j],tile_pf_s={trig}[({to})+tile_pf_j+32];float tile_pf_u=tile_pf_a*tile_pf_c-tile_pf_b*tile_pf_s,tile_pf_v=tile_pf_a*tile_pf_s+tile_pf_b*tile_pf_c;if(tile_pf_h<32){{{query}[({qo})+tile_pf_r]=tile_pf_u;{query}[({qo})+tile_pf_r+32]=tile_pf_v;}}else{{long tile_pf_dst=({co})+(tile_pf_h-32)*512*64+tile_pf_j;{keys}[tile_pf_dst]=as_type<ushort>(half(tile_pf_u));{keys}[tile_pf_dst+32]=as_type<ushort>(half(tile_pf_v));}}}}else{{long tile_pf_dst=({co})+(tile_pf_h-40)*512*64+tile_pf_j;{values}[tile_pf_dst]=as_type<ushort>(half(tile_pf_a));{values}[tile_pf_dst+32]=as_type<ushort>(half(tile_pf_b));}}}}").unwrap();
        }
        A::Norm {
            input,
            gain,
            output,
            half,
            offset,
            ..
        } => {
            let o = e(offset);
            writeln!(out,"{{ long tile_pf_o={o}; float tile_pf_ss=0; for(uint tile_pf_j=tile_lane;tile_pf_j<2048;tile_pf_j+=32) tile_pf_ss=fma({input}[tile_pf_o+tile_pf_j],{input}[tile_pf_o+tile_pf_j],tile_pf_ss); float tile_pf_inv=rsqrt(simd_sum(tile_pf_ss)/2048.0f+1e-5f); for(uint tile_pf_j=tile_lane;tile_pf_j<2048;tile_pf_j+=32) {{float tile_pf_v=({input}[tile_pf_o+tile_pf_j]*tile_pf_inv)*{gain}[tile_pf_j];{output}[tile_pf_o+tile_pf_j]=tile_pf_v;{half}[tile_pf_o+tile_pf_j]=as_type<ushort>(half(tile_pf_v));}} }}").unwrap();
        }
        A::Q4Matmul {
            input,
            weights,
            weight_offset,
            result,
            scratch_a,
            scratch_b,
            bk,
            ..
        } => {
            let bm = input.shape[0];
            let k = input.shape[1];
            let bn = result.shape[1];
            let [m, n] = result.bounds;
            let woff = e(weight_offset);
            let row = e(&input.origin[0]);
            let outrow = e(&result.origin[0]);
            let col = e(&result.origin[1]);
            let x = &input.buffer;
            let y = &result.buffer;
            writeln!(out,"{{ tensor<threadgroup half,dextents<int,2>,tensor_inline> tile_pf_a((threadgroup half*){scratch_a},dextents<int,2>({bk},{bm})); tensor<threadgroup half,dextents<int,2>,tensor_inline> tile_pf_b((threadgroup half*){scratch_b},dextents<int,2>({bn},{bk})); tensor<device float,dextents<int,2>,tensor_inline> tile_pf_c_base({y},dextents<int,2>({n},{m}));auto tile_pf_c=tile_pf_c_base.slice(int({col}),int({outrow})); constexpr auto tile_pf_desc=mpp::tensor_ops::matmul2d_descriptor({bm},{bn},{bk},false,false,false,mpp::tensor_ops::matmul2d_descriptor::mode::multiply_accumulate);mpp::tensor_ops::matmul2d<tile_pf_desc,execution_simdgroups<4>> tile_pf_op;auto tile_pf_acc=tile_pf_op.get_destination_cooperative_tensor<decltype(tile_pf_a),decltype(tile_pf_b),float>();for(ushort tile_pf_i=0;tile_pf_i<tile_pf_acc.get_capacity();tile_pf_i++)tile_pf_acc[tile_pf_i]=0.0f; for(uint tile_pf_kt=0;tile_pf_kt<{k};tile_pf_kt+={bk}) {{").unwrap();
            writeln!(out,"for(uint tile_pf_i=tile_tid;tile_pf_i<{};tile_pf_i+=128) {scratch_a}[tile_pf_i]={x}[(({row})+tile_pf_i/{bk})*{k}+tile_pf_kt+tile_pf_i%{bk}];",bm*bk).unwrap();
            writeln!(out,"for(uint tile_pf_i=tile_tid;tile_pf_i<{};tile_pf_i+=128) {{uint tile_pf_r=tile_pf_i/{bk},tile_pf_j=tile_pf_i%{bk};long tile_pf_off=({woff})+tile_pf_r*{}+(tile_pf_kt+tile_pf_j)/32*18;ushort tile_pf_d=ushort({weights}[tile_pf_off])|(ushort({weights}[tile_pf_off+1])<<8);uint tile_pf_q={weights}[tile_pf_off+2+tile_pf_j%16];float tile_pf_w=float(as_type<half>(tile_pf_d))*float(int(tile_pf_j%32<16?tile_pf_q&15:tile_pf_q>>4)-8);{scratch_b}[tile_pf_j*{bn}+tile_pf_r]=as_type<ushort>(half(tile_pf_w));}} threadgroup_barrier(mem_flags::mem_threadgroup);tile_pf_op.run(tile_pf_a,tile_pf_b,tile_pf_acc);threadgroup_barrier(mem_flags::mem_threadgroup);}} tile_pf_acc.store(tile_pf_c);}}",bn*bk,k/32*18).unwrap();
        }
        A::Dequant {
            weights,
            offset,
            rows,
            k,
            block,
            destination,
        } => {
            let off = e(offset);
            let count = rows * block;
            let stride = k / 32 * 18;
            let dst = at(destination, "tile_pf_col", "tile_pf_row");
            writeln!(out,"for(uint tile_pf_i=tile_tid;tile_pf_i<{count};tile_pf_i+=128) {{ uint tile_pf_row=tile_pf_i/{block},tile_pf_col=tile_pf_i%{block};long tile_pf_b=({off})+tile_pf_row*{stride}+(tile_pf_col/32)*18;ushort tile_pf_db=ushort({weights}[tile_pf_b])|(ushort({weights}[tile_pf_b+1])<<8);uint tile_pf_q={weights}[tile_pf_b+2+tile_pf_col%16];int tile_pf_s=int(tile_pf_col%32<16?tile_pf_q&15:tile_pf_q>>4)-8;float tile_pf_w=float(as_type<half>(tile_pf_db))*float(tile_pf_s);{dst}=as_type<ushort>(half(tile_pf_w)); }}").unwrap();
        }
        A::Attend {
            query,
            keys,
            values,
            output,
            query_offset,
            cache_offset,
            output_offset,
            token,
            ..
        } => {
            let (qo, co, oo, t) = (e(query_offset), e(cache_offset), e(output_offset), e(token));
            writeln!(out,"{{float tile_pf_q0={query}[({qo})+tile_lane],tile_pf_q1={query}[({qo})+tile_lane+32];float tile_pf_m=-INFINITY,tile_pf_l=0,tile_pf_v0=0,tile_pf_v1=0; for(uint tile_pf_tile=0;tile_pf_tile<=({t})/32;tile_pf_tile++) {{ for(uint tile_pf_j=0;tile_pf_j<32 && tile_pf_tile*32+tile_pf_j<=({t});tile_pf_j++) {{long tile_pf_i=({co})+(tile_pf_tile*32+tile_pf_j)*64+tile_lane;float tile_pf_s=simd_sum(fma(tile_pf_q0,float(as_type<half>({keys}[tile_pf_i])),tile_pf_q1*float(as_type<half>({keys}[tile_pf_i+32]))))*.125f;float tile_pf_next=max(tile_pf_m,tile_pf_s),tile_pf_a=exp(tile_pf_m-tile_pf_next),tile_pf_b=exp(tile_pf_s-tile_pf_next);tile_pf_l=tile_pf_l*tile_pf_a+tile_pf_b;tile_pf_v0=fma(tile_pf_b,float(as_type<half>({values}[tile_pf_i])),tile_pf_v0*tile_pf_a);tile_pf_v1=fma(tile_pf_b,float(as_type<half>({values}[tile_pf_i+32])),tile_pf_v1*tile_pf_a);tile_pf_m=tile_pf_next;}} }} {output}[({oo})+tile_lane]=tile_pf_v0/tile_pf_l;{output}[({oo})+tile_lane+32]=tile_pf_v1/tile_pf_l;}}").unwrap();
        }
    }
}
