import SDscan.Split.HelperIdent.GateMeta
import SDscan.Split.HelperIdent.CallerLocated

/-! [inferred] A nonzero vendor prefix follows the actual guard and cursor
addition to the first caller save block.
-- @ref LLP 0002.003#34-producers — derive matching cursor components before byte-at.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerFront : List Instr := callerGuard++callerSum

 theorem caller_front_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+(8508#64)) (nonzero : s.machine.x 11 ≠ 0) :
    Word.Located image callerFront s ∧ (Word.execute callerFront s).machine.pc = s.entry.input.imageBase+(8548#64) := by
  have guard := caller_guard_located image pins length s pc
  let middle := Word.execute callerGuard s
  have middlePC : middle.machine.pc = middle.entry.input.imageBase+(8532#64) := by
    rw [Word.execute_entry,Word.execute_machine,(caller_guard_fields s.machine).2,if_neg nonzero,pc]
    bv_omega
  have sum : Word.Located image callerSum middle := by
    rw [caller_pure_pins.2.1]
    exact caller_slice_located image pins length 6 4 (by decide) middle (by decide +kernel) middlePC
  refine ⟨(Word.located_append _ _ _ _).mpr ⟨guard,sum⟩,?_⟩
  rw [callerFront,Word.execute_append,Word.execute_machine,(caller_sum_fields middle.machine).2.2,middlePC,Word.execute_entry]
  bv_omega

 theorem caller_front_fields (s : FragmentV1Machine.State) :
    (Word.execute callerFront s).machine.x 3 = s.machine.x 9+s.machine.x 11 ∧
    (Word.execute callerFront s).machine.x 4 = s.machine.x 11 := by
  rw [callerFront,Word.execute_append,Word.execute_machine]
  have fields := caller_sum_fields (Word.execute callerGuard s).machine
  have nine := SClean.RegisterPath.execute callerGuard 9 s (caller_pure_keeps.1 9 (by decide))
  have eleven := SClean.RegisterPath.execute callerGuard 11 s (caller_pure_keeps.1 11 (by decide))
  exact ⟨fields.1.trans (by rw [nine,eleven]),fields.2.1.trans eleven⟩

 theorem caller_front_components (s : FragmentV1Machine.State) :
    (Word.execute callerFront s).machine.x 3 =
      (Word.execute callerFront s).machine.x 9+(Word.execute callerFront s).machine.x 4 := by
  have nine := SClean.RegisterPath.execute callerFront 9 s (by decide +kernel)
  rw [(caller_front_fields s).1,(caller_front_fields s).2,nine]

structure CallerFrontResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr) : Prop where
  split : code = callerFront++rest
  sourceTail : Tail run rest (Word.execute callerFront source)
  sourceLocated : Word.Located SShape.shapedImage callerFront source
  targetLocated : Word.Located localImage callerFront target
  targetSafe : Word.Safe callerFront target
  paired : GateMeta run (Word.execute callerFront source) (Word.execute callerFront target)
  roots : RootsEqual run.a (Word.execute callerFront source) (Word.execute callerFront target)
  sourcePC : (Word.execute callerFront source).machine.pc = run.a.imageBase+(8548#64)
  targetPC : (Word.execute callerFront target).machine.pc = run.a.imageBase+(8548#64)
  scratch : ∀ q ∈ ([3,4] : List Nat), SPromote.WordView.view 3238 run.a.frames (Word.execute callerFront source).machine q = SPromote.WordView.view 3238 run.a.frames (Word.execute callerFront target).machine q

 theorem caller_front (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (pair : Pair run 2127 source target) (tail : Tail run code source) (nonzero : source.machine.x 11 ≠ 0) :
    ∃ rest, CallerFrontResult run code source target rest := by
  have initial := gate_initial run source target pair
  have targetNonzero : target.machine.x 11 ≠ 0 := by rw [←initial.2 11 (by decide)]; exact nonzero
  have ll := caller_front_located SShape.shapedImage caller_in_source SShape.DecodeFacts.instruction_count source
    (by rw [source_input run 2127 source target pair]; exact pair.sourcePC) nonzero
  have rl := caller_front_located localImage caller_in_target local_instruction_count target
    (by rw [target_input run 2127 source target pair]; exact pair.targetPC) targetNonzero
  obtain ⟨rest,split,next,_⟩ := Tail.consume run code callerFront source tail ll.1
  have memory := readonly_pair run.a callerFront source target (by decide +kernel) pair.memory
  refine ⟨rest,split,next,ll.1,rl.1,noAccess_safe callerFront (by decide +kernel) target,
    initial.1.after run source target _ _ ll.1 rl.1 memory,
    roots_kept run.a callerFront source target initial.2 (by decide +kernel),?_,?_,?_⟩
  · rw [source_input run 2127 source target pair] at ll; exact ll.2
  · rw [target_input run 2127 source target pair] at rl; exact rl.2
  · intro q member
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · have equal : (Word.execute callerFront source).machine.x 3 = (Word.execute callerFront target).machine.x 3 := by
        rw [(caller_front_fields source).1,(caller_front_fields target).1,initial.2 9 (by decide),initial.2 11 (by decide)]
      exact (SPromote.WordView.register 3238 run.a.frames _ 3).trans (equal.trans (SPromote.WordView.register 3238 run.a.frames _ 3).symm)
    · have equal : (Word.execute callerFront source).machine.x 4 = (Word.execute callerFront target).machine.x 4 := by
        rw [(caller_front_fields source).2,(caller_front_fields target).2,initial.2 11 (by decide)]
      exact (SPromote.WordView.register 3238 run.a.frames _ 4).trans (equal.trans (SPromote.WordView.register 3238 run.a.frames _ 4).symm)

#print axioms caller_front
end SDscan.Split.HelperIdent.Contextual
