import S4Shape.V2.ScanJoint.IdentCallCode
import S4Shape.V2.ScanJoint.IdentVendor

-- @ref LLP 0002.003#118-s4-the-route — replay the direct changed ident_end call using a prepared caller relation and the closed ident refinement.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint)
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def IdentReturned (o : ScanProgress.Origin) (current : LexState) (cursor : Nat)
    (byte : BitVec 8) (bad : Nat) (restF restV : List Task) (f v : Config) : Prop :=
  ∃ next, Sync o f v current cursor ∧ Inputs f (carry byte cursor o.finish bad) ∧
    Inputs v (carry byte cursor o.finish bad) ∧
    Inputs f [("$callResult71",u64 next)] ∧ Inputs v [("$callResult71",u64 next)] ∧
    cursor < next ∧ next ≤ o.finish ∧ f.todo = restF ∧ v.todo = restV

/-- The scalar proof supplies actual arguments and caller states. Only the
prepared ident call and the resumed caller relation are assumed. -/
def IdentCalls : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
      c d restF restV,
    ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true →
    p.vendor ≤ b.cursor →
    Sync o c d b.current b.cursor →
    Inputs c (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs d (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs c [("$callArgument69",u64 b.cursor),("$callArgument70",u64 o.finish)] →
    c.todo = .stmt (identCall false) :: restF → d.todo = .stmt (identCall true) :: restV →
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_945 shapeIdent IdentPre c d,
      setup.entry.af = o.af ∧ setup.entry.av = o.av ∧
      ResumeData setup (fun _ _ _ => False) []
        (IdentReturned o b.current b.cursor (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
          (b.cursor-b.current.base+1) restF restV)

theorem direct_positive (emit : EmitRefines) (ident : IdentRefines) (emits : EmitCalls) (calls : IdentCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true)
    (le : p.vendor ≤ b.cursor) : TailResult o b r p := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  let f1 := {p.frozen with todo := .stmt (identPair false) :: .stmt (identAssign false) :: commitRest false o b}
  let v1 := {p.variant with todo := .stmt (identPair true) :: .stmt (identAssign true) :: commitRest true o b}
  have p1 : PairedPath o p.frozen p.variant f1 v1 := seq_pair o p.frozen p.variant
    (by change p.frozen.todo = .stmt (identifierArm false) :: _; simpa only [selected,ite_true] using p.frozenTodo)
    (by change p.variant.todo = .stmt (identifierArm true) :: _; simpa only [selected,ite_true] using p.variantTodo)
  let restF := .stmt (identCopy false) :: .stmt (identAssign false) :: commitRest false o b
  let restV := .stmt (identCopy true) :: .stmt (identAssign true) :: commitRest true o b
  let f2 := {p.frozen with todo := .stmt (identChoice false) :: restF}
  let v2 := {p.variant with todo := .stmt (identChoice true) :: restV}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  have inputF : Inputs f2 [("vendor@1684",u64 p.vendor),("i@1393",u64 b.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.frozenVendor _ (by simp)
    · exact frozen_state_inputs p.sync nv (List.mem_append_right _ member)
  have inputV : Inputs v2 [("vendor@1684",u64 p.vendor),("i@1393",u64 b.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.variantVendor _ (by simp)
    · exact p.sync.cursorRead nv member
  have boundV : p.vendor < 2^64 := by
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    have := p.upper
    omega
  have boundC : b.cursor < 2^64 := by
    have := p.sync.cursor_bound
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    omega
  obtain ⟨prepF,execF,testF⟩ := ident_choice_certificate false p.vendor b.cursor boundV boundC le
  obtain ⟨prepV,execV,testV⟩ := ident_choice_certificate true p.vendor b.cursor boundV boundC le
  obtain ⟨m,n,p3,s3,_,_,todoM,todoN,keepsM,keepsN⟩ := select_pair
    (p.sync.with_todo f2.todo v2.todo) protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl execF execV testF testV
  have carryM := carry_preserved p.frozenReads keepsM
  have carryN := carry_preserved p.variantReads keepsN
  let f4 := {m with todo := .stmt (identArgs false) :: .stmt (identCallTail false) :: restF}
  let v4 := {n with todo := .stmt (identArgs true) :: .stmt (identCallTail true) :: restV}
  have p4 : PairedPath o m n f4 v4 := seq_pair o m n
    (by change m.todo = .stmt (identNo false) :: _ at todoM; exact todoM)
    (by change n.todo = .stmt (identNo true) :: _ at todoN; exact todoN)
  have argsF : Inputs f4 [("i@1393",u64 b.cursor),("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact frozen_state_inputs s3 _ (by simp)
    · exact s3.endRead _ member
  have argsV : Inputs v4 [("i@1393",u64 b.cursor),("end@1289",u64 o.finish)] := s3.header_inputs
  obtain ⟨argsOutF,execF,readsF⟩ := ident_args_certificate false b.cursor o.finish
  obtain ⟨argsOutV,execV,_⟩ := ident_args_certificate true b.cursor o.finish
  obtain ⟨q,s,p5,s5,agreeF,_,todoQ,todoS,keepsQ,keepsS⟩ := scalar_pair (s3.with_todo f4.todo v4.todo) protects
    (Simple.agrees_of_inputs argsF) (Simple.agrees_of_inputs argsV) rfl rfl execF execV
  let callRestF := .stmt (identResult false) :: restF
  let callRestV := .stmt (identResult true) :: restV
  let cf := {q with todo := .stmt (identCall false) :: callRestF}
  let cv := {s with todo := .stmt (identCall true) :: callRestV}
  have p6 : PairedPath o q s cf cv := seq_pair o q s
    (by change q.todo = .stmt (identCallTail false) :: _ at todoQ; exact todoQ)
    (by change s.todo = .stmt (identCallTail true) :: _ at todoS; exact todoS)
  obtain ⟨setup,inputF,inputV,resume⟩ := calls o b r p cf cv callRestF callRestV selected le
    (s5.with_todo cf.todo cv.todo) (carry_preserved carryM keepsQ) (carry_preserved carryN keepsS)
    (inputs_of_agrees agreeF readsF) rfl rfl
  obtain ⟨x,y,p7,next,s7,carryX,carryY,resultX,resultY,advance,upper,todoX,todoY⟩ :=
    ident_call ident setup inputF inputV resume
  obtain ⟨resultOutF,execF,readF⟩ := ident_result_certificate false next
  obtain ⟨resultOutV,execV,readV⟩ := ident_result_certificate true next
  obtain ⟨a,z,p8,s8,agreeA,agreeZ,todoA,todoZ,keepsA,keepsZ⟩ := scalar_pair s7 protects
    (Simple.agrees_of_inputs resultX) (Simple.agrees_of_inputs resultY) todoX todoY execF execV
  have resultA : Inputs a [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeA _ _ readF
  have resultZ : Inputs z [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeZ _ _ readV
  obtain ⟨copyOutF,execF,readF⟩ := ident_copy_certificate false next
  obtain ⟨copyOutV,execV,readV⟩ := ident_copy_certificate true next
  obtain ⟨t,u,p9,s9,agreeT,agreeU,todoT,todoU,keepsT,keepsU⟩ := scalar_pair s8 protects
    (Simple.agrees_of_inputs resultA) (Simple.agrees_of_inputs resultZ) todoA todoZ execF execV
  have assignmentF : Inputs t [("$assignmentRhs72",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeT _ _ readF
  have assignmentV : Inputs u [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeU _ _ readV
  obtain ⟨candidate,p10⟩ := assigned_candidate o b r s9
    (carry_preserved (carry_preserved carryX keepsA) keepsT)
    (carry_preserved (carry_preserved carryY keepsZ) keepsU)
    assignmentF assignmentV advance upper todoT todoU
  obtain ⟨h,p11,larger⟩ := commit_pair emit emits o b r candidate
  exact Or.inr ⟨h,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans (p6.trans
    (p7.trans (p8.trans (p9.trans (p10.trans p11))))))))),larger⟩

theorem positive_of_calls (emits : EmitCalls) (calls : IdentCalls) (emit : EmitRefines) (ident : IdentRefines) :
    Positive := by
  intro o b r p selected
  by_cases advance : b.cursor < p.vendor
  · exact vendor_positive emit emits o b r p selected advance
  · exact direct_positive emit ident emits calls o b r p selected (by omega)

#print axioms direct_positive
#print axioms positive_of_calls
end S4Shape.V2.ScanJoint.Identifier
