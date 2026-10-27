import SInline.RootDeclarationDepth
import SInline.RootDeclarationPrep

-- @ref LLP 0002.003#118-s4-the-route — discharge the complete declaration subtree for both canonical root projections.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def Replay (a : EntryInput) (base : Nat) : Prop := ∀ (c d : Config) (s : LexState) (count indent begin finish : Nat),
  Current a c s count → IndentStack a c a.scratch count s.base → Ledger a s count → s.depth ≤ s.base →
  indent ≤ a.n → begin ≤ finish → finish ≤ a.n →
  Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
  Inputs c [("indent@6095",u64 indent)] → Inputs d [("indent@6095",u64 indent)] → Inputs c (declArgsEnv begin finish) →
  ∃ t u after, Checked lexerS3 a Snapshot.declaration c .normal [] t ∧ Checked inlineProgram a declaration d .normal [] u ∧
    Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
    Current a t after count ∧ IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
    after.nref = s.nref ∧ after.line = s.line ∧ after.base = s.base ∧ after.depth ≤ s.base ∧
    Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps postKeep c t ∧ Keeps postKeep d u

theorem calls : Calls := by
  intro restF restV a s count base begin finish c d current pair liveV ordered bound argsF argsV todoF todoV
  exact declaration_direct a s count base begin finish c d current pair liveV ordered bound argsF argsV todoF todoV

theorem replay (a : EntryInput) (base : Nat) : Replay a base := by
  intro c d s count indent begin finish current stack ledger depthBound indentBound ordered bound pair liveV indentF indentV coords
  obtain ⟨p,q,b,hp,gp,ep,fp,paired,kp,lp,rp,sp,positive⟩ := prep_pair calls a
    {c with todo := .branch declCond declYes .skip :: c.todo}
    {d with todo := .branch S4Shape.V2.RootJoint.SnapshotCopy.Declaration.cond yes .skip :: d.todo} s count indent begin finish
    (current_todo current _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) indentBound ordered bound indentF indentV coords
  have cm := current_after_scalar current ep hp.immutable (Keeps.state kp)
  have sm := stack_after_pure ep stack
  have testF : evalBool p.frame p.state declCond = .ok b := by
    have read := rp ("$shortCircuitResult120",.bool b) (by simp)
    change (p.frame.read p.state "$shortCircuitResult120" >>= Value.asBool) = .ok b
    rw [read]; rfl
  have testV : evalBool q.frame q.state S4Shape.V2.RootJoint.SnapshotCopy.Declaration.cond = .ok b := by
    have read := sp ("$shortCircuitResult120",.bool b) (by simp)
    change (q.frame.read q.state "$shortCircuitResult120" >>= Value.asBool) = .ok b
    rw [read]; rfl
  have branch : ∃ t u after,
      Checked lexerS3 a (if b then declYes else .skip) {p with todo := c.todo} .normal [] t ∧
      Checked inlineProgram a (if b then yes else .skip) {q with todo := d.todo} .normal [] u ∧
      Effect LaserFragment.fn_935 p t (rootWrites a) ∧ Effect inlineRoot q u (rootWrites a) ∧
      Current a t after count ∧ IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps postKeep p t ∧ Keeps postKeep q u := by
    cases selected : b
    · refine ⟨{p with todo := c.todo},{q with todo := d.todo},s,?_,?_,
        (Split.effect_refl (Split.live_todo cm.2.1 _)),
        (Split.effect_refl (Split.live_todo (Split.live_after (Split.live_todo liveV _) fp) _)),
        current_todo cm _,sm,ledger,rfl,rfl,rfl,depthBound,AttributeStep.pair_todo paired _ _,Keeps.refl _ _,Keeps.refl _ _⟩
      · simpa [selected] using checked_skip lexerS3 a {p with todo := c.todo}
      · simpa [selected] using checked_skip inlineProgram a {q with todo := d.todo}
    · obtain ⟨t,u,h,g,e,f,ct,st,after,k,l⟩ := yes_pair a
        {p with todo := c.todo} {q with todo := d.todo} s count (current_todo cm _) sm (Split.live_todo (Split.live_after (Split.live_todo liveV _) fp) _) ledger (positive selected)
        (AttributeStep.pair_todo paired _ _)
      exact ⟨t,u,resetState s,by simpa [selected] using h,by simpa [selected] using g,e,f,ct,st,
        ledger_reset ledger (positive selected),rfl,rfl,rfl,by simp [resetState],after,k,l⟩
  obtain ⟨t,u,after,hb,gb,eb,fb,ct,st,ledgerT,nref,line,baseT,depth,afterPair,kb,lb⟩ := branch
  refine ⟨t,u,after,?_,?_,(ep.weaken (fun _ h => h.elim)).trans eb,
    (fp.weaken (fun _ h => h.elim)).trans fb,ct,st,ledgerT,nref,line,baseT,depth,afterPair,?_,?_⟩
  · rw [Snapshot.declaration_shape]; exact checked_ite declCond hp testF hb
  · rw [declaration_shape]; exact checked_ite S4Shape.V2.RootJoint.SnapshotCopy.Declaration.cond gp testV gb
  · intro name member; exact (kb name member).trans (kp name (List.mem_filter.mp member).1)
  · intro name member; exact (lb name member).trans (lp name (List.mem_filter.mp member).1)

#print axioms replay
end SInline.RootDeclaration
