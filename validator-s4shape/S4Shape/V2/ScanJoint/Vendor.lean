import S4Shape.V2.ScanJoint.VendorCode
import S4Shape.V2.ScanJoint.IdentifierEntry
import S4Shape.V2.ScanJoint.Calls
import S4Shape.V2.ScanJoint.Select

-- @ref LLP 0002.003#118-s4-the-route — replay vendor setup in the one scan relation, substituting the named vendor refinement only at an actual prepared call.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync Path)
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem carry_preserved (inputs : Inputs c (carry byte cursor finish bad))
    (reads : ∀ name ∈ routeKeep, t.frame.read t.state name = c.frame.read c.state name) :
    Inputs t (carry byte cursor finish bad) := by
  intro nv member
  have keep : nv.1 ∈ routeKeep := by
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [routeKeep,Scan.scanKeep,Scan.scanReadonly]
  exact (reads nv.1 keep).trans (inputs nv member)

def VendorReturned (o : ScanProgress.Origin) (current : LexState) (cursor : Nat)
    (byte : BitVec 8) (bad : Nat) (restF restV : List Task) (f v : Config) : Prop :=
  ∃ value, Sync o f v current cursor ∧ Inputs f (carry byte cursor o.finish bad) ∧
    Inputs v (carry byte cursor o.finish bad) ∧
    Inputs f (vendorResultInput value) ∧ Inputs v (vendorResultInput value) ∧
    cursor ≤ value ∧ value ≤ o.finish ∧ f.todo = restF ∧ v.todo = restV

/-- Only admission and resumed-caller alignment at the literal vendor call.
There is no assumed target segment, prefix, completed scan, or store trace. -/
def VendorCalls : Prop :=
  ∀ (o : ScanProgress.Origin) current cursor byte bad c d restF restV,
    Sync o c d current cursor → Inputs c (carry byte cursor o.finish bad) →
    Inputs d (carry byte cursor o.finish bad) →
    Inputs c [("$callArgument38",u64 cursor),("$callArgument39",u64 o.finish)] →
    c.todo = .stmt (vendorCall false) :: restF → d.todo = .stmt (vendorCall true) :: restV →
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_949 LaserFragment.fn_949 S4Shape.Callee.VendorPre c d,
      setup.entry.af = o.af ∧ setup.entry.av = o.av ∧
      ResumeData setup (fun _ _ _ => False) [] (VendorReturned o current cursor byte bad restF restV)

