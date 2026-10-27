import SInline.RootRead
import SInline.ScalarPair
import S4Shape.V2.RootJoint.CallsScalarState

-- @ref LLP 0002.003#118-s4-the-route — recover the existing root's public pool and live-read resources for actual scalar helper invocations in the inline program.
namespace SInline.RootScalarResources
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint
open RootSplit Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem paired_pools (buffers : RootBuffers a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    S4Shape.Callee.PoolsReady inlineProgram a d := by
   intro pool member
   have oldMember : pool ∈ S4Shape.V2.shapeProgram.constants := by
     rw [S4Shape.V2.constants_eq,←SInline.constants_eq]
     exact member
   exact paired_root_pools buffers pair pool oldMember

 theorem constants (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup inlineProgram vn d baseV)
    (source : S4Shape.Callee.PoolsReady lexerS3 a c) (target : S4Shape.Callee.PoolsReady inlineProgram a d) :
    ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
   intro pool member
   have inVariant : pool ∈ inlineProgram.constants := by rw [SInline.constants_eq]; exact member
   obtain ⟨placement,selected,sourceDescriptor,_⟩ := source pool member
   obtain ⟨other,selected',targetDescriptor,_⟩ := target pool inVariant
   have eq : other = placement := Option.some.inj (selected'.symm.trans selected)
   subst other
   exact (frozen.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
     sourceDescriptor rfl).trans
     (variant.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
       targetDescriptor rfl).symm

 theorem public_equal (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup inlineProgram vn d baseV)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    PublicEqual (Public a) baseF baseV := by
   intro addr visible
   simpa only [Projection.config,frozen.memory.1,frozen.memory.2,variant.memory.1,variant.memory.2] using pair.memory addr visible

 theorem same (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup inlineProgram vn d baseV)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    FragmentV1Machine.SameCaller lexerS3 a a baseF.state.mem baseV.state.mem := by
   refine ⟨rfl,rfl,rfl,rfl,rfl,rfl,?_⟩
   intro region member addr inside
   rw [frozen.memory.1,variant.memory.1]
   exact (pair.memory addr (caller_region_public member inside)).1.symm

 theorem scalar_state (current : Current a c s count)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_935 c t (fun _ => False) [])
    (effectV : Effect inlineRoot d u (fun _ => False) [])
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (memory : PublicEqual (Public a) t u)
    (readsF : ∀ name, name ≠ dst → t.frame.read t.state name = c.frame.read c.state name)
    (readsV : ∀ name, name ≠ dst → u.frame.read u.state name = d.frame.read d.state name)
    (outside : ∀ name ∈ Stages.readNames stage, name ≠ dst)
    (stateOutside : ∀ name ∈ stateKeep, name ≠ dst) :
    Current a t s count ∧ Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
   have liveAfter := Split.live_after live effectV
   refine ⟨current_after_scalar current effectF immutable (fun name member => readsF name (stateOutside name member)),?_⟩
   refine ⟨memory,?_,Projection.root_live u liveAfter,effectV.2.1.trans pair.callers,?_,?_⟩
   · intro name member
     change t.frame.buffer name = u.frame.buffer name
     rw [effectF.1,effectV.1]
     exact pair.buffers name member
   · intro name member
     have declared := RootProjection.stage_names stage name member
     exact (readsF name (outside name member)).trans ((pair.reads name member).trans
       ((Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape name declared).trans
         ((readsV name (outside name member)).symm.trans
           (Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals liveAfter.shape name declared).symm)))
   · change distinct (u.frame.buffers.map (·.name)) = true
     rw [effectV.1]
     exact pair.bufferDistinct

#print axioms scalar_state
end SInline.RootScalarResources
