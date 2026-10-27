import SInline.RootMemoryPair
import SInline.RootRefusalDepth

-- @ref LLP 0002.003#118-s4-the-route — append one refusal through all three actual field subtrees and preserve S3's restored resources.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem fields_replay (a : EntryInput) (c d : Config) (s : LexState) (count depth next code badCol : Nat)
    (ready : DepthReady a c s count depth next code badCol)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (restF restV : List Task)
    (todoF : c.todo = .stmt Recovery.idPart :: .stmt Recovery.otherFields :: restF)
    (todoV : d.todo = .stmt RefusalFieldCode.idPart :: .stmt RefusalFieldCode.other :: restV)
    (index : s.nref < 20) (codeBounds : 1 ≤ code ∧ code ≤ 7)
    (lineBounds : 1 ≤ s.line ∧ s.line ≤ a.n) (colBounds : 1 ≤ badCol ∧ badCol ≤ a.n+1)
    (idReads : Inputs c (("$index287",u64 s.nref)::commonEnv a (depthState s depth) count count depth next code badCol)) :
    ∃ t u, Path a c t ∧ Nonempty (RootPath.Prefix (rootWrites a) d u) ∧
      Effect inlineRoot d u (rootWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Written a t s count depth next code badCol ∧
      t.todo = .stmt Recovery.incPart :: .stmt (.seq Recovery.setRef Recovery.stopPart) :: restF ∧
      u.todo = .stmt Refusal.incPart :: .stmt (.seq Refusal.setRef Refusal.stopPart) :: restV := by
  let env := commonEnv a (depthState s depth) count count depth next code badCol
  have live := ready.current.2.1
  have buffers := ready.current.1
  have inputsV := common_variant pair ready.reads
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,j1,rel1F,rel1V,agree1F,agree1V⟩ := RootMemoryPair.block a
    {c with todo := .stmt Recovery.otherFields :: restF} {d with todo := .stmt RefusalFieldCode.other :: restV}
    Recovery.idPart RefusalFieldCode.idPart (("$index287",u64 s.nref)::env) env _ _ _ _ (refWrites a s.nref)
    (Split.live_todo live _) buffers (Split.live_todo liveV _) (AttributeStep.pair_todo pair _ _) idReads inputsV
    (RefusalFieldSource.id_exec a c.state s.nref code (("$index287",u64 s.nref)::env) index
      (by simp [read_cons]) (by simp [env,commonEnv,depthState,LexState.values,read_cons]))
    (RefusalFieldCode.id_exec a d.state s.nref code env index
      (by simp [env,commonEnv,depthState,LexState.values,read_cons]) (by simp [env,commonEnv,depthState,LexState.values,read_cons]))
    (ref_field_bytes buffers index c.state "id" 0 code _ (by omega))
    (ref_field_bytes buffers index d.state "id" 0 code _ (by omega))
    (StoreLockstep.store_public_equal (show PublicEqual (Public a) c d from pair.memory) (areaBuffer a .refs) (areaBuffer a .refs) (refField "id" 0)
      (address a .refs s.nref 0) (u32 code) ⟨"lexer.lsr",300,7,[]⟩ ⟨"lexer.lsr",300,7,[]⟩)
  have path1F : Path a c p := by
    simpa only [Split.restore_todo todoF] using path_of_checked h1 (e1.weaken (ref_covers index))
  have path1V : RootPath.Prefix (rootWrites a) d q := by
    simpa only [Split.restore_todo todoV] using
      (⟨g1.count,g1.segment.path,(CallLockstep.effect_bytes f1).weaken (ref_covers index)⟩ :
        RootPath.Prefix (rootWrites a) {d with todo := .stmt RefusalFieldCode.idPart :: .stmt RefusalFieldCode.other :: restV} q)
  have target1 := Split.live_after (Split.live_todo liveV _) f1
  have pBuffers := buffers_after buffers path1F
  have pLive := Split.live_after live path1F.effect
  have pTodo : p.todo = .stmt Recovery.otherFields :: restF := normal_todo h1
  have qTodo : q.todo = .stmt RefusalFieldCode.other :: restV := normal_todo g1
  let lineRestF := .stmt (.seq Recovery.colPart (.seq Recovery.incPart (.seq Recovery.setRef Recovery.stopPart))) :: restF
  let lineRestV := .stmt (.seq RefusalFieldCode.colPart (.seq Refusal.incPart (.seq Refusal.setRef Refusal.stopPart))) :: restV
  let cp := {p with todo := .stmt Recovery.linePart :: lineRestF}
  let dq := {q with todo := .stmt RefusalFieldCode.linePart :: lineRestV}
  have admin1F : step lexerS3 p = .next cp := by simp only [step,perform,pTodo,Recovery.other_shape,performStmt,Pure.pure,Except.pure]; rfl
  have admin1V : step inlineProgram q = .next dq := by simp only [step,perform,qTodo,Refusal.other_shape,performStmt,Pure.pure,Except.pure]; rfl
  have pReads : Inputs p env := by
    intro nv member
    have named : nv.1 ∈ Structural.keep := by
      simp only [env,commonEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;> simp [Structural.keep]
    exact (k1 nv.1 named).trans (ready.reads nv member)
  have qReads := common_variant pair1 pReads
  obtain ⟨r,v,h2,g2,e2,f2,pair2,k2,j2,rel2F,rel2V,agree2F,agree2V⟩ := RootMemoryPair.block a
    {p with todo := lineRestF} {q with todo := lineRestV} Recovery.linePart RefusalFieldCode.linePart env env _ _ _ _ (refWrites a s.nref)
    (Split.live_todo pLive _) pBuffers (Split.live_todo target1 _) (AttributeStep.pair_todo pair1 _ _) pReads qReads
    (RefusalFieldSource.line_exec a p.state s.nref s.line env index
      (by simp [env,commonEnv,depthState,LexState.values,read_cons]) (by simp [env,commonEnv,depthState,LexState.values,read_cons]))
    (RefusalFieldCode.line_exec a q.state s.nref s.line env index
      (by simp [env,commonEnv,depthState,LexState.values,read_cons]) (by simp [env,commonEnv,depthState,LexState.values,read_cons]))
    (ref_field_bytes pBuffers index p.state "line" 4 s.line _ (by omega))
    (ref_field_bytes pBuffers index q.state "line" 4 s.line _ (by omega))
    (StoreLockstep.store_public_equal (show PublicEqual (Public a) p q from pair1.memory) (areaBuffer a .refs) (areaBuffer a .refs) (refField "line" 4)
      (address a .refs s.nref 4) (u32 s.line) ⟨"lexer.lsr",301,7,[]⟩ ⟨"lexer.lsr",301,7,[]⟩)
  have path2F := path_of_checked h2 (e2.weaken (ref_covers index))
  have path2V : RootPath.Prefix (rootWrites a) dq v :=
    ⟨g2.count,g2.segment.path,(CallLockstep.effect_bytes f2).weaken (ref_covers index)⟩
  have target2 := Split.live_after (Split.live_todo target1 _) f2
  have rBuffers := buffers_after (c := cp) pBuffers path2F
  have rLive := Split.live_after (Split.live_todo pLive _) (e2.weaken (ref_covers index))
  let colRestF := .stmt (.seq Recovery.incPart (.seq Recovery.setRef Recovery.stopPart)) :: restF
  let colRestV := .stmt (.seq Refusal.incPart (.seq Refusal.setRef Refusal.stopPart)) :: restV
  let cr := {r with todo := .stmt Recovery.colPart :: colRestF}
  let dv := {v with todo := .stmt RefusalFieldCode.colPart :: colRestV}
  have admin2F : step lexerS3 r = .next cr := by simp only [step,perform,normal_todo h2,lineRestF,performStmt,Pure.pure,Except.pure]; rfl
  have admin2V : step inlineProgram v = .next dv := by simp only [step,perform,normal_todo g2,lineRestV,performStmt,Pure.pure,Except.pure]; rfl
  have colReadsF : Inputs r (RefusalFieldSource.lineEnv s.nref s.line env) := inputs_hoare agree2F (by
    simp [RefusalFieldSource.lineEnv,env,commonEnv,depthState,LexState.values,Symbolic.read,Option.toExcept])
  have colReadsV : Inputs v env := inputs_hoare agree2V (by simp [env,commonEnv,depthState,LexState.values,Symbolic.read,Option.toExcept])
  obtain ⟨t,u,h3,g3,e3,f3,pair3,k3,j3,rel3F,rel3V,agree3F,agree3V⟩ := RootMemoryPair.block a
    {r with todo := colRestF} {v with todo := colRestV} Recovery.colPart RefusalFieldCode.colPart
    (RefusalFieldSource.lineEnv s.nref s.line env) env _ _ _ _ (refWrites a s.nref)
    (Split.live_todo rLive _) rBuffers (Split.live_todo target2 _) (AttributeStep.pair_todo pair2 _ _) colReadsF colReadsV
    (RefusalFieldSource.col_exec a r.state s.nref badCol (RefusalFieldSource.lineEnv s.nref s.line env) index
      (by simp [RefusalFieldSource.lineEnv,read_cons])
      (by simp [RefusalFieldSource.lineEnv,env,commonEnv,depthState,LexState.values,read_cons])
      (by simp [RefusalFieldSource.lineEnv,env,commonEnv,depthState,LexState.values,read_cons]))
    (RefusalFieldCode.col_exec a v.state s.nref badCol env index
      (by simp [env,commonEnv,depthState,LexState.values,read_cons])
      (by simp [env,commonEnv,depthState,LexState.values,read_cons])
      (by simp [env,commonEnv,depthState,LexState.values,read_cons]))
    (ref_field_bytes rBuffers index r.state "col" 8 badCol _ (by omega))
    (ref_field_bytes rBuffers index v.state "col" 8 badCol _ (by omega))
    (StoreLockstep.store_public_equal (show PublicEqual (Public a) r v from pair2.memory) (areaBuffer a .refs) (areaBuffer a .refs) (refField "col" 8)
      (address a .refs s.nref 8) (u32 badCol) ⟨"lexer.lsr",302,7,[]⟩ ⟨"lexer.lsr",302,7,[]⟩)
  have path3F := path_of_checked h3 (e3.weaken (ref_covers index))
  have path3V : RootPath.Prefix (rootWrites a) dv u :=
    ⟨g3.count,g3.segment.path,(CallLockstep.effect_bytes f3).weaken (ref_covers index)⟩
  let finalF := {t with todo := .stmt Recovery.incPart :: .stmt (.seq Recovery.setRef Recovery.stopPart) :: restF}
  let finalV := {u with todo := .stmt Refusal.incPart :: .stmt (.seq Refusal.setRef Refusal.stopPart) :: restV}
  have admin3F : step lexerS3 t = .next finalF := by simp only [step,perform,normal_todo h3,colRestF,performStmt,Pure.pure,Except.pure]; rfl
  have admin3V : step inlineProgram u = .next finalV := by simp only [step,perform,normal_todo g3,colRestV,performStmt,Pure.pure,Except.pure]; rfl
  have path : Path a c finalF := path1F.trans ((Split.Path.todoStep a pLive admin1F).trans
    (path2F.trans ((Split.Path.todoStep a rLive admin2F).trans
    (path3F.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo rLive _) (e3.weaken (ref_covers index))) admin3F)))))
  have variant := path1V.trans ((⟨1,.single admin1V,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans
    (path2V.trans ((⟨1,.single admin2V,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans
    (path3V.trans ⟨1,.single admin3V,.refl _ _⟩))))
  have bytes : ByteEffect (refWrites a s.nref) c.state finalF.state :=
    (CallLockstep.effect_bytes e1).trans ((CallLockstep.effect_bytes e2).trans (CallLockstep.effect_bytes e3))
  have modelMem : finalF.state.mem = (refusalModel a c.state s.nref code s.line badCol).mem := by
    simp only [finalF,rel3F.2.2.1,colModel,storedState,recordAccess,State.markInitialized,
      rel2F.2.2.1,lineModel,rel1F.2.2.1,refusalModel,idModel]
  have modelInit : finalF.state.initialized = (refusalModel a c.state s.nref code s.line badCol).initialized := by
    simp only [finalF,rel3F.2.2.2.1,colModel,storedState,recordAccess,State.markInitialized,
      rel2F.2.2.2.1,lineModel,rel1F.2.2.2.1,refusalModel,idModel]
  have refs := refusal_prefix buffers ready.current.2.2.2.2.2.2 index codeBounds lineBounds colBounds bytes modelMem modelInit
  have written : Written a finalF s count depth next code badCol := by
    refine ⟨buffers_after buffers path,Split.live_after live path.effect,path.effect.2.1.trans ready.current.2.2.1,
      ready.current.2.2.2.1,?_,ref_token_prefix buffers bytes index ready.current.2.2.2.2.2.1,
      refs,ref_stack buffers bytes index ready.stack⟩
    exact inputs_hoare agree3F (by
      simp [RefusalFieldSource.colEnv,RefusalFieldSource.lineEnv,env,commonEnv,depthState,LexState.values,Symbolic.read,Option.toExcept])
  exact ⟨finalF,finalV,path,⟨variant⟩,(f1.trans (f2.trans f3)).weaken (ref_covers index),
    AttributeStep.pair_todo pair3 _ _,written,rfl,rfl⟩

#print axioms fields_replay
end SInline.RootRefusal
