//! A direct printer for the last-stage program, without scheduling decisions.
use crate::lowered::*;
use crate::{Access, Binary, ElementType};
use std::fmt::Write;

fn ty(ty: ScalarType) -> &'static str {
    match ty {
        ScalarType::F32x4 => "float4",
        ScalarType::U8x4 => "uchar4",
        ScalarType::Index => "long",
        ScalarType::F32 => "float",
        ScalarType::I32 => "int",
        ScalarType::U32 => "uint",
        ScalarType::U16 => "ushort",
        ScalarType::U8 => "uchar",
    }
}
fn matrix_ty(element: MatrixElement) -> &'static str {
    match element {
        MatrixElement::F16 => "half",
        MatrixElement::F32 => "float",
    }
}
fn widen(element: ElementType, value: &str) -> String {
    match element {
        ElementType::F32 => value.into(),
        ElementType::F16 => format!("tile_f16_to_f32({value})"),
        ElementType::BF16 => format!("tile_bf16_to_f32({value})"),
        _ => format!("float({value})"),
    }
}
fn narrow(element: ElementType, value: &str) -> String {
    match element {
        ElementType::F32 => value.into(),
        ElementType::F16 => format!("tile_f32_to_f16({value})"),
        ElementType::BF16 => format!("tile_f32_to_bf16({value})"),
        ElementType::I32 => format!("tile_float_to_i32({value})"),
        ElementType::U8 => format!("tile_float_to_u8({value})"),
        ElementType::Q4B32 => unreachable!("packed arithmetic is excluded by validation"),
    }
}

pub(crate) fn expression(e: &Expression) -> String {
    match e {
        Expression::Index32(value) => format!("long(uint({}))", expression(value)),
        Expression::Numeric(n) => crate::gemv_ir::print_numeric(n, expression),
        Expression::Int(i64::MIN) => "(-9223372036854775807L - 1L)".into(),
        Expression::Int(n) => format!("{n}L"),
        Expression::F32Bits(n) => format!("as_type<float>(0x{n:08x}u)"),
        Expression::Variable(n) => n.clone(),
        Expression::Builtin(b) => match b {
            Builtin::ProgramId(0) => "long(tile_gid.x)",
            Builtin::ProgramId(1) => "long(tile_gid.y)",
            Builtin::ProgramId(_) => unreachable!("two-dimensional programs"),
            Builtin::ThreadIndex => "long(tile_tid)",
            Builtin::SimdGroupIndex => "long(tile_simd)",
            Builtin::SimdLaneIndex => "long(tile_lane)",
        }
        .into(),
        Expression::Index { op, lhs, rhs } => {
            let op = match op {
                IndexOp::Add => "+",
                IndexOp::Sub => "-",
                IndexOp::Mul => "*",
                IndexOp::Div => "/",
                IndexOp::Rem => "%",
                IndexOp::Less => "<",
                IndexOp::GreaterEqual => ">=",
                IndexOp::And => "&&",
                IndexOp::BitAnd => "&",
                IndexOp::BitOr => "|",
                IndexOp::ShiftLeft => "<<",
                IndexOp::ShiftRight => ">>",
            };
            format!("({} {op} {})", expression(lhs), expression(rhs))
        }
        Expression::Load { buffer, index } => format!("{buffer}[{}]", expression(index)),
        Expression::Cast { to, value } => format!("{}({})", ty(*to), expression(value)),
        Expression::Convert { from, to, value } => {
            let v = expression(value);
            if from == to {
                v
            } else if !from.is_float() && !to.is_float() {
                format!("{}({v})", ty(ScalarType::storage(*to)))
            } else {
                narrow(*to, &widen(*from, &v))
            }
        }
        Expression::Arithmetic {
            op,
            element,
            lhs,
            rhs,
        } => {
            let opname = match op {
                Binary::Add => "add",
                Binary::Sub => "sub",
                Binary::Mul => "mul",
                Binary::Div => "div",
                Binary::Max => "max",
            };
            let a = expression(lhs);
            let b = expression(rhs);
            if element.is_float() {
                narrow(
                    *element,
                    &format!(
                        "tile_{opname}_f32({}, {})",
                        widen(*element, &a),
                        widen(*element, &b)
                    ),
                )
            } else {
                format!("tile_{opname}_{element}({a}, {b})")
            }
        }
        Expression::Select { condition, yes, no } => format!(
            "({} ? {} : {})",
            expression(condition),
            expression(yes),
            expression(no)
        ),
    }
}

