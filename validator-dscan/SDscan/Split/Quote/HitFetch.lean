import SDscan.Split.Quote.ExhaustControl

/-! [inferred] The scalar hit load is an initialized byte slice of the
already permitted Q load. The guard prefix changes no memory or ghosts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — safety and fetch of every instruction on the hit path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def hitLoad : List Arm64.Instr := vectorPath [4417,4418,4419,4420,4421,4422]

theorem hitLoad_safe (state : FragmentV1Machine.State)
    (permission : AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,1⟩) :
    Word.Safe hitLoad state := by
  simp +instances [hitLoad,vectorPath,vector,regions,Word.Safe,Lower.accesses,
    Arm64.address,Arm64.Size.bytes,Arm64.State.readX,Arm64.extend]
  exact permission

theorem hit_guard_readOnly : hitGuard.all readOnly = true := by decide +kernel

theorem hit_guard_safe (state : FragmentV1Machine.State) : Word.Safe hitGuard state := by
  simp [hitGuard,vectorPath,vector,regions,Word.Safe,Lower.accesses]

theorem hit_safe (state : FragmentV1Machine.State)
    (permission : AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩)
    (distance : (((state.machine.x 0).reverse.clz >>> 2)).toNat < 16) : Word.Safe hit state := by
  have split : hit = hitGuard++hitLoad := rfl
  rw [split,Word.safe_append]
  refine ⟨hit_guard_safe state,?_⟩
  apply hitLoad_safe
  let afterGuard := Word.execute hitGuard state
  have machine : afterGuard.machine = execList hitGuard state.machine := Word.execute_machine _ _
  have cursor : afterGuard.machine.x 11 = state.machine.x 11+((state.machine.x 0).reverse.clz >>> 2) := by
    rw [machine]
    exact (hit_guard_value state.machine).1
  have pointer : afterGuard.machine.x 1 = state.machine.x 1 := by
    rw [machine]
    exact (hit_guard_value state.machine).2.2 1 (by decide) (by decide)
  change AccessAllowed afterGuard ⟨true,afterGuard.machine.x 1+afterGuard.machine.x 11,1⟩
  rw [pointer,cursor,←BitVec.add_assoc]
  apply (allowed_readOnly hitGuard (List.all_eq_true.mp hit_guard_readOnly) state _).mpr
  have byte := read_slice state (state.machine.x 1+state.machine.x 11) 16
    (((state.machine.x 0).reverse.clz >>> 2)).toNat 1 (by omega) (by decide) permission
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using byte

theorem hit_fetched (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4412))
    (inside : state.machine.x 11+((state.machine.x 0).reverse.clz >>> 2) < state.machine.x 9)
    (permission : AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩)
    (distance : (((state.machine.x 0).reverse.clz >>> 2)).toNat < 16) :
    Word.Decodes hit state ∧ Word.InCode (after 2).toArtifact hit state := by
  apply vector_fetch _ state runtime (hit_safe state permission distance) (hit_at state pc inside)
  have check : [4412,4413,4414,4415,4416,4417,4418,4419,4420,4421,4422].all
      (fun i => decide (4392 ≤ i ∧ i < 4423)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp check i member)

#print axioms hit_safe
#print axioms hit_fetched
end SDscan.Split.Quote
