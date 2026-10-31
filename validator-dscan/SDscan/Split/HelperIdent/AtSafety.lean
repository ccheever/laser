import SDscan.Split.HelperIdent.AtLocated
import SPromote.CopySafety

/-! [inferred] The byte helper is safe from initialized argument homes and
canonical source permission. Its saved LR and result are initialized by its
own stores; no stale private-cell contents are assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain every actual initialized-read obligation.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure AtResources (a : EntryInput) (s : FragmentV1Machine.State) : Prop where
  base : s.machine.x 6 = a.frames
  region : Recipe.frameRegion lexerS3 a ∈ s.entry.regions
  nowrap : a.frames.toNat+25904 ≤ 2^64
  small : a.n+64 < 2^64
  available : SourceAvailable a s
  initialized : ∀ offset ∈ [2224,2280], SlotInitialized s (a.frames+BitVec.ofNat 64 offset)
  sourceInitialized : atInside s.machine = true → SlotInitialized s (a.frames+2272)
  capacity : atCapacity s.machine = BitVec.ofNat 64 (a.n+64)
  source : atInside s.machine = true → atSource s.machine = a.source

def atHeadCopies : List (Copy 3238) := [.store 30 351,.load 9 278,.load 12 285,.move 1 12]
def atTailCopies : List (Copy 3238) := [.move 0 10,.store 10 286]

