import S6.LexSpans.RangeJoint
import S6.LexSpans.CopySource
import Validator.Showcase.LexerCore.RootSnapshot.SavedResources

/-!
[inferred] Instantiate the shared range bridge at the frozen saved-copy loop.
Its invariant carries the charged live stack, copied prefix, real source State
and complete byte/init correspondence. Each body supplies both actual stores.
-- @ref LLP 0002.003.001#8-the-s6-pilot — close the snapshot range at the real source entry.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyRange : RootRangeCode where
  cursor := "$rangeCursor170"
  start := "$rangeStart168"
  finish := "$rangeEnd169"
  index := "j@6629"
  ann := RootSplit.Snapshot.copyAnn
  body := RootSplit.Snapshot.copyBody
  invariantSite := match RootSplit.Snapshot.copyAnn.invariants with | first::_ => first.site | [] => ⟨"",0,0,[]⟩
  invariants := by rfl
  rank := by rfl
  iteration := by rfl
  checks := by rfl
  extra := by rfl
  indexDecl := by rfl
  cursorDecl := by rfl

def copyProtected : List Name := RootSplit.Structural.keep ++ ["$rangeCursor170","$rangeStart168","$rangeEnd169"]

structure CopyPair (a : EntryInput) (current : LexState) (count : Nat) (c : Config) (source : Scope) (i : Nat) : Prop where
  view : RootView a c source current count
  stack : IndentStack a c a.scratch count current.base
  copied : RootSplit.Snapshot.CopiedPrefix a c i
  inputs : Inputs c (copyRange.inputs 0 i count)

variable {c t : Config} {s : Scope} {current : LexState}

theorem copy_pair_local (pair : CopyPair a current count c s i) (path : RootSplit.Path a c t)
    (effect : Hoare.CoreRules.LocalEffect c.frame copyProtected c.state t.state) :
    CopyPair a current count t s i := by
  have frame := path.effect.1
  have callers := path.effect.2.1
  have read : Hoare.CoreRules.ReadEffect RootPhysical.keep c.frame c.state t.state :=
    RootPhysical.restrict_read_effect (Hoare.CoreRules.ReadEffect.localUpdate effect) (by simp [RootPhysical.keep,copyProtected,RootSplit.Structural.keep,LexState.names])
  refine ⟨pair.view.read frame callers read,
    RootPhysical.indent_same pair.stack effect.2.1 effect.2.2.1,?_,?_⟩
  · simpa only [RootSplit.Snapshot.CopiedPrefix,LevelPrefix,Initialized,levelIndent,effect.2.1,effect.2.2.1] using pair.copied
  · intro nv member
    rw [frame,effect.2.2.2.2.2 nv.1 (by
      simp only [copyRange,RootRangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [copyProtected])]
    exact pair.inputs nv member

end S6.LexSpans
