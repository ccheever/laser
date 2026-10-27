import SInline.RootFirstHalf
import SInline.RootTrimReplay
import S4Shape.V2.RootJoint.PhysicalNormal

-- @ref LLP 0002.003#118-s4-the-route — compose actual inline root blocks while retaining V2's joint StatePair and frozen resource transfers.
namespace SInline.RootNormal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 def Ready (a : EntryInput) (s : LexState) (count : Nat) (previous : Option (List Nat))
    (xsF xsV : Symbolic.Env) (c d : Config) : Prop :=
   RootPhysical.Ready a s count xsF c ∧
   Stages.StatePair a (.header previous) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) ∧
   Inputs d (xsV++RootPhysical.env a s count) ∧ LiveFrame inlineRoot d

 def Stable (pre : Config → Config → Prop) : Prop :=
   ∀ c d tasksF tasksV, pre c d → pre {c with todo := tasksF} {d with todo := tasksV}

 theorem ready_stable : Stable (Ready a s count previous xsF xsV) := by
   intro c d tasksF tasksV h
   exact ⟨RootPhysical.ready_stable _ _ h.1,pair_todo h.2.1 _ _,h.2.2.1,Split.live_todo h.2.2.2 _⟩

 def Normal (a : EntryInput) (stmtF stmtV : Stmt) (pre post : Config → Config → Prop) : Prop :=
   ∀ c d, pre c d → ∃ t u, RootPhysical.SegmentRun a stmtF c .normal t ∧ RootRun.Run a stmtV d .normal u ∧ post t u

 theorem Normal.seq (first : Normal a leftF leftV pre middle) (second : Normal a rightF rightV middle post)
    (preStable : Stable pre) (middleStable : Stable middle) :
    Normal a (.seq leftF rightF) (.seq leftV rightV) pre post := by
   intro c d h
   obtain ⟨p,q,firstF,firstV,mid⟩ := first
     {c with todo := .stmt rightF::c.todo} {d with todo := .stmt rightV::d.todo} (preStable _ _ _ _ h)
   obtain ⟨t,u,lastF,lastV,after⟩ := second {p with todo := c.todo} {q with todo := d.todo}
     (middleStable _ _ _ _ mid)
   exact ⟨t,u,firstF.seq lastF,firstV.seq lastV,after⟩

 theorem scalar (source : RootPhysical.Normal a (RootPhysical.Ready a s count xsF) stmtF (RootPhysical.Ready a s count ysF))
    (executed : Symbolic.exec S4Shape.V2.shapeRoot.locals RootPhysical.rootParams (Scan.sourceLengths a)
      (xsV++RootPhysical.env a s count) stmtV = .ok (output,none))
    (look : ∀ nv ∈ ysV++RootPhysical.env a s count, Symbolic.read output nv.1 = .ok nv.2) :
    Normal a stmtF stmtV (Ready a s count previous xsF xsV) (Ready a s count previous ysF ysV) := by
   intro c d ⟨ready,pair,inputs,live⟩
   obtain ⟨t,sourceRun,afterF⟩ := source c ready
   have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
     RootPhysical.rootParams (Scan.sourceLengths a) stmtV _ _ _ executed
   obtain ⟨u,checked,frame,effect,agree⟩ := Symbolic.exec_sound inlineProgram a stmtV d
     live.shape live.distinct (agrees_of_inputs inputs)
     (RootRead.source_lengths (RootPhysical.root_source ready.1.1) pair) extended
   have variantRun := RootRun.Run.of_local checked frame effect
   have afterV : Inputs u (ysV++RootPhysical.env a s count) := inputs_of_agrees agree look
   have afterLive := live.local frame variantRun.callers effect
   have paired := RootRead.core_pair pair sourceRun.frame frame afterLive variantRun.callers
     sourceRun.effect.memory effect.2.1 sourceRun.effect.initialized effect.2.2.1
     (RootPhysical.ready_env afterF).append.2 afterV.append.2
   exact ⟨t,u,sourceRun,variantRun,afterF,paired,afterV,afterLive⟩

#print axioms scalar
end SInline.RootNormal
