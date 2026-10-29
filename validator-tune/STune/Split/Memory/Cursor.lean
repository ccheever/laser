import STune.Split.Memory.Semantic
import STune.Split.Memory.Blocks

/-!
[inferred] The cursor combines an actual executed source prefix with its
checked local scalar snapshot. No other tune row supplies its machine facts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — carry the independent memory invariant over actual prefixes.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def AllChecked : Prop := ∀ number, number < 964 → Metadata.check (proposal.blocks[number]?.getD default) = true

structure Cursor (run : Run) (source target : FragmentV1Machine.State) where
  number : Nat
  numberBound : number < 964
  block : Block
  found : proposal.blocks[number]? = some block
  checked : Metadata.check block = true
  offset : Nat
  offsetBound : offset < block.stop-block.start
  before : ScalarReplay.Snapshot
  ran : Metadata.tracePrefix block offset = some before
  machine : Machine run (block.start+offset) source target
  meaning : Boundary.Meaning run.a.frames run.a.imageBase (ScalarReplay.interpret before) source.machine target.machine

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

theorem bounds (cursor : Cursor run source target) :
    cursor.block.start < cursor.block.stop ∧ cursor.block.stop ≤ 6027 ∧ cursor.block.start+cursor.offset < 6027 := by
  have shape := Blocks.shape cursor.number cursor.numberBound cursor.block cursor.found
  exact ⟨shape.1,shape.2.1,by have := cursor.offsetBound; omega⟩

theorem internal (cursor : Cursor run source target) (earlier : cursor.offset+1 < cursor.block.stop-cursor.block.start) :
    Checker.internal (Certificate.source (cursor.block.start+cursor.offset)) = true := by
  apply (Blocks.shape cursor.number cursor.numberBound cursor.block cursor.found).2.2
  omega

theorem symbolic (cursor : Cursor run source target) :
    ∃ after result,
      Metadata.step (cursor.block.start+cursor.offset) cursor.before = some after ∧
      Metadata.tracePrefix cursor.block (cursor.offset+1) = some after ∧
      Metadata.forms (cursor.block.start+cursor.offset) = true ∧
      Metadata.loadStable (cursor.block.start+cursor.offset) (ScalarReplay.interpret cursor.before) = true ∧
      Metadata.guardForm (Certificate.source (cursor.block.start+cursor.offset)) (ScalarReplay.interpret cursor.before).source = true ∧
      (Certificate.selected (cursor.block.start+cursor.offset)).toList.all
        (fun word => Metadata.guardForm word (ScalarReplay.interpret cursor.before).target) = true ∧
      Symbolic.step (cursor.block.start+cursor.offset) (ScalarReplay.interpret cursor.before) = some result ∧
      after = ScalarReplay.snapshot result := by
  obtain ⟨after,step,advanced⟩ := Checked.next cursor.block cursor.offset cursor.offsetBound cursor.before cursor.ran cursor.checked
  obtain ⟨result,forms,stable,leftGuard,rightGuards,symbolic,snapshot⟩ := Checked.step _ _ _ step
  exact ⟨after,result,step,advanced,forms,stable,leftGuard,rightGuards,symbolic,snapshot⟩

theorem advance (all : AllChecked) (cursor : Cursor run source target)
    (after : ScalarReplay.Snapshot) (advanced : Metadata.tracePrefix cursor.block (cursor.offset+1) = some after)
    (next : Nat) (nextBound : next < 6027)
    (actual : (Word.exec (Certificate.source (cursor.block.start+cursor.offset)) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next))
    (mapped : (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next))
    (member : next ∈ (ScalarReplay.site (cursor.block.start+cursor.offset)).next)
    (bytes : Bytes.Related run.a (Word.exec (Certificate.source (cursor.block.start+cursor.offset)) source)
      (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target))
    (links : Links.Related run (Word.exec (Certificate.source (cursor.block.start+cursor.offset)) source)
      (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target))
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase (ScalarReplay.interpret after)
      (Arm64.exec (Certificate.source (cursor.block.start+cursor.offset)) source.machine)
      (nextMachine (Certificate.selected (cursor.block.start+cursor.offset)) target.machine)) :
    Nonempty (Cursor run (Word.exec (Certificate.source (cursor.block.start+cursor.offset)) source)
      (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target)) := by
  have bound := cursor.bounds.2.2
  obtain ⟨leftBase,rightBase,stack⟩ := cursor.machine.reserved bound
  have targetMachine : (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target).machine =
      nextMachine (Certificate.selected (cursor.block.start+cursor.offset)) target.machine := by
    cases Certificate.selected (cursor.block.start+cursor.offset) <;> rfl
  rw [←targetMachine] at meaning
  let machine : Machine run next (Word.exec (Certificate.source (cursor.block.start+cursor.offset)) source)
      (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target) :=
    ⟨actual,mapped,leftBase,rightBase,stack,bytes,links⟩
  by_cases earlier : cursor.offset+1 < cursor.block.stop-cursor.block.start
  · have nextEq := (Internal.next run _ next source target bound nextBound cursor.machine (cursor.internal earlier) actual).1
    have coordinate : cursor.block.start+(cursor.offset+1) = next := by omega
    refine ⟨⟨cursor.number,cursor.numberBound,cursor.block,cursor.found,cursor.checked,cursor.offset+1,earlier,after,advanced,?_,meaning⟩⟩
    rw [coordinate]
    exact machine
  · have endOffset : cursor.offset+1 = cursor.block.stop-cursor.block.start := by have := cursor.offsetBound; omega
    have last : cursor.block.start+cursor.offset = cursor.block.stop-1 := by have := cursor.bounds.1; omega
    obtain ⟨final,ran,output⟩ := Checked.whole cursor.block cursor.checked
    have same : after = final := by rw [endOffset] at advanced; exact Option.some.inj (advanced.symm.trans ran)
    rw [←same] at output
    rw [last] at member
    obtain ⟨block,number,numberBound,found,start,find⟩ := Blocks.successor cursor.block _ output next member
    have checked : Metadata.check block = true := by simpa only [found,Option.getD_some] using all number numberBound
    have boundary := Boundary.output run.a.frames run.a.imageBase cursor.block block (ScalarReplay.interpret after)
      _ _ meaning output (by rw [start]; exact member) (by simpa only [start] using find) (Checked.claims block checked)
    have newMeaning := Boundary.snapshot run.a.frames run.a.imageBase (ScalarReplay.initial block) _ _
      (Boundary.initial run.a.frames run.a.imageBase block _ _ boundary.1 stack boundary.2)
    have blockBounds := Blocks.shape number numberBound block found
    refine ⟨⟨number,numberBound,block,found,checked,0,by omega,
      ScalarReplay.snapshot (ScalarReplay.initial block),rfl,?_,newMeaning⟩⟩
    simpa only [Nat.add_zero,start] using machine

end Cursor

end STune.Split.Memory
