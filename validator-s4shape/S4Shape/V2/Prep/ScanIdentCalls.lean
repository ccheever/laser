import S4Shape.V2.Prep.ScanIdentPrimitives

-- @ref LLP 0002.003#118-s4-the-route — reuse the actual S3 helper executions with covered source call admissions and restored caller continuations.
namespace S4Shape.Callee.ScanCoverage.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

 theorem read_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish) :
    ∃ t, CoreRules.Checked lexerS3 a readPrefixCode c .normal [] t ∧ t.frame = c.frame ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor)))]  ∧ Path accept a initial start finish {c with todo := .stmt (readPrefixCode) :: c.todo} t  := by
  obtain ⟨raw,checked,frame,after,inv,effect,inputs⟩ := Scan.read_checked a {c with todo := []} initial current start finish cursor available (Split.live_todo live _) inv endRead inside
  let t := {raw with todo := c.todo}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have full : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant (readPrefixCode) = true from by decide +kernel)
    (show prepStmtScoped 1 (readPrefixCode) = true from by decide +kernel) checked full
  have lifted := checked_suffix live checked effect.1
  rw [rawTodo,List.nil_append] at path lifted
  have checked := lifted
  exact ⟨t,checked,frame,Split.live_todo after _,inv,effect,(by intro nv hn; exact inputs nv hn),path⟩

 theorem lookahead_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat)
    (which : AtSite) (index : BitVec 64)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (argument : Inputs c [((lookaheadSite which).argument,.bits .w64 index)]) :
    ∃ t, CoreRules.Checked lexerS3 a (lookaheadStatement which) c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state (lookaheadSite which).destination =
        .ok (u8 (if index.toNat < a.n+64 then byteAt a c.state.mem index.toNat else 0)) ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      (∀ name, name ≠ (lookaheadSite which).destination →
        t.frame.read t.state name = c.frame.read c.state name)  ∧ Path accept a initial start finish {c with todo := .stmt (lookaheadStatement which) :: c.todo} t  := by
  obtain ⟨raw,checked,after,inv,effect,result,mem,init,reads⟩ := Scan.lookahead_preserves_scan a helpers {c with todo := []} initial current start finish cursor available which index (Split.live_todo live _) inv argument
  let t := {raw with todo := c.todo}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have full : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant (lookaheadStatement which) = true from by cases which <;> rfl)
    (show prepStmtScoped 1 (lookaheadStatement which) = true from by cases which <;> rfl) checked full
  have lifted := checked_suffix live checked effect.1
  rw [rawTodo,List.nil_append] at path lifted
  have checked := lifted
  exact ⟨t,checked,Split.live_todo after _,inv,effect,result,mem,init,reads,path⟩

 theorem punctuation_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat) (left right : BitVec 8)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (arguments : Inputs c [(punctuationSite.leftArgument,.bits .w8 left),
      (punctuationSite.rightArgument,.bits .w8 right)]) :
    let code := punctCode left.toNat right.toNat
    ∃ t, CoreRules.Checked lexerS3 a punctuationStatement c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state punctuationSite.destination = .ok (u32 code) ∧
      code ≤ 41 ∧ (0 < code → code ≤ 22 → right ≠ 0) ∧
      (∀ name, name ≠ punctuationSite.destination →
        t.frame.read t.state name = c.frame.read c.state name)  ∧ Path accept a initial start finish {c with todo := .stmt (punctuationStatement) :: c.todo} t  := by
  obtain ⟨raw,checked,after,inv,effect,result,bound,twoByte,reads⟩ := Scan.punctuation_preserves_scan a helpers {c with todo := []} initial current start finish cursor available left right (Split.live_todo live _) inv arguments
  let t := {raw with todo := c.todo}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have full : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant (punctuationStatement) = true from by decide +kernel)
    (show prepStmtScoped 1 (punctuationStatement) = true from by decide +kernel) checked full
  have lifted := checked_suffix live checked effect.1
  rw [rawTodo,List.nil_append] at path lifted
  have checked := lifted
  exact ⟨t,checked,Split.live_todo after _,inv,effect,result,bound,twoByte,reads,path⟩

theorem endpoint_path (a : EntryInput) (helpers : HelperSummaries a)
    (admit : ∀ which, SizeAdmission accept a (endpointSizeHelper which)) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (which : EndpointHelper) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad))
    (args : Inputs c [((endpointSite which).firstArgument,u64 cursor),((endpointSite which).lastArgument,u64 finish)])
    (todo : c.todo = .stmt (endpointStatement which)::rest) :
    ∃ t result, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      t.frame.read t.state (endpointSite which).destination = .ok (u64 result) ∧
      EndpointGuarantee which a c.state.mem cursor finish result ∧
      (∀ name, name ≠ (endpointSite which).destination → t.frame.read t.state name = c.frame.read c.state name) ∧ t.todo = rest  := by
  have cursorBound : cursor ≤ finish := inv.2.2.2.2.2.1
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  obtain ⟨raw,result,checked,rawLive,tInv,effect,resultRead,guarantee,reads⟩ := endpoint_preserves_scan a helpers
    {c with todo := []} initial current start finish cursor available which cursor finish
    (Split.live_todo live _) inv args cursorBound finishBound
  let t := {raw with todo := rest}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  let actualBase := {c with todo := rest}
  have full : Effect LaserFragment.fn_934 actualBase raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have admitted : accept c := by
    apply admit which c
    have read0 := args ((endpointSite which).firstArgument,u64 cursor) (by simp)
    have read1 := args ((endpointSite which).lastArgument,u64 finish) (by simp)
    cases which <;> exact ⟨_,_,_,_,_,cursor,finish,todo,read0,read1,cursorBound,finishBound⟩
  have path := checked_call_path (c := actualBase) (Split.live_todo live _) ordinary checked full (by
    change accept {c with todo := .stmt (endpointStatement which) :: rest}
    rw [Split.restore_todo todo]
    exact admitted)
  change Path accept a initial start finish {c with todo := .stmt (endpointStatement which) :: rest}
    {raw with todo := raw.todo ++ rest} at path
  rw [Split.restore_todo todo,rawTodo,List.nil_append] at path
  have tCarry : Inputs t (carry byte cursor finish bad) := by
    apply carried.congr effect.1
    intro name value hm
    apply reads name
    cases which <;> simp [carry,endpointSite] at hm ⊢ <;>
      rcases hm with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> decide
  exact ⟨t,result,path,Split.live_todo rawLive _,tInv,tCarry,resultRead,guarantee,reads,rfl⟩

#print axioms endpoint_path
end S4Shape.Callee.ScanCoverage.Ident
