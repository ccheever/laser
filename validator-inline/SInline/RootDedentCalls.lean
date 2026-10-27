import SInline.RootEmitPair
import SInline.RootPairRead
import S4Shape.V2.RootJoint.CallsEmitFamilies
import S4Shape.V2.RootJoint.DedentCode

-- @ref LLP 0002.003#118-s4-the-route — consume actual dedent emit execution with its original effects and live reads.
namespace SInline.RootIndentation.Dedent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def callV : Stmt := Sites.emit03.expanded

theorem call_replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (count depth : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (liveV : LiveFrame inlineRoot d) (credit : Credit a s.ntok 1)
    (arguments : Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)])
    (todoF : c.todo = .stmt dedentCall :: restF) (todoV : d.todo = .stmt callV :: restV) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l (PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧
      (∀ name, name≠"s@5117.ntok" → t.frame.read t.state name=c.frame.read c.state name) ∧
      (∀ name ∈ S4Shape.V2.shapeRoot.locals.map (·.name), name≠"s@5117.ntok" → u.frame.read u.state name=d.frame.read d.state name) ∧
      t.todo=restF ∧ u.todo=restV := by
  have stateV : Inputs d (s.values "s@5117") := RootRead.inputs
    (CallsEmitFamilies.state_inputs ctx.current pair (by
      intro name member; exact List.mem_append_left _ (List.mem_append_left _ member)))
  have baseV := stateV ("s@5117.base",u64 s.base) (by simp [LexState.values])
  have bounds : S4Shape.EmitProof.EmitBounds a s 8 s.base s.base 1 1 :=
    ⟨ctx.current.1.1.1.1,ctx.current.1.1.1.2.2.1,ctx.current.2.2.2.1,credit,by decide,Nat.le_refl _,
      ctx.current.2.2.2.1.2.2.2.2.1,by decide,by omega,fun _ => Nat.le_refl _⟩
  have callShape : dedentCall = .call [] "emit" [.buffer "toks",.value (.local "$callArgument244"),
    .value (.local "$callArgument245"),.value (.local "$callArgument246"),.value (.local "$callArgument247"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",272,13,[]⟩ := rfl
  obtain ⟨t,u,pathF,pathV,current,paired,effectF,effectV,readsF,readsV,tailF,tailV⟩ :=
    RootEmitPair.call Sites.emit03 Sites.emit03Certificate Sites.emit03_arguments rfl a c d s count ctx.current pair liveV
      "$callArgument244" "$callArgument245" "$callArgument246" "$callArgument247" ⟨"lexer.lsr",272,13,[]⟩
      8 s.base s.base 1 1 bounds stateV arguments rfl baseV baseV rfl (callShape ▸ todoF) todoV
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => readsF name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,readsF,readsV,
    tailF,tailV⟩

#print axioms call_replay
end SInline.RootIndentation.Dedent
