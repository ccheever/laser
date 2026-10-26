import S4Shape.V2.RootJoint.CallsEmitFamilies

-- @ref LLP 0002.003#118-s4-the-route — expose direct replacements at the existing root emit consumer signatures.
namespace S4Shape.V2.RootJoint.CallsEmitReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem declaration (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.lineTail base) c d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
      ("$callArgument164",u64 s.base),("$callArgument165",u64 1)]) :
    ∃ t u, Checked lexerS3 a RootSplit.Snapshot.fbCall c .normal [] t ∧
      Checked shapeProgram a SnapshotCopy.Declaration.fallbackCall d .normal [] u ∧
      SnapshotCopy.Declaration.EmitPost a s count paid base c d t u := by
  let cf := {c with todo := .stmt RootSplit.Snapshot.fbCall :: c.todo}
  let dv := {d with todo := .stmt SnapshotCopy.Declaration.fallbackCall :: d.todo}
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ := CallsEmitFamilies.declaration_emit a cf dv s count paid base
    (RootSplit.Structural.current_todo current _) stack credit (AttributeStep.pair_todo pair _ _) arguments rfl rfl
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF pathF.effect.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV pathV.effect.2.1,pathV.safe,pathV.immutable⟩,after⟩

theorem push (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesF : Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt Indentation.ChangeCode.pushCall :: Indentation.ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) :
    ∃ t u, Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t u ∧ LineContext a t l (Indentation.PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo = afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = Indentation.ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n) := by
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ :=
    CallsEmitFamilies.push_emit a c d s count l.header.s.base ctx.current credit pair arguments codesV todoF todoV
  rcases after with ⟨current,paired,effectF,effectV,codesV,reads⟩
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => reads name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  have codes : Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [reads nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide)]
    exact codesF nv member
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,codes,codesV,
    tailF,tailV⟩

theorem dedent (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (count depth : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d) (credit : Credit a s.ntok 1)
    (arguments : Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)])
    (todoF : c.todo = .stmt dedentCall :: restF) (todoV : d.todo = .stmt Indentation.Dedent.callV :: restV) :
    ∃ t u, Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t u ∧ LineContext a t l (Indentation.PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧
      (∀ name, name≠"s@5117.ntok" → t.frame.read t.state name=c.frame.read c.state name) ∧
      (∀ name, name≠"s@5117.ntok" → u.frame.read u.state name=d.frame.read d.state name) ∧
      t.todo=restF ∧ u.todo=restV := by
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ :=
    CallsEmitFamilies.dedent_emit a c d s count l.header.s.base ctx.current credit pair arguments todoF todoV
  rcases after with ⟨current,paired,effectF,effectV,readsF,readsV⟩
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => readsF name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,readsF,readsV,
    tailF,tailV⟩

#print axioms declaration
#print axioms push
#print axioms dedent
end S4Shape.V2.RootJoint.CallsEmitReplay
