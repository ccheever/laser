import SShape.Split.Safety.One

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret the actual relocated pool ADR without equating arbitrary code bytes.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem adr_carry (i j q : Nat) (bound : i < 4419) (next : j ∈ Local.next i) (rd : Reg) (off : Addr)
    (physical : rd.toNat < 30) (actual : Certificate.source i = .adr false rd off)
    (member : q ∈ Local.live j) (different : q ≠ rd.toNat) : q ∈ Local.live i := by
  rcases (Local.edge i j bound next).2 q member with writes | carried
  · rw [actual] at writes
    simp [Local.defs,STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize,
      SPromote.Static.destination,SPromote.Static.register,show rd.toNat < 31 by omega,↓reduceIte,List.append_nil,
      SPromote.Static.ordered,SPromote.Static.insert,Bind.bind,Option.bind,Pure.pure,Option.getD_some,List.filter_cons,List.filter_nil,
      show rd.toNat < 34 by omega,decide_true,List.mem_singleton] at writes
    exact False.elim (different writes)
  · exact carried

theorem one_adr (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (rd : Reg) (off : Addr) (actual : Certificate.source i = .adr false rd off) : One run i source target := by
  have form := Local.form_checked i bound
  rw [actual] at form
  have physical : rd.toNat < 30 := (of_decide_eq_true form).2
  have targetWord : Checker.relocated i = .adr false rd (Certificate.displacement i off) := by simp only [Checker.relocated,actual]
  have sameValue : source.machine.pc+off = target.machine.pc+Certificate.displacement i off := by
    rw [related.sourcePC,related.targetPC]
    exact (adr_value run.a.imageBase i bound rd off actual).symm
  have sourceReserved := source_reserved i bound
  have recipe := normal_recipe i bound normal
  have targetReserved := target_reserved (Certificate.point i) recipe.2.2.2
  rw [recipe.2.1] at targetReserved
  have link : ReturnOrigin run ((Word.exec (Certificate.source i) source).machine.x 30)
      ((Word.exec (Checker.relocated i) target).machine.x 30) := by
    rw [actual,targetWord]
    change ReturnOrigin run ((source.machine.writeX rd (source.machine.pc+off)).x 30)
      ((target.machine.writeX rd (target.machine.pc+Certificate.displacement i off)).x 30)
    rw [SPromote.SummarySound.register_write_frame _ rd _ false 30 (by change (30 : Nat) ≠ rd.toNat; omega),
      SPromote.SummarySound.register_write_frame _ rd _ false 30 (by change (30 : Nat) ≠ rd.toNat; omega)]
    exact related.heap.link
  have sourceStores : Conformance.stores (Certificate.source i) source.machine = [] := by rw [actual]; rfl
  have targetStores : Conformance.stores (Checker.relocated i) target.machine = [] := by rw [targetWord]; rfl
  have heap := heap_no_stores run source target _ _ related.heap sourceReserved targetReserved sourceStores targetStores link
  refine ⟨?_,heap,?_⟩
  · intro event member
    rw [targetWord] at member
    contradiction
  · intro j nextBound pc
    have sourceSeq : Recipe.sequential (Certificate.source i) = true := by rw [actual]; rfl
    have targetSeq : Recipe.sequential (Checker.relocated i) = true := by rw [targetWord]; rfl
    have next := sequential_next run i j source target bound nextBound normal related sourceSeq targetSeq pc
    refine ⟨next.1,heap,?_,pc,next.2⟩
    have carry : ∀ q ∈ Local.live j, q ≠ rd.toNat → q ∈ Local.live i :=
      fun q member different => adr_carry i j q bound next.1 rd off physical actual member different
    constructor
    · intro q member
      rw [actual,targetWord]
      change (source.machine.writeX rd (source.machine.pc+off)).x q =
        (target.machine.writeX rd (target.machine.pc+Certificate.displacement i off)).x q
      by_cases hit : q.val = rd.toNat
      · have register : rd = Recipe.reg q := BitVec.eq_of_toNat_eq (by rw [Recipe.reg_toNat]; exact hit.symm)
        rw [register,Recipe.write_reg_same,Recipe.write_reg_same]
        exact sameValue
      · rw [SPromote.SummarySound.register_write_frame _ rd _ false q hit,
          SPromote.SummarySound.register_write_frame _ rd _ false q hit]
        exact related.values.1 q (carry q.val member hit)
    · intro member
      have frame : ∀ state : Arm64.State, ∀ value : Addr, (state.writeX rd value).flags = state.flags := by
        intro state value
        simp [State.writeX,show rd.toNat < 31 by omega]
      rw [actual,targetWord]
      change (source.machine.writeX rd _).flags = (target.machine.writeX rd _).flags
      rw [frame,frame]
      exact related.values.2 (carry 32 member (by omega))

end SShape.Split.Safety
