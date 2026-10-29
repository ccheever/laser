import SClean.Split.Values.Source.PublicLowering
import SClean.Split.Values.Source.ConstantNames
import SClean.Split.Values.PoolNodes
import SClean.AccessComputations

/-!
[inferred] Pool-site facts concern finite source metadata and descriptor
origins, not an assumed memory-read equality. They identify the exact load
position while reusing the existing field recipe's source-address proof.
-- @ref LLP 0002.003#34-producers — bind canonical pool reads to the actual resolved source node.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure PoolFacts (p : Program) (image : Image) (codeBase : Addr) (a : EntryInput) (ir : Config) : Prop where
  shifted : a.imageBase = codeBase+72
  names : FrameNames ir.frame
  layout : p.layout "u8" = .ok sourceLayout
  nodes : ∀ node ∈ image.nodes, ∀ destination index field check,
    node.source = .statement (.load destination "$threshold" index field check) →
    node.function = "threshold_digit" ∧ node.code.startByte+4*node.code.wordLength = 19992 ∧ field = "value"
  homes : ∀ frame ∈ image.allocation.frames, frame.function = "threshold_digit" →
    ∀ home ∈ frame.homes, (S4Homes.R3.writeHomeCode frame home).length = 1

theorem pool_facts (caller : PublicLowering.Caller) (ir : Config) (names : ConfigNames ir) :
    PoolFacts SInline.inlineProgram SInline.inlineRecipeImage caller.input.imageBase caller.sourceInput ir := by
  refine ⟨rfl,names.1,?_,pool_node,pool_home⟩
  change lexerS3.layout "u8" = .ok sourceLayout
  rfl

def poolByteField : Field := ⟨"value",0,.int .w8 .unsigned⟩

theorem pool_field (p : Program) (image : Image) (codeBase : Addr) (a : EntryInput) (ir : Config)
    (pools : PoolFacts p image codeBase a ir)
    (name : Name) (buffer : Buffer) (index : Expr) (field : Field) (address : Addr)
    (constant : buffer.role = .constant) (lookup : ir.frame.buffer name = .ok buffer)
    (access : accessAddress p ir.frame ir.state name index "value" false = .ok (buffer,field,address,true)) :
    field = poolByteField := by
  have named := pools.names buffer (BufferProvenance.buffer_member ir.frame name buffer lookup) constant
  obtain ⟨layout,width,bits,_found,layoutFound,_valid,fieldFound,_evaluated,_address,_checked⟩ :=
    AccessComputations.parts p ir.frame ir.state name "value" index false buffer field address access
  rw [named.2,pools.layout] at layoutFound
  have same : sourceLayout = layout := Except.ok.inj layoutFound
  subst layout
  have selected : some poolByteField = some field := by
    simpa only [sourceLayout,poolByteField,List.find?_cons,beq_self_eq_true,↓reduceIte] using fieldFound
  exact (Option.some.inj selected).symm

#print axioms pool_facts
#print axioms pool_field
end SClean.Split.Values.Source