fn block(out: &mut String, body: &[Instruction], depth: usize) {
    for stmt in body {
        let indent = "  ".repeat(depth);
        out.push_str(&indent);
        match stmt {
            Instruction::Prefill(a) => crate::prefill_msl::instruction(out, a),
            Instruction::Layer(a) => crate::layer_msl::instruction(out, a),
            Instruction::Attention(a) => crate::attention_msl::instruction(out, a, depth),
            Instruction::SimdSum { result, input, .. } => {
                writeln!(out, "float {result} = simd_sum({input});").unwrap();
            }
            Instruction::Let { name, ty: t, value } => {
                writeln!(out, "{} {name} = {};", ty(*t), expression(value)).unwrap();
            }
            Instruction::Assign { name, value } => {
                writeln!(out, "{name} = {};", expression(value)).unwrap();
            }
            Instruction::Store {
                buffer,
                index,
                value,
            } => {
                writeln!(
                    out,
                    "{buffer}[{}] = {};",
                    expression(index),
                    expression(value)
                )
                .unwrap();
            }
            Instruction::For {
                index,
                start,
                end,
                step,
                body,
            } => {
                writeln!(
                    out,
                    "for (long {index} = {}; {index} < {}; {index} += {}) {{",
                    expression(start),
                    expression(end),
                    expression(step)
                )
                .unwrap();
                block(out, body, depth + 1);
                writeln!(out, "{indent}}}").unwrap();
            }
            Instruction::If {
                condition,
                then_body,
                else_body,
            } => {
                writeln!(out, "if ({}) {{", expression(condition)).unwrap();
                block(out, then_body, depth + 1);
                if !else_body.is_empty() {
                    writeln!(out, "{indent}}} else {{").unwrap();
                    block(out, else_body, depth + 1);
                }
                writeln!(out, "{indent}}}").unwrap();
            }
            Instruction::Barrier => {
                out.push_str("threadgroup_barrier(mem_flags::mem_threadgroup);\n")
            }
            Instruction::CooperativeMatmul {
                simdgroups,
                lhs,
                rhs,
                accumulator,
                result,
            } => {
                // This is part of the collective's well-formedness contract.
                // Reject malformed public IR instead of printing wider reads.
                assert_eq!(lhs.origin[1], Expression::Int(0), "MPP lhs K origin");
                assert_eq!(rhs.origin[0], Expression::Int(0), "MPP rhs K origin");
                assert_eq!(lhs.shape[1], lhs.bounds[1], "MPP lhs full-K footprint");
                assert_eq!(rhs.shape[0], rhs.bounds[0], "MPP rhs full-K footprint");
                assert_eq!(lhs.shape[1], rhs.shape[0], "MPP contraction extents");
                out.push_str("{\n");
                for (name, region, write) in
                    [("a", lhs, false), ("b", rhs, false), ("c", result, true)]
                        .into_iter()
                        .chain(accumulator.iter().map(|a| ("init", a, false)))
                {
                    let space = match region.space {
                        MemorySpace::Device => "device",
                        MemorySpace::Threadgroup => "threadgroup",
                    };
                    let elem = match region.element {
                        ElementType::F16 => "half",
                        ElementType::BF16 => "bfloat",
                        ElementType::F32 => "float",
                        _ => unreachable!("MPP operands"),
                    };
                    // MPP rejects const-qualified tensor element types. The cast only
                    // adapts its API; the collective's footprint remains read-only.
                    let pointer = if region.space == MemorySpace::Device && !write {
                        format!(
                            "const_cast<device {}*>({})",
                            ty(ScalarType::storage(region.element)),
                            region.buffer
                        )
                    } else {
                        region.buffer.clone()
                    };
                    writeln!(out, "{indent}  tensor<{space} {elem}, dextents<int, 2>, tensor_inline> mpp_{name}_base(({space} {elem}*){}, dextents<int, 2>({}, {}));", pointer, region.bounds[1], region.bounds[0]).unwrap();
                    writeln!(
                        out,
                        "{indent}  auto mpp_{name} = mpp_{name}_base.slice(int({}), int({}));",
                        expression(&region.origin[1]),
                        expression(&region.origin[0])
                    )
                    .unwrap();
                }
                let mode = if accumulator.is_some() {
                    "multiply_accumulate"
                } else {
                    "multiply"
                };
                writeln!(out, "{indent}  constexpr auto mpp_desc = mpp::tensor_ops::matmul2d_descriptor({}, {}, int(dynamic_extent), false, false, false, mpp::tensor_ops::matmul2d_descriptor::mode::{mode});", result.shape[0], result.shape[1]).unwrap();
                writeln!(out, "{indent}  mpp::tensor_ops::matmul2d<mpp_desc, metal::execution_simdgroups<{simdgroups}>> mpp_op;\n{indent}  auto mpp_acc = mpp_op.get_destination_cooperative_tensor<decltype(mpp_a), decltype(mpp_b), float>();").unwrap();
                if accumulator.is_some() {
                    writeln!(out, "{indent}  mpp_acc.load(mpp_init);").unwrap();
                }
                writeln!(out, "{indent}  mpp_op.run(mpp_a, mpp_b, mpp_acc);\n{indent}  mpp_acc.store(mpp_c);\n{indent}}}").unwrap();
            }
            Instruction::MatrixDeclare { name, element } => {
                writeln!(
                    out,
                    "simdgroup_matrix<{}, 8, 8> {name};",
                    matrix_ty(*element)
                )
                .unwrap();
            }
            Instruction::MatrixLoad {
                matrix,
                buffer,
                offset,
                stride,
                element,
            } => {
                writeln!(out,"simdgroup_load({matrix}, (threadgroup {}*){buffer} + {}, {stride}, ulong2(0), false);",matrix_ty(*element),expression(offset)).unwrap();
            }
            Instruction::MatrixStore {
                matrix,
                buffer,
                offset,
                stride,
            } => {
                writeln!(
                    out,
                    "simdgroup_store({matrix}, {buffer} + {}, {stride}, ulong2(0), false);",
                    expression(offset)
                )
                .unwrap();
            }
            Instruction::MatrixMultiplyAccumulate {
                result,
                lhs,
                rhs,
                accumulator,
            } => {
                writeln!(
                    out,
                    "simdgroup_multiply_accumulate({result}, {lhs}, {rhs}, {accumulator});"
                )
                .unwrap();
            }
        }
    }
}

