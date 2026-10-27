import SInline.RootScanCalls

-- @ref LLP 0002.003#118-s4-the-route — pair the actual post-scan refusal copies and reconstruct the source recovery resources.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyV : Stmt := .seq .skip (.assign "refusal@6753" (.local "$callResult267"))
def tailV : Stmt := .seq callV copyV

private theorem copy_execV (code : Nat) :
    Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals copyProtected Hoare.CoreRules.Symbolic.noLengths
      [("$callResult267",u32 code)] copyV = .ok ([("refusal@6753",u32 code),("$callResult267",u32 code)],none) := by
  unfold copyV
  rw [Hoare.CoreRules.Symbolic.exec]
  change Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals copyProtected Hoare.CoreRules.Symbolic.noLengths
    [("$callResult267",u32 code)] (.assign "refusal@6753" (.local "$callResult267")) = _
  apply Hoare.CoreRules.Symbolic.pure_assign (value := u32 code) _ (by rfl) (by decide +kernel) rfl
  rfl

private theorem fixed_read (member : name ∈ Stages.readNames (.recovery base)) (different : name ≠ "refusal@6753") :
    name ∈ copyProtected := by
  simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
    simp_all [copyProtected,fixedNames,LexState.names]

theorem copy_pair (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count savedDepth code badCol : Nat)
    (resources : Resources a c l s count savedDepth code badCol)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsV : Inputs d [("$callResult267",u32 code),("bad_col@6782",u32 badCol)])
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ t u, Hoare.CoreRules.Checked lexerS3 a refusalCopy c .normal [] t ∧
      Hoare.CoreRules.Checked inlineProgram a copyV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      ScannedReady a t l s count savedDepth code badCol ∧ Stages.StatePair a (.recovery l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  have synced : ∀ name ∈ Stages.readNames (.recovery l.header.s.base),
      (∃ value, Hoare.CoreRules.Symbolic.read
        [("refusal@6753",u32 code),("$assignmentRhs268",u32 code),("$callResult267",u32 code)] name = .ok value ∧
        Hoare.CoreRules.Symbolic.read [("refusal@6753",u32 code),("$callResult267",u32 code)] name = .ok value) ∨
      (name ∈ copyProtected ∧ name ∈ Stages.readNames (.recovery l.header.s.base)) := by
    intro name member
    by_cases same : name = "refusal@6753"
    · subst name; exact Or.inl ⟨u32 code,by rfl,by rfl⟩
    · exact Or.inr ⟨fixed_read member same,member⟩
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ copyProtected := by
    have code : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    rw [code]; simp [copyProtected,fixedNames]
  have inputsF : Inputs c [("$callResult267",u32 code)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact resources.inputs _ (by simp)
  have inputsV' : Inputs d [("$callResult267",u32 code)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact inputsV _ (by simp)
  obtain ⟨t,u,h,g,e,f,after,k,lkeep,af,av,_localF,_localV⟩ := RootScalarLocal.block a c d refusalCopy copyV _ _ _ _ copyProtected synced params
    resources.current.2.1 pair liveV (agrees_of_inputs inputsF) (agrees_of_inputs inputsV') (refusal_copy_exec code) (copy_execV code)
  have copied : Inputs t [("refusal@6753",u32 code)] := inputs_of_agrees af (by simp [Hoare.CoreRules.Symbolic.read,Option.toExcept])
  exact ⟨t,u,h,g,e,f,resources_after_copy resources h e k copied todo,after⟩

theorem tail_pair (calls : Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (ready : ScanBoundary a c l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ t u after code badCol, Hoare.CoreRules.Checked lexerS3 a (scanTail scanSite) c .normal [] t ∧
      Hoare.CoreRules.Checked inlineProgram a tailV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
      ScannedReady a t l after count savedDepth code badCol ∧ Stages.StatePair a (.recovery l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  have readyF : ScanBoundary a {c with todo := .stmt refusalCopy :: c.todo} l s count savedDepth :=
    ⟨ready.facts,current_todo ready.current _,ready.nref,ready.line,ready.base,ready.depth,ready.depthBound,
      ready.stack,ready.saved,ready.balance,ready.seen,ready.first,ready.second,ready.arguments⟩
  obtain ⟨p,q,h1,g1,after,code,badCol,resources,paired,e1,f1,inputs⟩ := call_pair calls scan a
    {c with todo := .stmt refusalCopy :: c.todo} {d with todo := .stmt copyV :: d.todo} l s count savedDepth readyF
    (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
  have pending : Resources a {p with todo := c.todo} l after count savedDepth code badCol :=
    {resources with current := current_todo resources.current _}
  obtain ⟨t,u,h2,g2,e2,f2,scanned,final⟩ := copy_pair a {p with todo := c.todo} {q with todo := d.todo}
    l after count savedDepth code badCol pending (AttributeStep.pair_todo paired _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) inputs todo
  exact ⟨t,u,after,code,badCol,Hoare.CoreRules.checked_seq h1 h2,Hoare.CoreRules.checked_seq g1 g2,
    e1.trans (e2.weaken (fun _ h => h.elim)),f1.trans (f2.weaken (fun _ h => h.elim)),scanned,final⟩

#print axioms copy_pair
#print axioms tail_pair
end SInline.RootScan
