import SInline.RootReplay
import SInline.RootRefusalStage

-- @ref LLP 0002.003#118-s4-the-route — the whole root replay now has just one residual indentation/scanner transition.
namespace SInline.RootReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootJoint

def IndentationScan : Prop := ∀ a base c d, RootCheckpoints.Facts a (.afterSnapshot base) c d →
  ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery base) t u

theorem rows_of_indentation (row : IndentationScan) : Rows :=
  ⟨row,RootRefusal.replay⟩

#print axioms rows_of_indentation
end SInline.RootReplay