/// Check the final program and directly print that same immutable borrow.
pub fn emit(program: &ThreadgroupProgram) -> crate::Result<String> {
    crate::check(program)?;
    Ok(print_program(program))
}

pub fn print_msl(program: &ThreadgroupProgram) -> crate::Result<String> {
    emit(program)
}

/// DEBUG ONLY: bypasses safety checks. Never use for shipped kernels.
pub fn print_msl_debug_unchecked(program: &ThreadgroupProgram) -> String {
    format!(
        "// DEBUG ONLY: UNCHECKED kernel; race/barrier guarantees disabled.\n{}",
        print_program(program)
    )
}

fn print_program(program: &ThreadgroupProgram) -> String {
    let mut out = String::from(
        "#include <metal_stdlib>\n#include <metal_simdgroup_matrix>\n#include <metal_tensor>\n#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>\nusing namespace metal;\n#pragma clang fp contract(off)\n#pragma clang fp reassociate(off)\n",
    );
    out.push_str(include_str!("numeric.metal"));
    out.push_str(crate::attention_msl::SUPPORT);
    writeln!(
        out,
        "\n// execution contract: SIMD width 32; dispatch exactly the threads and grid below.\n// threads_per_threadgroup = {}\n// grid = {:?}\nkernel void {}(",
        program.options.threads_per_threadgroup, program.grid, program.entry
    )
    .unwrap();
    for (i, b) in program.device_buffers.iter().enumerate() {
        writeln!(
            out,
            "  device {}{}* {} [[buffer({i})]],",
            if b.access == Access::Read {
                "const "
            } else {
                ""
            },
            ty(ScalarType::storage(b.element)),
            b.name
        )
        .unwrap();
    }
    out.push_str("  uint3 tile_gid [[threadgroup_position_in_grid]],\n  uint tile_tid [[thread_index_in_threadgroup]],\n  uint tile_simd [[simdgroup_index_in_threadgroup]],\n  uint tile_lane [[thread_index_in_simdgroup]]) {\n");
    for b in &program.threadgroup_buffers {
        writeln!(
            out,
            "  threadgroup {} {}[{}];",
            ty(b.element),
            b.name,
            b.len
        )
        .unwrap();
    }
    block(&mut out, &program.body, 1);
    out.push_str("}\n");
    out
}