theorem at_head_copy_code : atHead = atHeadCopies.map Copy.instruction ++ atHead.drop 4 := by decide +kernel
theorem at_tail_copy_code : atTail = atTailCopies.map Copy.instruction ++ [.branch false (4#64)] ++
    [.memory true .x (30#5) (6#5) (.offset (2808#64))] ++ [.branchReg (30#5) true] := by decide +kernel

 theorem at_head_safe (a : EntryInput) (s : FragmentV1Machine.State) (r : AtResources a s) : Word.Safe atHead s := by
  rw [at_head_copy_code,Word.safe_append]
  refine ⟨SPromote.CopySafety.execute_safe lexerS3 a s atHeadCopies r.base r.region r.nowrap (by decide) (by decide +kernel) ?_,
    noAccess_safe _ (by decide +kernel) _⟩
  intro operation member
  simp only [atHeadCopies,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · trivial
  · exact r.initialized 2224 (by simp)
  · exact r.initialized 2280 (by simp)
  · trivial

 theorem at_lr_initialized (a : EntryInput) (s : FragmentV1Machine.State) (r : AtResources a s) :
    SlotInitialized (Word.execute atHead s) (a.frames+2808) := by
  rw [at_head_copy_code,Word.execute_append]
  have saved := SPromote.CopySafety.spill_sequence_initializes a.frames s atHeadCopies 30 (351 : Fin 3238)
    (by decide +kernel) r.base (by simp [atHeadCopies])
  intro byte bound
  exact Word.execute_initialized _ _ _ (saved byte bound)

 theorem at_read_safe (a : EntryInput) (s : FragmentV1Machine.State) (r : AtResources a s) (inside : atInside s.machine = true) :
    Word.Safe atRead (Word.execute atHead s) := by
  let head := Word.execute atHead s
  have fields := at_head_fields s.machine (by rw [r.base]; exact r.nowrap)
  have six : head.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact ((fields.1 6).trans (by simp [show (6 : Fin 31).val = 6 from rfl])).trans r.base
  have nine : head.machine.x 9 = atIndex s.machine := by
    rw [Word.execute_machine]
    exact (fields.1 9).trans (by simp [show (9 : Fin 31).val = 9 from rfl])
  have sourceHome : head.machine.mem.readLE (head.machine.x 6+2272) 8 = a.source := by
    rw [Word.execute_machine,fields.2.1]
    have source := frame_read_2808 s.machine (by rw [r.base]; exact r.nowrap) 2272 (by simp)
    simp only [show (2272 : Nat) ≠ 2808 by decide,↓reduceIte] at source
    rw [show (Lower.execList atHead s.machine).x 6 = s.machine.x 6 from (fields.1 6).trans (by simp [show (6 : Fin 31).val = 6 from rfl])]
    exact source.trans (r.source inside)
  have code : atRead = [.memory true .x (1#5) (6#5) (.offset (2272#64)),
      .memory true .b (10#5) (1#5) (.reg (9#5) .uxtx 0),.branch false (8#64)] := by decide +kernel
  rw [code]
  refine ⟨?_,?_,noAccess_safe _ (by decide +kernel) _⟩
  · exact SPromote.Ghost.reload_safe lexerS3 a head 1 2272 six r.region r.nowrap (by decide)
      (fun byte bound => Word.execute_initialized atHead s _ (r.sourceInitialized inside byte bound))
  · let loaded := Word.exec (.memory true .x (1#5) (6#5) (.offset (2272#64))) head
    have pointer : loaded.machine.x 1 = a.source := by
      change (Arm64.exec (.memory true .x (1#5) (6#5) (.offset (2272#64))) head.machine).x 1 = _
      rw [load_x_state]
      simpa [State.writeX,State.readX] using sourceHome
    have cursor : loaded.machine.x 9 = atIndex s.machine := by
      change (Arm64.exec (.memory true .x (1#5) (6#5) (.offset (2272#64))) head.machine).x 9 = _
      rw [load_x_state]
      simpa [State.writeX,State.readX,show (9 : Fin 31).val = 9 from rfl] using nine
    have bound : (atIndex s.machine).toNat+1 ≤ a.n+64 := by
      simp only [atInside,decide_eq_true_eq] at inside
      rw [r.capacity,BitVec.toNat_ofNat,Nat.mod_eq_of_lt r.small] at inside
      omega
    have available := available_after a s r.available (atHead++[.memory true .x (1#5) (6#5) (.offset (2272#64))])
    rw [Word.execute_append] at available
    change SourceAvailable a loaded at available
    intro event member
    simp only [Lower.accesses,Arm64.address,State.readX,Arm64.extend,BitVec.setWidth_eq,BitVec.shiftLeft_zero,
      List.mem_singleton] at member
    subst event
    change FragmentV1Machine.AccessAllowed loaded ⟨true,loaded.machine.x 1+loaded.machine.x 9,1⟩
    rw [pointer,cursor]
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using available (atIndex s.machine).toNat 1 (by decide) bound

#print axioms at_read_safe
end SDscan.Split.HelperIdent

namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem at_tail_safe (a : EntryInput) (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames)
    (region : Recipe.frameRegion lexerS3 a ∈ s.entry.regions) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (initialized : SlotInitialized s (a.frames+2808)) : Word.Safe atTail s := by
  rw [at_tail_copy_code,Word.safe_append,Word.safe_append,Word.safe_append]
  have copies := SPromote.CopySafety.execute_safe lexerS3 a s atTailCopies base region nowrap (by decide)
    (by decide +kernel) (by intro operation member; simp [atTailCopies] at member; rcases member with rfl | rfl <;> trivial)
  have afterBase : (Word.execute (atTailCopies.map Copy.instruction++[.branch false (4#64)]) s).machine.x 6 = a.frames := by
    rw [Word.execute_append]
    change (Word.execute (atTailCopies.map Copy.instruction) s).machine.x 6 = _
    rw [Word.execute_machine,execute_base _ atTailCopies (by decide +kernel),base]
  refine ⟨⟨⟨copies,noAccess_safe _ (by decide +kernel) _⟩,?_,trivial⟩,noAccess_safe _ (by decide +kernel) _⟩
  exact SPromote.Ghost.reload_safe lexerS3 a _ 30 2808 afterBase region nowrap (by decide)
    (fun byte bound => Word.execute_initialized _ s _ (initialized byte bound))

theorem at_safe (a : EntryInput) (s : FragmentV1Machine.State) (r : AtResources a s) :
    Word.Safe (atPath (atInside s.machine)) s := by
  have head := at_head_safe a s r
  have fields := at_head_fields s.machine (by rw [r.base]; exact r.nowrap)
  have headBase : (Word.execute atHead s).machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact ((fields.1 6).trans (by simp [show (6 : Fin 31).val = 6 from rfl])).trans r.base
  have arm : Word.Safe (if atInside s.machine then atRead else atZero) (Word.execute atHead s) := by
    cases inside : atInside s.machine with
    | false => exact noAccess_safe atZero (by decide +kernel) _
    | true => exact at_read_safe a s r inside
  have tailBase : (Word.execute (atHead++(if atInside s.machine then atRead else atZero)) s).machine.x 6 = a.frames := by
    rw [Word.execute_append]
    cases inside : atInside s.machine with
    | false =>
      simp only [inside,Bool.false_eq_true,↓reduceIte]
      rw [Word.execute_machine,(at_zero_fields _).2.2.1]
      exact headBase
    | true =>
      simp only [inside,↓reduceIte]
      rw [Word.execute_machine,(at_read_fields _).2.2.1]
      exact headBase
  unfold atPath
  rw [Word.safe_append,Word.safe_append]
  refine ⟨⟨head,arm⟩,at_tail_safe a _ tailBase (by rw [Word.execute_entry]; exact r.region) r.nowrap ?_⟩
  rw [Word.execute_append]
  intro byte bound
  exact Word.execute_initialized _ _ _ (at_lr_initialized a s r byte bound)

#print axioms at_safe
end SDscan.Split.HelperIdent
