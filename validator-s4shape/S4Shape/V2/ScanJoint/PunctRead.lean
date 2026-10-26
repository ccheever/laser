import S4Shape.V2.ScanJoint.PunctReadCode
import S4Shape.V2.ScanJoint.ReadPair
import S4Shape.V2.ScanJoint.Slash

-- @ref LLP 0002.003#118-s4-the-route — carry actual paired punctuation arguments and initialized lookahead to the literal punct call.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScanSplit.IdentPunct (pickFirst pickSecond)
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def punctCallPair (variant : Bool) := pickFirst (punctCallCheck variant)
def punctCheckPair (variant : Bool) := pickSecond (punctCallCheck variant)
def punctCall (variant : Bool) := pickFirst (punctCallPair variant)
def punctResult (variant : Bool) := pickSecond (punctCallPair variant)
def punctCallRest (variant : Bool) (o : ScanProgress.Origin) (b : BodyPoint o) :=
  .stmt (punctResult variant) :: .stmt (punctCheckPair variant) :: .stmt (punctLast variant) :: commitRest variant o b

structure PunctCallPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (p : RoutedPoint o b r) (q : PunctPoint o b r p) where
  frozen : Config
  variant : Config
  right : BitVec 8
  path : PairedPath o q.frozen q.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenArgs : Inputs frozen (punctArguments false (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) right)
  variantArgs : Inputs variant (punctArguments true (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) right)
  look : right = if b.cursor+1 < o.finish then b.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) else 0
  frozenTodo : frozen.todo = .stmt (punctCall false) :: punctCallRest false o b
  variantTodo : variant.todo = .stmt (punctCall true) :: punctCallRest true o b

theorem punct_read (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (q : PunctPoint o b r p) : Nonempty (PunctCallPoint o b r p q) := by
  let restF := .stmt (punctLast false) :: commitRest false o b
  let restV := .stmt (punctLast true) :: commitRest true o b
  let f1 := {q.frozen with todo := .stmt (punctFirst false) :: restF}
  let v1 := {q.variant with todo := .stmt (punctFirst true) :: restV}
  have p1 : PairedPath o q.frozen q.variant f1 v1 := seq_pair o q.frozen q.variant
    (by change q.frozen.todo = .stmt (punctBody false) :: _; exact q.frozenTodo)
    (by change q.variant.todo = .stmt (punctBody true) :: _; exact q.variantTodo)
  let f2 := {q.frozen with todo := .stmt (punctArgs false) :: .stmt (punctCallCheck false) :: restF}
  let v2 := {q.variant with todo := .stmt (punctArgs true) :: .stmt (punctCallCheck true) :: restV}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputF : Inputs f2 (punctInput byte b.cursor o.finish) := by
    intro nv member
    simp only [punctInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact q.frozenReads _ (by simp [carry,byte])
    · exact frozen_state_inputs q.sync _ (by simp)
    · exact q.sync.endRead _ (by simp)
  have inputV : Inputs v2 (punctInput byte b.cursor o.finish) := by
    intro nv member
    simp only [punctInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact q.variantReads _ (by simp [carry,byte])
    · exact q.sync.cursorRead _ (by simp)
    · exact q.sync.header_inputs _ (by simp)
  have hn : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  obtain ⟨outF,execF,readsF⟩ := punct_arguments_certificate false o.af q.frozen.state.mem b.cursor o.finish byte
    b.inside q.sync.finish_bound hn
  obtain ⟨outV,execV,readsV⟩ := punct_arguments_certificate true o.av q.variant.state.mem b.cursor o.finish byte
    b.inside (by simpa only [o.same.2.2.2.2.1] using q.sync.finish_bound)
    (by simpa only [o.same.2.2.2.2.1] using hn)
  obtain ⟨f,v,p3,s3,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := read_pair
    (q.sync.with_todo f2.todo v2.todo) (fun _ h => List.mem_append_left _ h)
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl execF execV
  let right := if b.cursor+1 < o.finish then q.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) else 0
  have rightEq : (if b.cursor+1 < o.finish then q.variant.state.mem (o.av.source+BitVec.ofNat 64 (b.cursor+1)) else 0) = right := by
    dsimp [right]
    split
    · exact (q.sync.source_bytes (b.cursor+1) (by have := q.sync.finish_bound; omega)).1.symm
    · rfl
  have argsF : Inputs f (punctArguments false byte right) := inputs_of_agrees agreeF readsF
  have argsV : Inputs v (punctArguments true byte right) := by
    rw [← rightEq]
    exact inputs_of_agrees agreeV readsV
  let f4 := {f with todo := .stmt (punctCallPair false) :: .stmt (punctCheckPair false) :: restF}
  let v4 := {v with todo := .stmt (punctCallPair true) :: .stmt (punctCheckPair true) :: restV}
  have p4 : PairedPath o f v f4 v4 := seq_pair o f v todoF todoV
  let cf := {f with todo := .stmt (punctCall false) :: punctCallRest false o b}
  let cv := {v with todo := .stmt (punctCall true) :: punctCallRest true o b}
  have p5 : PairedPath o f4 v4 cf cv := seq_pair o f4 v4 rfl rfl
  have look : right = if b.cursor+1 < o.finish then b.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) else 0 := by
    dsimp [right]
    split
    · have bound : b.cursor+1 < o.af.n+64 := by have := b.inside; have := q.sync.finish_bound; omega
      exact (checkpoint_source q.sync (b.cursor+1) bound).trans (checkpoint_source b.sync (b.cursor+1) bound).symm
    · rfl
  exact ⟨⟨cf,cv,right,p1.trans (p2.trans (p3.trans (p4.trans p5))),s3.with_todo cf.todo cv.todo,
    carry_preserved q.frozenReads keepF,carry_preserved q.variantReads keepV,argsF,argsV,look,rfl,rfl⟩⟩

#print axioms punct_read
end S4Shape.V2.ScanJoint.Identifier
