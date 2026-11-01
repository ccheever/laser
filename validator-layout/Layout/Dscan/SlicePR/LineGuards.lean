import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Line.Local
import SDscan.Split.Line.Setup
import SDscan.Split.Bridge.PolicyAdapters

/-! [inferred] Full-byte read domains on every repeated native Line block.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — include every Q-load interior and the descriptor setup.
-/
namespace Layout.Dscan.SlicePR.LineReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem no_access_guard (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (empty : ∀ i ∈ code, ∀ raw, Lower.accesses i raw = []) : PolicyPath (ReadGuard a) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    refine ⟨?_,ih _ (fun j member => empty j (List.mem_cons_of_mem i member))⟩
    intro size rt rn mode actual
    subst i
    have impossible := empty (.memory true size rt rn mode) (List.mem_cons_self ..) s.machine
    contradiction

theorem gather_guard (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (s : FragmentV1Machine.State)
    (cursor : Nat) (inside : cursor ≤ a.n) (pointer : s.machine.x 1 = a.source)
    (position : s.machine.x 13 = BitVec.ofNat 64 cursor) : PolicyPath (ReadGuard a) gather s := by
  change PolicyPath (ReadGuard a) (instruction 2::instruction 3::[instruction 4,instruction 5,instruction 6]) s
  refine ⟨?_,?_,?_⟩
  · exact (no_access_guard a [instruction 2] s (by intro i member raw; cases List.mem_singleton.mp member; rfl)).1
  · let next := Word.exec (instruction 2) s
    have produced : next.machine.readX 8 true = a.source+BitVec.ofNat 64 cursor := by
      simp +decide [next,Word.exec,instruction,gapCode,Arm64.execAdd,Arm64.State.read,
        Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
        Arm64.operand,Arm64.shift,Lower.add_value,pointer,position]
    intro size rt rn mode actual _ordinary byte small
    have equal : (.memory true .q 0 8 (.offset 0) : Instr) = .memory true size rt rn mode := actual
    cases equal
    apply read_of_kept
    change KeptDomain a (next.machine.readX 8 true+0+BitVec.ofNat 64 byte)
    rw [produced]
    have addressEq : a.source+BitVec.ofNat 64 cursor+0+BitVec.ofNat 64 byte =
        a.source+BitVec.ofNat 64 (cursor+byte) := by bv_omega
    rw [addressEq]
    exact source_domain a memory contract frameWrap _ (by change byte < 16 at small; omega)
  · apply no_access_guard
    intro i member raw
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl

theorem miss_guard (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (s : FragmentV1Machine.State)
    (cursor : Nat) (inside : cursor ≤ a.n) (pointer : s.machine.x 1 = a.source)
    (position : s.machine.x 13 = BitVec.ofNat 64 cursor) : PolicyPath (ReadGuard a) miss s := by
  rw [miss,policyPath_append]
  refine ⟨gather_guard a memory contract frameWrap s cursor inside pointer position,?_⟩
  apply no_access_guard
  intro i member raw
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl <;> rfl

theorem hit_guard (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (s : FragmentV1Machine.State)
    (cursor : Nat) (inside : cursor ≤ a.n) (pointer : s.machine.x 1 = a.source)
    (position : s.machine.x 13 = BitVec.ofNat 64 cursor) : PolicyPath (ReadGuard a) hit s := by
  rw [hit,policyPath_append]
  refine ⟨gather_guard a memory contract frameWrap s cursor inside pointer position,?_⟩
  apply no_access_guard
  intro i member raw
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

theorem loop_guard (blocks : Nat) (a : EntryInput) (entryMemory : Mem) (contract : InputContract lexerS3 a entryMemory)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (memory : Mem) (result : Nat)
    (resultBound : result ≤ a.n) (_found : ScanSpec.byteAt memory a.source result = 10)
    (state : FragmentV1Machine.State) (area : SourceArea a state) (start : Nat)
    (inside : start ≤ result) (count : (result-start)/16 = blocks)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory a.source i ≠ 10)
    (bytes : state.machine.mem = memory) (pointer : state.machine.x 1 = a.source)
    (cursor : state.machine.x 13 = BitVec.ofNat 64 start)
    (constant : state.machine.v 1 = Showcase.splat 10) : PolicyPath (ReadGuard a) (loopCode blocks) state := by
  induction blocks generalizing state start with
  | zero => exact hit_guard a entryMemory contract frameWrap state start (by omega) pointer cursor
  | succ blocks ih =>
    have advance : start+16 ≤ result := by omega
    have addressEq : Line.address state.machine = a.source+BitVec.ofNat 64 start := by rw [Line.address,pointer,cursor]
    have empty : mask state.machine.mem (address state.machine) = 0 := by
      rw [bytes,addressEq]
      apply (mask_zero _ _).mpr
      intro i hi
      have kept := before (start+i) (by omega) (by omega)
      simpa only [ScanSpec.byteAt,BitVec.ofNat_add,BitVec.add_assoc] using kept
    rw [loopCode,policyPath_append]
    refine ⟨miss_guard a entryMemory contract frameWrap state start (by omega) pointer cursor,?_⟩
    let next := Word.execute miss state
    have raw : next.machine = calculate miss state.machine := execute_calculate miss state
    have framed := code_frame miss (fun i member => gap_frame i (miss_member i member)) state.machine
    have repeated := miss_constant state.machine constant empty
    have nextCursor : next.machine.x 13 = BitVec.ofNat 64 (start+16) := by
      rw [raw,miss_result state.machine constant empty]
      simp +decide [gathered,Arm64.State.writeX,Arm64.State.writeV,cursor,BitVec.ofNat_add]
    have nextBytes : next.machine.mem = memory := by rw [raw,framed.1,bytes]
    have nextPointer : next.machine.x 1 = a.source := by rw [raw,repeated.2,pointer]
    have nextConstant : next.machine.v 1 = Showcase.splat 10 := by rw [raw,repeated.1]
    exact ih next (area.execute a state miss) (start+16) advance (by omega)
      (fun i lo hi => before i (by omega) hi) nextBytes nextPointer nextCursor nextConstant


theorem setup_guard (a : EntryInput) (s : FragmentV1Machine.State)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (base : s.machine.x 6 = a.frames) :
    PolicyPath (ReadGuard a) setup s := by
  change PolicyPath (ReadGuard a) [.branch false 17136,instruction 0,instruction 1] s
  refine ⟨?_,?_,?_⟩
  · exact (no_access_guard a [.branch false 17136] s (by intro i member raw; cases List.mem_singleton.mp member; rfl)).1
  · intro size rt rn mode actual _ordinary byte small
    have equal : (.memory true .x 1 6 (.offset 19616) : Instr) = .memory true size rt rn mode := actual
    cases equal
    apply read_of_kept
    have kept := frame_domain a frameWrap ⟨2452,by decide⟩ (by decide +kernel) byte small
    simpa [Word.exec,Arm64.exec,Arm64.address,Arm64.State.readX,base] using kept
  · apply no_access_guard
    intro i member raw
    cases List.mem_singleton.mp member
    rfl

#print axioms loop_guard
end Layout.Dscan.SlicePR.LineReads
