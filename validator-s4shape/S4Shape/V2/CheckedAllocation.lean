import S4Shape.V2.Frames.F17

-- @ref LLP 0002.003#34-producers — assemble the checked frame candidate without a monolithic allocation reduction.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

syntax (name := compilationNatSnapshot) "compilation_nat% " term : term
open Meta Elab Term in
@[term_elab compilationNatSnapshot] unsafe def elabCompilationNat : TermElab := fun stx _ => do
  let e ← elabTerm stx[1] (some (mkConst ``Nat))
  return toExpr (← evalExpr Nat (mkConst ``Nat) e)

private theorem frame00_offset : compilationFrame00.offset = compilation_nat% compilationFrame00.offset := rfl
private theorem frame00_bytes : compilationFrame00.bytes = compilation_nat% compilationFrame00.bytes := rfl
private theorem frame01_offset : compilationFrame01.offset = compilation_nat% compilationFrame01.offset := rfl
private theorem frame01_bytes : compilationFrame01.bytes = compilation_nat% compilationFrame01.bytes := rfl
private theorem frame02_offset : compilationFrame02.offset = compilation_nat% compilationFrame02.offset := rfl
private theorem frame02_bytes : compilationFrame02.bytes = compilation_nat% compilationFrame02.bytes := rfl
private theorem frame03_offset : compilationFrame03.offset = compilation_nat% compilationFrame03.offset := rfl
private theorem frame03_bytes : compilationFrame03.bytes = compilation_nat% compilationFrame03.bytes := rfl
private theorem frame04_offset : compilationFrame04.offset = compilation_nat% compilationFrame04.offset := rfl
private theorem frame04_bytes : compilationFrame04.bytes = compilation_nat% compilationFrame04.bytes := rfl
private theorem frame05_offset : compilationFrame05.offset = compilation_nat% compilationFrame05.offset := rfl
private theorem frame05_bytes : compilationFrame05.bytes = compilation_nat% compilationFrame05.bytes := rfl
private theorem frame06_offset : compilationFrame06.offset = compilation_nat% compilationFrame06.offset := rfl
private theorem frame06_bytes : compilationFrame06.bytes = compilation_nat% compilationFrame06.bytes := rfl
private theorem frame07_offset : compilationFrame07.offset = compilation_nat% compilationFrame07.offset := rfl
private theorem frame07_bytes : compilationFrame07.bytes = compilation_nat% compilationFrame07.bytes := rfl
private theorem frame08_offset : compilationFrame08.offset = compilation_nat% compilationFrame08.offset := rfl
private theorem frame08_bytes : compilationFrame08.bytes = compilation_nat% compilationFrame08.bytes := rfl
private theorem frame09_offset : compilationFrame09.offset = compilation_nat% compilationFrame09.offset := rfl
private theorem frame09_bytes : compilationFrame09.bytes = compilation_nat% compilationFrame09.bytes := rfl
private theorem frame10_offset : compilationFrame10.offset = compilation_nat% compilationFrame10.offset := rfl
private theorem frame10_bytes : compilationFrame10.bytes = compilation_nat% compilationFrame10.bytes := rfl
private theorem frame11_offset : compilationFrame11.offset = compilation_nat% compilationFrame11.offset := rfl
private theorem frame11_bytes : compilationFrame11.bytes = compilation_nat% compilationFrame11.bytes := rfl
private theorem frame12_offset : compilationFrame12.offset = compilation_nat% compilationFrame12.offset := rfl
private theorem frame12_bytes : compilationFrame12.bytes = compilation_nat% compilationFrame12.bytes := rfl
private theorem frame13_offset : compilationFrame13.offset = compilation_nat% compilationFrame13.offset := rfl
private theorem frame13_bytes : compilationFrame13.bytes = compilation_nat% compilationFrame13.bytes := rfl
private theorem frame14_offset : compilationFrame14.offset = compilation_nat% compilationFrame14.offset := rfl
private theorem frame14_bytes : compilationFrame14.bytes = compilation_nat% compilationFrame14.bytes := rfl
private theorem frame15_offset : compilationFrame15.offset = compilation_nat% compilationFrame15.offset := rfl
private theorem frame15_bytes : compilationFrame15.bytes = compilation_nat% compilationFrame15.bytes := rfl
private theorem frame16_offset : compilationFrame16.offset = compilation_nat% compilationFrame16.offset := rfl
private theorem frame16_bytes : compilationFrame16.bytes = compilation_nat% compilationFrame16.bytes := rfl
private theorem frame17_offset : compilationFrame17.offset = compilation_nat% compilationFrame17.offset := rfl
private theorem frame17_bytes : compilationFrame17.bytes = compilation_nat% compilationFrame17.bytes := rfl

