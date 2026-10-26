import S4Shape.V2.RootJoint.DedentCode

-- @ref LLP 0002.003#118-s4-the-route — take only the actual dedent emit admission/resumption as a prepared-call hypothesis.
namespace S4Shape.V2.RootJoint.Indentation.Dedent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Post (a : EntryInput) (s : LexState) (count base : Nat) (c d t u : Config) : Prop :=
  Current a t (PushEmit.emitted s) count ∧ Stages.StatePair a (.afterSnapshot base) t u ∧
  Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref=0 then 1 else 0)) ∧
  Effect shapeRoot d u (rootWrites a) ∧
  (∀ name, name≠"s@5117.ntok" → t.frame.read t.state name=c.frame.read c.state name) ∧
  (∀ name, name≠"s@5117.ntok" → u.frame.read u.state name=d.frame.read d.state name)

def Calls : Prop := ∀ a c d s count base,
  Current a c s count → Credit a s.ntok 1 → Stages.StatePair a (.afterSnapshot base) c d →
  Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)] →
  ∀ restF restV, c.todo = .stmt dedentCall :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d,
    setup.entry.af=a ∧ setup.entry.av=a ∧ ResumeData setup emitWrites ["s@989.ntok"] (Post a s count base c d)

theorem call_replay (calls : Calls) (emit : EmitRefines) (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (count depth : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d) (credit : Credit a s.ntok 1)
    (arguments : Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)])
    (todoF : c.todo = .stmt dedentCall :: restF) (todoV : d.todo = .stmt callV :: restV) :
    ∃ t u, Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t u ∧ LineContext a t l (PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧
      (∀ name, name≠"s@5117.ntok" → t.frame.read t.state name=c.frame.read c.state name) ∧
      (∀ name, name≠"s@5117.ntok" → u.frame.read u.state name=d.frame.read d.state name) ∧
      t.todo=restF ∧ u.todo=restV := by
  obtain ⟨setup,inputF,inputV,resume⟩ := calls a c d s count l.header.s.base ctx.current credit pair arguments _ _ todoF todoV
  obtain ⟨t,u,⟨prefixF⟩,⟨prefixV⟩,after,tailF,tailV⟩ := prepared_call (emit_function emit) setup inputF inputV resume
  rcases after with ⟨current,paired,effectF,effectV,readsF,readsV⟩
  have limit : s.ntok+(if s.nref=0 then 1 else 0) ≤ 2*a.n+1 := by
    have used : (if s.nref=0 then 1 else 0) ≤ 1 := by split <;> omega
    have bound := credit.1; omega
  have pathF : Path a c t := ⟨prefixF.count,prefixF.steps,prefixF.safe,prefixF.immutable,effectF.weaken (token_range_root a _ _ limit)⟩
  have pathV : VariantPath a shapeRoot (rootWrites a) [] d u := ⟨prefixV.count,prefixV.steps,prefixV.safe,prefixV.immutable,effectV⟩
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => readsF name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,readsF,readsV,
    tailF.trans (List.cons.inj (setup.frozen.todo.symm.trans todoF)).2,
    tailV.trans (List.cons.inj (setup.variant.todo.symm.trans todoV)).2⟩

#print axioms call_replay
end S4Shape.V2.RootJoint.Indentation.Dedent