theorem vendor_finish (sync : Sync o f v current cursor)
    (carryF : Inputs f (carry byte cursor o.finish bad)) (carryV : Inputs v (carry byte cursor o.finish bad))
    (inputF : Inputs f (vendorResultInput value)) (inputV : Inputs v (vendorResultInput value))
    (todoF : f.todo = .stmt (vendorResult false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF)
    (todoV : v.todo = .stmt (vendorResult true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Inputs t (carry byte cursor o.finish bad) ∧ Inputs u (carry byte cursor o.finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      Inputs u [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ t.todo = restF ∧ u.todo = restV := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  obtain ⟨m,n,p1,s1,a1,b1,todoM,todoN,keepsF,keepsV⟩ := scalar_pair sync protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) todoF todoV
    (vendor_result_certificate false value) (vendor_result_certificate true value)
  have carryM := carry_preserved carryF keepsF
  have carryN := carry_preserved carryV keepsV
  have mInput : Inputs m [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact a1 _ _ rfl
  have nInput : Inputs n [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact b1 _ _ rfl
  obtain ⟨copyF,execF,readF⟩ := vendor_copy_certificate false value
  obtain ⟨copyV,execV,readV⟩ := vendor_copy_certificate true value
  obtain ⟨q,r,p2,s2,a2,b2,todoQ,todoR,keepsQ,keepsR⟩ := scalar_pair s1 protects
    (Simple.agrees_of_inputs mInput) (Simple.agrees_of_inputs nInput) todoM todoN execF execV
  have qInput : Inputs q [("$initializer41",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact a2 _ _ readF
  have rInput : Inputs r [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact b2 _ _ readV
  obtain ⟨assignF,execF,readF⟩ := vendor_assign_certificate false value
  obtain ⟨assignV,execV,readV⟩ := vendor_assign_certificate true value
  obtain ⟨t,u,p3,s3,a3,b3,todoT,todoU,keepsT,keepsU⟩ := scalar_pair s2 protects
    (Simple.agrees_of_inputs qInput) (Simple.agrees_of_inputs rInput) todoQ todoR execF execV
  exact ⟨t,u,p1.trans (p2.trans p3),s3,
    carry_preserved (carry_preserved carryM keepsQ) keepsT,
    carry_preserved (carry_preserved carryN keepsR) keepsU,
    inputs_of_agrees a3 readF,inputs_of_agrees b3 readV,todoT,todoU⟩

/-- The complete vendor setup, including the dash call to vendor_end. Its
nested changed ident_end is covered by the one named VendorRefines premise. -/
theorem vendor_pair (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram) (calls : VendorCalls)
    (sync : Sync o f v current cursor)
    (carryF : Inputs f (carry byte cursor o.finish bad)) (carryV : Inputs v (carry byte cursor o.finish bad))
    (todoF : f.todo = .stmt (vendor false) :: restF) (todoV : v.todo = .stmt (vendor true) :: restV) :
    ∃ t u value, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Inputs t (carry byte cursor o.finish bad) ∧ Inputs u (carry byte cursor o.finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      Inputs u [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      cursor ≤ value ∧ value ≤ o.finish ∧ t.todo = restF ∧ u.todo = restV := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  by_cases dash : byte = 45
  · subst byte
    let f1 := {f with todo := .stmt (vendorPair false) :: .stmt (vendorAssign false) :: restF}
    let v1 := {v with todo := .stmt (vendorPair true) :: .stmt (vendorAssign true) :: restV}
    have p1 : PairedPath o f v f1 v1 := seq_pair o f v
      (by change f.todo = .stmt (vendor false) :: restF; exact todoF)
      (by change v.todo = .stmt (vendor true) :: restV; exact todoV)
    let f2 := {f with todo := .stmt (vendorChoice false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF}
    let v2 := {v with todo := .stmt (vendorChoice true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV}
    have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
    have inputF : Inputs f2 [("c@1484",u8 45)] := by
      intro nv member; rcases List.mem_singleton.mp member with rfl
      exact carryF ("c@1484",.bits .w8 45) (by simp [carry,u8,Width.bits])
    have inputV : Inputs v2 [("c@1484",u8 45)] := by
      intro nv member; rcases List.mem_singleton.mp member with rfl
      exact carryV ("c@1484",.bits .w8 45) (by simp [carry,u8,Width.bits])
    obtain ⟨prepF,execF,testF⟩ := vendor_prep_certificate false
    obtain ⟨prepV,execV,testV⟩ := vendor_prep_certificate true
    obtain ⟨m,n,p3,s3,_,_,todoM,todoN,keepsM,keepsN⟩ := select_pair (sync.with_todo f2.todo v2.todo) protects
      (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
      rfl rfl execF execV testF testV
    have carryM := carry_preserved carryF keepsM
    have carryN := carry_preserved carryV keepsN
    let f4 := {m with todo := (.stmt (vendorArgs false) :: .stmt (vendorCallTail false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF)}
    let v4 := {n with todo := (.stmt (vendorArgs true) :: .stmt (vendorCallTail true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV)}
    have p4 : PairedPath o m n f4 v4 := seq_pair o m n
      (by change m.todo = .stmt (vendorYes false) :: _ at todoM; exact todoM)
      (by change n.todo = .stmt (vendorYes true) :: _ at todoN; exact todoN)
    have argsF : Inputs f4 [("i@1393",u64 cursor),("end@1289",u64 o.finish)] := by
      intro nv member
      rcases List.mem_cons.mp member with rfl | member
      · exact frozen_state_inputs s3 _ (by simp)
      · exact s3.endRead _ member
    have argsV : Inputs v4 [("i@1393",u64 cursor),("end@1289",u64 o.finish)] := s3.header_inputs
    obtain ⟨argsOutF,execF,readsF⟩ := vendor_args_certificate false cursor o.finish
    obtain ⟨argsOutV,execV,_⟩ := vendor_args_certificate true cursor o.finish
    obtain ⟨q,r,p5,s5,agreeF,_,todoQ,todoR,keepsQ,keepsR⟩ := scalar_pair (s3.with_todo f4.todo v4.todo) protects
      (Simple.agrees_of_inputs argsF) (Simple.agrees_of_inputs argsV) rfl rfl execF execV
    have carryQ := carry_preserved carryM keepsQ
    have carryR := carry_preserved carryN keepsR
    let callRestF := .stmt (vendorResult false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF
    let callRestV := .stmt (vendorResult true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV
    let cf := {q with todo := .stmt (vendorCall false) :: callRestF}
    let cv := {r with todo := .stmt (vendorCall true) :: callRestV}
    have p6 : PairedPath o q r cf cv := seq_pair o q r
      (by change q.todo = .stmt (vendorCallTail false) :: _ at todoQ; exact todoQ)
      (by change r.todo = .stmt (vendorCallTail true) :: _ at todoR; exact todoR)
    obtain ⟨setup,inputF,inputV,resume⟩ := calls o current cursor 45 bad cf cv callRestF callRestV
      (s5.with_todo cf.todo cv.todo) carryQ carryR (inputs_of_agrees agreeF readsF) rfl rfl
    obtain ⟨x,y,p7,value,s7,carryX,carryY,resultX,resultY,lower,upper,todoX,todoY⟩ :=
      vendor_call vendorRefines setup inputF inputV resume
    obtain ⟨t,u,p8,s8,carryT,carryU,valuesT,valuesU,todoT,todoU⟩ :=
      vendor_finish s7 carryX carryY resultX resultY todoX todoY
    exact ⟨t,u,value,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans (p6.trans (p7.trans p8)))))),
      s8,carryT,carryU,valuesT,valuesU,lower,upper,todoT,todoU⟩
  · have inputF : Inputs f (vendorInput byte cursor) := by
      intro nv member
      simp only [vendorInput,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl
      · exact carryF _ (by simp [carry,u8,Width.bits])
      · exact frozen_state_inputs sync _ (by simp)
    have inputV : Inputs v (vendorInput byte cursor) := by
      intro nv member
      simp only [vendorInput,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl
      · exact carryV _ (by simp [carry,u8,Width.bits])
      · exact sync.cursorRead _ (by simp)
    obtain ⟨outF,execF,readsF⟩ := vendor_nondash false byte cursor dash
    obtain ⟨outV,execV,readsV⟩ := vendor_nondash true byte cursor dash
    obtain ⟨t,u,path,after,agreeF,agreeV,todoT,todoU,keepsF,keepsV⟩ := control_pair sync protects
      (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) todoF todoV execF execV
    exact ⟨t,u,cursor,path,after,carry_preserved carryF keepsF,carry_preserved carryV keepsV,
      inputs_of_agrees agreeF readsF,inputs_of_agrees agreeV readsV,Nat.le_refl _,sync.cursor_bound,todoT,todoU⟩

#print axioms vendor_finish
#print axioms vendor_pair
end S4Shape.V2.ScanJoint.Identifier