def checkedAllocation : AllocationCandidate := ⟨[compilationFrame00, compilationFrame01, compilationFrame02, compilationFrame03, compilationFrame04, compilationFrame05, compilationFrame06, compilationFrame07, compilationFrame08, compilationFrame09, compilationFrame10, compilationFrame11, compilationFrame12, compilationFrame13, compilationFrame14, compilationFrame15, compilationFrame16, compilationFrame17], (List.range 10).map (8*·)⟩

theorem compilation_allocation_plan : compilationAllocation = checkedAllocation := by
  have plan00 := compilationFrame00_plan
  have plan01 := compilationFrame01_plan
  have plan02 := compilationFrame02_plan
  have plan03 := compilationFrame03_plan
  have plan04 := compilationFrame04_plan
  have plan05 := compilationFrame05_plan
  have plan06 := compilationFrame06_plan
  have plan07 := compilationFrame07_plan
  have plan08 := compilationFrame08_plan
  have plan09 := compilationFrame09_plan
  have plan10 := compilationFrame10_plan
  have plan11 := compilationFrame11_plan
  have plan12 := compilationFrame12_plan
  have plan13 := compilationFrame13_plan
  have plan14 := compilationFrame14_plan
  have plan15 := compilationFrame15_plan
  have plan16 := compilationFrame16_plan
  have plan17 := compilationFrame17_plan
  simp only [frame00_offset, frame00_bytes, frame01_offset, frame01_bytes, frame02_offset, frame02_bytes, frame03_offset, frame03_bytes, frame04_offset, frame04_bytes, frame05_offset, frame05_bytes, frame06_offset, frame06_bytes, frame07_offset, frame07_bytes, frame08_offset, frame08_bytes, frame09_offset, frame09_bytes, frame10_offset, frame10_bytes, frame11_offset, frame11_bytes, frame12_offset, frame12_bytes, frame13_offset, frame13_bytes, frame14_offset, frame14_bytes, frame15_offset, frame15_bytes, frame16_offset, frame16_bytes, frame17_offset, frame17_bytes,Nat.reduceAdd] at plan00 plan01 plan02 plan03 plan04 plan05 plan06 plan07 plan08 plan09 plan10 plan11 plan12 plan13 plan14 plan15 plan16 plan17
  simp only [compilationAllocation,plan,compilationProgram,planFrames,checkedAllocation,
    frame00_offset, frame00_bytes, frame01_offset, frame01_bytes, frame02_offset, frame02_bytes, frame03_offset, frame03_bytes, frame04_offset, frame04_bytes, frame05_offset, frame05_bytes, frame06_offset, frame06_bytes, frame07_offset, frame07_bytes, frame08_offset, frame08_bytes, frame09_offset, frame09_bytes, frame10_offset, frame10_bytes, frame11_offset, frame11_bytes, frame12_offset, frame12_bytes, frame13_offset, frame13_bytes, frame14_offset, frame14_bytes, frame15_offset, frame15_bytes, frame16_offset, frame16_bytes, frame17_offset, frame17_bytes,Nat.reduceAdd,
    plan00, plan01, plan02, plan03, plan04, plan05, plan06, plan07, plan08, plan09, plan10, plan11, plan12, plan13, plan14, plan15, plan16, plan17]

theorem compilation_allocation_valid : AllocationValid compilationProgram checkedAllocation := by
  apply (allocationCheck_iff compilationProgram checkedAllocation).mp
  refine ⟨by decide +kernel,rfl,?_,by decide +kernel⟩
  simp only [checkedAllocation,List.forall_mem_cons]
  exact ⟨compilationFrame00_valid, compilationFrame01_valid, compilationFrame02_valid, compilationFrame03_valid, compilationFrame04_valid, compilationFrame05_valid, compilationFrame06_valid, compilationFrame07_valid, compilationFrame08_valid, compilationFrame09_valid, compilationFrame10_valid, compilationFrame11_valid, compilationFrame12_valid, compilationFrame13_valid, compilationFrame14_valid, compilationFrame15_valid, compilationFrame16_valid, compilationFrame17_valid,by intros x hx; cases hx⟩

theorem compilation_check : check compilationProgram compilationAllocation = .ok () := by
  rw [compilation_allocation_plan]
  simp only [check,if_pos compilation_allocation_valid]

#print axioms compilation_allocation_plan
#print axioms compilation_check
end S4Shape.V2
