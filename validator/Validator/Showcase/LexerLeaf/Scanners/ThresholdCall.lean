import Validator.Showcase.LexerLeaf.Scanners.ReadCall
import Validator.Showcase.LexerLeaf.Simple.ThresholdDigit

/-!
[inferred] Numeric scans inherit the immutable pool and prepare a fresh threshold helper.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — threshold summaries for the remaining numeric proof.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {i : BitVec 64} {dst : Name}

def thresholdFrame (k : Nat) (buffers : List Buffer) : Frame :=
  ⟨"threshold_digit",[⟨⟨"i@265",.int .w64 .unsigned .size,"i@265"⟩,k,k⟩,
    ⟨⟨"$thresholdNumericDigit0",.int .w8 .unsigned .machine,"$thresholdNumericDigit0"⟩,k+1,k+1⟩],buffers,[.int .w8 .unsigned .machine]⟩

def thresholdCallee (c : Config) (dst : Name) (i : BitVec 64) : Config :=
  {state := ({c.state with nextCell := c.state.nextCell+2}).setCell c.state.nextCell (.bits .w64 i)
   frame := thresholdFrame c.state.nextCell (c.frame.buffers.filter (·.role == .constant))
   todo := []
   callers := ⟨c.frame,c.todo,[dst]⟩::c.callers}

theorem threshold_allocate (s : State) : allocateFrame LaserFragment.fn_937 s =
    .ok (thresholdFrame s.nextCell [],{s with nextCell := s.nextCell+2}) := rfl

theorem find_filter_preserves {α : Type} (xs : List α) (test keep : α → Bool) (b : α)
    (found : xs.find? test = some b) (retained : keep b = true) : (xs.filter keep).find? test = some b := by
  induction xs with
  | nil => simp at found
  | cons x xs ih =>
    cases ht : test x
    · have rest : xs.find? test = some b := by simpa only [List.find?,ht] using found
      cases hk : keep x <;> simp [List.filter,hk,List.find?,ht,ih rest]
    · have same : x = b := by simpa only [List.find?,ht,Option.some.injEq] using found
      subst b
      simp [List.filter,retained,List.find?,ht]

theorem threshold_pool (pool : Pool a c) : Pool a (thresholdCallee c dst i) := by
  obtain ⟨context,placement,hplacement,hname,hbuffer⟩ := pool
  refine ⟨?_,placement,hplacement,hname,?_⟩
  · apply context_restrict (t := thresholdCallee c dst i) context rfl rfl
    · apply nodup_distinct
      exact (distinct_nodup context.2.1).sublist (List.Sublist.map _ List.filter_sublist)
    · intro b hb
      exact (List.mem_filter.mp hb).1
  · have found : c.frame.buffers.find? (·.name == "$threshold") =
        some ⟨"$threshold","$threshold",.constant,placement.base,309,"u8",false⟩ := by
      cases he : c.frame.buffers.find? (·.name == "$threshold") <;> simp_all [Frame.buffer,Option.toExcept]
    have kept := find_filter_preserves c.frame.buffers (·.name == "$threshold") (·.role == .constant) _ found (by rfl)
    simp only [thresholdCallee,thresholdFrame,Frame.buffer,kept,Option.toExcept]

theorem threshold_inputs (c : Config) (dst : Name) (i : BitVec 64) :
    Inputs (thresholdCallee c dst i) [("i@265",.bits .w64 i)] := by
  intro pair hp
  have he := List.mem_singleton.mp hp
  subst pair
  simp [thresholdCallee,thresholdFrame,Frame.read,Frame.binding,List.find?,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem threshold_ready (live : Live c) : FrameReady LaserFragment.fn_937 (thresholdCallee c dst i) := by
  refine ⟨rfl,rfl,rfl,?_,?_,?_,?_,?_,?_,?_⟩
  · simp [CellDistinct,thresholdCallee,thresholdFrame] <;> omega
  · intro b hb
    change b ∈ (thresholdFrame c.state.nextCell _).bindings at hb
    simp only [thresholdFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl|rfl
    all_goals
      refine ⟨by dsimp [thresholdCallee,State.setCell]; omega,by dsimp [thresholdCallee,State.setCell]; omega,?_⟩
      intro v hv
      simp (disch := omega) [thresholdCallee,State.setCell,live.fresh,Ty.accepts] at hv ⊢
      all_goals cases hv; rfl
  · intro b hb d hd
    change b ∈ (thresholdFrame c.state.nextCell _).bindings at hb
    change d ∈ (thresholdFrame c.state.nextCell _).bindings at hd
    simp only [thresholdFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb hd
    rcases hb with rfl|rfl <;> rcases hd with rfl|rfl <;> simp <;> omega
  · intro name hn
    change name ∈ ["i@265"] at hn
    have he := List.mem_singleton.mp hn
    subst name
    exact ⟨.bits .w64 i,threshold_inputs c dst i ("i@265",.bits .w64 i) (by simp)⟩
  · intro b hb hn
    change b ∈ (thresholdFrame c.state.nextCell _).bindings at hb
    change b.decl.name ∉ ["i@265"] at hn
    simp only [thresholdFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl|rfl <;> simp (disch := omega) [thresholdCallee,State.setCell,live.fresh] at hn ⊢
  · intro cell hc
    change c.state.nextCell+2 ≤ cell at hc
    simp [thresholdCallee,State.setCell,show cell ≠ c.state.nextCell from by omega,live.fresh cell (by omega)]
  · intro caller hc
    change caller ∈ ⟨c.frame,c.todo,[dst]⟩::c.callers at hc
    rcases List.mem_cons.mp hc with rfl|hc
    · exact live.rank
    · exact live.ranks caller hc

#print axioms threshold_ready
end Validator.Showcase.FragmentV1.Lexer.Scanners
