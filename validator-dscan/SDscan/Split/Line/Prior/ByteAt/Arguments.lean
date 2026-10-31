import SDscan.Split.Line.Prior.ByteAt.Reached

/-! [inferred] Safe byte-at loads require the caller's actual argument homes
to be initialized. Its own LR spill cannot initialize either descriptor word.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover real callee arguments before applying sentinel bounds.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem load_initialized (state : FragmentV1Machine.State) (frame : Addr) (base : state.machine.x 6 = frame)
    (rt : Reg) (offset : Nat)
    (safe : ∀ event ∈ Lower.accesses (.memory true .x rt 6 (.offset (BitVec.ofNat 64 offset))) state.machine,
      AccessAllowed state event) : state.initialized (frame+BitVec.ofNat 64 offset) = true := by
  let event : Lower.Access := ⟨true,state.machine.readX 6 true+BitVec.ofNat 64 offset,8⟩
  have permission := safe event (by change event ∈ [event]; simp)
  obtain ⟨_nowrap,_region,_member,_regionWrap,_lower,_upper,initialized⟩ := permission
  have first := initialized 0 (by change 0 < 8; decide)
  simpa +decide [event,State.readX,base] using first

theorem saved_ghost (run : Run 3) (state : FragmentV1Machine.State) (base : state.machine.x 6 = run.a.frames)
    (offset : Nat) (member : offset ∈ [2272,2280]) :
    (Word.exec (atWord 0) state).initialized (run.a.frames+BitVec.ofNat 64 offset) =
      state.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
  have facts : offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ≠ 2808 := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> decide
  let slot : Fin 3238 := ⟨351,by decide⟩
  have outside := direct_store_scope run.a.frames state.machine 30 slot base run.entry.frameNoWrap [offset]
    (fun home present => by cases List.mem_singleton.mp present; exact facts.1)
    (fun home present => by cases List.mem_singleton.mp present; exact facts.2.1)
    (by simpa [slot] using facts.2.2.symm)
  have framed := protected_byte run.a.frames [offset] (atWord 0) state outside offset (by simp) 0 (by decide)
  simpa only [BitVec.add_zero] using framed.2

theorem head_ghost (state : FragmentV1Machine.State) (count : Nat) (member : count ∈ [2,6]) :
    (Word.execute (atHead.take count) state).initialized = (Word.exec (atWord 0) state).initialized := by
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  all_goals
    funext address
    simp +decide [atHead,atCode,atWord,Word.execute,Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores]

theorem capacity_initialized (run : Run 3) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (safe : Word.Safe atHead state) :
    state.initialized (run.a.frames+2280) = true := by
  let before := Word.execute (atHead.take 2) state
  have keep : before.machine.x 6 = state.machine.x 6 := SClean.RegisterPath.execute _ 6 state (by decide +kernel)
  have loadSafe : ∀ event ∈ Lower.accesses (.memory true .x 12 6 (.offset 2280)) before.machine,
      AccessAllowed before event := safe.2.2.1
  have initialized := load_initialized before run.a.frames (keep.trans base) 12 2280 loadSafe
  rw [head_ghost state 2 (by simp),saved_ghost run state base 2280 (by simp)] at initialized
  exact initialized

theorem source_initialized (run : Run 3) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames)
    (safe : Word.Safe atRead (Word.execute atHead state)) :
    state.initialized (run.a.frames+2272) = true := by
  have keep : (Word.execute atHead state).machine.x 6 = state.machine.x 6 :=
    SClean.RegisterPath.execute _ 6 state (by decide +kernel)
  have loadSafe : ∀ event ∈ Lower.accesses (.memory true .x 1 6 (.offset 2272))
      (Word.execute atHead state).machine, AccessAllowed (Word.execute atHead state) event := safe.1
  have initialized := load_initialized (Word.execute atHead state) run.a.frames (keep.trans base) 1 2272 loadSafe
  have all : atHead.take 6 = atHead := by decide +kernel
  rw [←all,head_ghost state 6 (by simp),saved_ghost run state base 2272 (by simp)] at initialized
  exact initialized

#print axioms capacity_initialized
#print axioms source_initialized
end SDscan.Split.Line.Prior.ByteAt
