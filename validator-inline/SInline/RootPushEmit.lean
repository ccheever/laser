import SInline.RootPushStores
import SInline.RootEmitPair
import S4Shape.V2.RootJoint.CallsEmitFamilies
import S4Shape.V2.RootJoint.PushEmit

-- @ref LLP 0002.003#118-s4-the-route — consume direct push emit execution and both callers' preserved code fields.
namespace SInline.RootPushEmit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootIndentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesF : Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt Sites.emit02.expanded :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l (Indentation.PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo = afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = afterIndentTasksV (RootCode.marker l.header.s.base a.n) := by
  have stateV : Inputs d (s.values "s@5117") := RootRead.inputs
    (CallsEmitFamilies.state_inputs ctx.current pair (by
      intro name member; exact List.mem_append_left _ (List.mem_append_left _ member)))
  have baseV := stateV ("s@5117.base",u64 s.base) (by simp [LexState.values])
  have bounds : S4Shape.EmitProof.EmitBounds a s 7 s.base s.base 1 1 :=
    ⟨ctx.current.1.1.1.1,ctx.current.1.1.1.2.2.1,ctx.current.2.2.2.1,credit,by decide,Nat.le_refl _,
      ctx.current.2.2.2.1.2.2.2.2.1,by decide,by omega,fun _ => Nat.le_refl _⟩
  have callShape : pushCall = .call [] "emit" [.buffer "toks",.value (.local "$callArgument196"),
    .value (.local "$callArgument197"),.value (.local "$callArgument198"),.value (.local "$callArgument199"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",257,9,[]⟩ := rfl
  obtain ⟨t,u,pathF,pathV,current,paired,effectF,effectV,reads,keepV,tailF,tailV⟩ :=
    RootEmitPair.call Sites.emit02 Sites.emit02Certificate Sites.emit02_arguments rfl a c d s count ctx.current pair liveV
      "$callArgument196" "$callArgument197" "$callArgument198" "$callArgument199" ⟨"lexer.lsr",257,9,[]⟩
      7 s.base s.base 1 1 bounds stateV arguments rfl baseV baseV rfl (callShape ▸ todoF) todoV
  have codesVAfter : Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    have declared : nv.1 ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl <;> decide +kernel
    rw [keepV nv.1 declared (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl <;> decide)]
    exact codesV nv member
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => reads name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  have codes : Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [reads nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide)]
    exact codesF nv member
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,codes,codesVAfter,
    tailF,tailV⟩

#print axioms replay
end SInline.RootPushEmit
