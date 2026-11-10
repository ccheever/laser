//! @ref LLP 0010#574-if-the-tile-compiler-is-built — TC3 on the actual emitted code.
//! Benchmark-only dense down binding: Q4_1 host conversion is trusted, unproved.
use laser_tile::*;
use laser_tile::lowered::{Expression as X, Instruction as S, IndexOp as I, ScalarType as T, *};
use laser_tile::gemv_ir::Numeric as N;
use std::{env,fs,path::Path};
fn num(n:N)->X {X::Numeric(Box::new(n))}
fn bind(name:&str,element:ElementType,shape:[usize;2],access:Access,tile:Option<[usize;2]>)->DeviceBuffer{
    DeviceBuffer{name:name.into(),binding:name.into(),element,shape,access,output_tile:tile}
}
fn dense_down()->ThreadgroupProgram {
    let row=X::Builtin(Builtin::ProgramId(0)).index(I::Mul,X::int(4)).index(I::Add,X::Builtin(Builtin::SimdGroupIndex));
    let col=X::var("round").index(I::Mul,X::int(128)).index(I::Add,X::Builtin(Builtin::SimdLaneIndex).index(I::Mul,X::int(4)));
    let load=|b:&str,index:X|num(N::Load4{buffer:b.into(),index,element:ElementType::F32});
    ThreadgroupProgram{
        entry:"stack_dense_down".into(),grid:[512,1],options:LoweringOptions{threads_per_threadgroup:128,matmul:MatmulLowering::Scalar},
        device_buffers:vec![bind("w",ElementType::F32,[2048,8192],Access::Read,None),bind("x",ElementType::F32,[8192,1],Access::Read,None),bind("y",ElementType::F32,[2048,1],Access::Write,Some([4,1])),bind("residual",ElementType::F32,[2048,1],Access::Read,None)],threadgroup_buffers:vec![],
        body:vec![S::Let{name:"row".into(),ty:T::Index,value:row},S::Let{name:"acc".into(),ty:T::F32x4,value:num(N::Pack4(std::array::from_fn(|_|X::F32Bits(0))))},
        S::For{index:"round".into(),start:X::int(0),end:X::int(64),step:X::int(1),body:vec![S::Assign{name:"acc".into(),value:num(N::Fma{lhs:load("w",X::var("row").index(I::Mul,X::int(8192)).index(I::Add,col.clone())),rhs:load("x",col),accumulator:X::var("acc")})}]},
        S::Let{name:"partial".into(),ty:T::F32,value:num(N::Horizontal4(X::var("acc")))},S::SimdSum{result:"total".into(),input:"partial".into(),participants:collective::Participants::SimdGroup},
        S::If{condition:X::Builtin(Builtin::SimdLaneIndex).index(I::Less,X::int(1)),then_body:vec![S::Store{buffer:"y".into(),index:X::var("row"),value:X::var("total").arithmetic(Binary::Add,ElementType::F32,X::load("residual",X::var("row")))}],else_body:vec![]}]
    }
}
fn main()->std::result::Result<(),Box<dyn std::error::Error>>{
    let args:Vec<_>=env::args().collect();let dir=Path::new(&args[2]);
    let plan=layer::lower(&layer::reference_ops(),layer::Schedule::default())?;
    eprintln!("canonical {:?}",layer::check_plan(&plan)?);
    let input=layer::read_fixture(Path::new(&args[1]))?;
    layer::export(&plan,&input,dir)?;
    let dense=dense_down();eprintln!("dense {:?}",check(&dense)?);
    fs::write(dir.join("dense-down.metal"),emit(&dense)?)?;
    println!("driver={}",layer::build_driver()?.display());
    Ok(())
}
