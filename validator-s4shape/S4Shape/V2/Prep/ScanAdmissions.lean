import S4Shape.V2.Prep.ScanSourceRows
import S4Shape.V2.Prep.ScanEndpointCheckpoint
import S4Shape.V2.Prep.ScanTemplateCheckpoint

-- @ref LLP 0002.003#118-s4-the-route — attach finite caller policies to local S3 admissions only when their actual frozen source prefix is supplied.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
variable {c entry : Config} {start finish : Nat} {accept : Config → Prop}

 def Fact (name : Name) (a : EntryInput) (entry c : Config) : Prop :=
  match name with
  | "vendor_end" => SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable a entry c
  | "ident_end" => SizeSiteFacts .ident LaserFragment.fn_934 scanMutable a entry c
  | "number_overflows" => SizeSiteFacts .number LaserFragment.fn_934 scanMutable a entry c
  | "template_end" => TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry)
  | "emit" => EmitSiteFacts .scan a entry c (scanWritesFor a entry)
  | _ => True

 theorem call_name (left : c.todo = .stmt (.call dst0 name0 args0 site0) :: rest0)
    (right : c.todo = .stmt (.call dst1 name1 args1 site1) :: rest1) : name0 = name1 :=
  (Stmt.call.inj (Task.stmt.inj (List.cons.inj (left.symm.trans right)).1)).2.1

 theorem site_facts_of_named (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (fact : Fact name a entry c) : SiteFacts a entry c := by
  constructor
  all_goals intro dst' args' site' rest' pending'
  all_goals have same := call_name pending' pending
  all_goals rw [←same] at fact
  all_goals exact fact

 theorem accept_named (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (fact : ∀ n, Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c →
      c.frame = entry.frame → c.callers = entry.callers → Fact name a entry c) : Accept a entry c := by
  intro n reached same callers
  exact site_facts_of_named pending (fact n reached same callers)

 def SizeAdmission (accept : Config → Prop) (a : EntryInput) (helper : SizeHelper) : Prop :=
  ∀ c, SizeArguments helper a c → accept c

 theorem size_admission (pre : ScanPre a entry)
    (helper : SizeHelper) (selected : helper = .vendor ∨ helper = .ident ∨ helper = .number) :
    SizeAdmission (Accept a entry) a helper := by
  intro c arguments
  obtain ⟨arg0,arg1,dst,site,rest,begin,limit,pending,reads⟩ := arguments
  apply accept_named pending
  intro n reached same callers
  have policy := scan_source_policy pre reached same
  have facts := sizeSiteFacts_of_arguments helper policy ⟨arg0,arg1,dst,site,rest,begin,limit,pending,reads⟩
  rcases selected with rfl | rfl | rfl <;> exact facts

 def EmitArguments (a : EntryInput) (initial : LexState) (start finish : Nat) (c : Config) : Prop :=
  EmitSiteFacts .scan a {c with todo := []} c (scanWrites a initial start finish)
 def EmitAdmission (accept : Config → Prop) (a : EntryInput) (initial : LexState) (start finish : Nat) : Prop :=
  ∀ c, EmitArguments a initial start finish c → accept c

 theorem emit_admission
    (entryReady : Entry LaserFragment.fn_934 entry entry)
    (ready : ScanReady a entry initial start finish available)
    (inputs : Inputs entry (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    EmitAdmission (Accept a entry) a initial start finish := by
  intro c raw
  obtain ⟨s,kind,begin,limit,col,room,arg0,arg1,arg2,arg3,bounded,prefix_,credit,kindBound,ordered,limitBound,
    colLower,colUpper,space,known,read0,read1,read2,read3,⟨site,rest,tail,pending,restEq,nonempty⟩,writes⟩ := raw.resources
  apply accept_named pending
  intro n reached same callers
  have pre : ScanPre a entry := ⟨initial,start,finish,available,entryReady,ready,inputs⟩
  obtain ⟨policy,tail',nonempty',restEq'⟩ := scan_source_policy pre reached same _ _ _ _ _ pending
  change EmitSiteFacts .scan a entry c (scanWritesFor a entry)
  refine ⟨s,kind,begin,limit,col,room,arg0,arg1,arg2,arg3,bounded,prefix_,credit,kindBound,ordered,limitBound,
    colLower,colUpper,space,known,read0,read1,read2,read3,⟨site,rest,tail',pending,restEq',nonempty'⟩,?_⟩
  rw [V2.ScanMemory.scan_writes_eq ready inputs]
  exact writes

 def TemplateAdmission (accept : Config → Prop) (a : EntryInput) (initial : LexState)
    (start finish available : Nat) : Prop :=
  ∀ c current cursor arg0 arg1 arg2 dst0 dst1 site rest,
    ScanInvariant a c initial current start finish cursor available → cursor < finish →
    c.todo = .stmt (.call [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site) :: rest →
    c.frame.read c.state arg0 = .ok (u64 cursor) →
    c.frame.read c.state arg1 = .ok (u64 finish) →
    c.frame.read c.state arg2 = .ok (u64 current.ntok) → accept c

 theorem template_admission
    (entryReady : Entry LaserFragment.fn_934 entry entry)
    (ready : ScanReady a entry initial start finish available)
    (inputs : Inputs entry (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    TemplateAdmission (Accept a entry) a initial start finish available := by
  intro c current cursor arg0 arg1 arg2 dst0 dst1 site rest inv inside pending read0 read1 read2
  apply accept_named pending
  intro n reached same callers
  have pre : ScanPre a entry := ⟨initial,start,finish,available,entryReady,ready,inputs⟩
  exact scan_template_site_facts (scan_source_policy pre reached same) ready inputs inv inside pending read0 read1 read2

#print axioms size_admission
#print axioms emit_admission
end S4Shape.Callee.ScanCoverage
