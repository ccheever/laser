import SInline.RootPairRead
import SInline.RootPopAttribute
import SInline.RootScanPrefix
import S4Shape.V2.RootJoint.PopSyntax

-- @ref LLP 0002.003#118-s4-the-route — paired pop reads update only the shared count among live root names.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

abbrev loop := S4Shape.V2.RootJoint.Indentation.Pop.loop
abbrev prep := S4Shape.V2.RootJoint.Indentation.Pop.prep
abbrev test := S4Shape.V2.RootJoint.Indentation.Pop.test
abbrev ann := S4Shape.V2.RootJoint.Indentation.Pop.ann
abbrev body := S4Shape.V2.RootJoint.Indentation.Pop.body

theorem paired_reads (pair : Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (pathF : Path a c t) (pathV : RootTrace a inlineRoot (rootWrites a) [] d u)
    (effectF : ReadEffect popProtected c.frame c.state t.state)
    (effectV : ReadEffect popProtected d.frame d.state u.state)
    (count : t.frame.read t.state "count@5214" = u.frame.read u.state "count@5214") :
    Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  have frameF := pathF.effect.1
  have frameV := pathV.effect.1
  refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV pathV.effect),pathV.effect.2.1.trans pair.callers,?_,?_⟩
  · intro addr member
    change t.state.mem addr = u.state.mem addr ∧ t.state.initialized addr = u.state.initialized addr
    have mF : t.state.mem=c.state.mem := effectF.1.2.1
    have mV : u.state.mem=d.state.mem := effectV.1.2.1
    have iF : t.state.initialized=c.state.initialized := effectF.1.2.2.1
    have iV : u.state.initialized=d.state.initialized := effectV.1.2.2.1
    rw [mF,mV,iF,iV]
    exact pair.memory addr member
  · intro name member; change t.frame.buffer name=u.frame.buffer name; rw [frameF,frameV]; exact pair.buffers name member
  · intro name member
    change t.frame.read t.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
    rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV pathV.effect).shape name
      (RootProjection.stage_names (.afterSnapshot base) name member)]
    by_cases selected : name="count@5214"
    · subst name; exact count
    · have kept : name ∈ popProtected := by
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
          simp_all [popProtected,tabProtected]
      rw [frameF,frameV]
      have oldF : c.frame.read t.state name = c.frame.read c.state name := by
        simpa only [Frame.read] using effectF.1.2.2.2.2.2 name kept
      have oldV : d.frame.read u.state name = d.frame.read d.state name := by
        simpa only [Frame.read] using effectV.1.2.2.2.2.2 name kept
      exact oldF.trans ((RootPairRead.named pair liveV name member).trans oldV.symm)
  · change distinct (u.frame.buffers.map (·.name))=true; rw [frameV]; exact pair.bufferDistinct

theorem invariantsV (inputs : Inputs c (popTestEnv count popped indent saved flag))
    (positive : 1 ≤ count) (within : count ≤ saved) (bound : saved ≤ 5793) :
    checkClauses c.frame c.state ann.invariants = .ok none := by
  apply clauses_sound (agrees_of_inputs inputs) (Symbolic.noLengths_sound _ _)
  have count64 : count < 2^64 := by omega
  have saved64 : saved < 2^64 := by omega
  simp [ann,ann_shape,annCode,popTestEnv,clauses,Symbolic.eval,Symbolic.read,
    Option.toExcept,Value.asBool,unsigned_ge,unsigned_le,u64,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt saved64,positive,within,bound,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem iterationV (c : Config) : checkClauses c.frame c.state ann.iterationInvariants = .ok none := by
  rw [ann,ann_shape]; rfl

theorem rankChecksV (c : Config) : checkClauses c.frame c.state ann.rankChecks = .ok none := by
  rw [ann,ann_shape]; rfl

theorem rankSignV (live : LiveFrame inlineRoot c) : rankSign c.frame ann.rank = .ok .unsigned := by
  obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape
    (show inlineRoot.locals.find? (·.name == "count@5214") =
      some ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩ from rfl)
  simp [ann,ann_shape,annCode,rankSign,lookup,decl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem rankValueV (inputs : Inputs c (popTestEnv count popped indent saved flag)) :
    eval c.frame c.state ann.rank = .ok (u64 count) := by
  rw [ann,ann_shape]
  exact inputs ("count@5214",u64 count) (by simp [popTestEnv])

#print axioms paired_reads
#print axioms invariantsV
end SInline.RootIndentation.Pop
