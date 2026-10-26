import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.ResolverTransport
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.StaticSlice

/-!
[observed] Resolver algebra transported through the existing S3 item map.
-- @ref LLP 0002.003#118-s4-the-route — preserve byte positions in configured slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item)

theorem resume_itemBytes_append (xs ys : List Item) : itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  induction xs with
  | nil => simp only [List.nil_append, itemBytes, Nat.zero_add]
  | cons item xs ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem itemBytes_instructions (instructions : List Arm64.Instr) :
    itemBytes (instructions.map Item.instruction) = 4 * instructions.length := by
  induction instructions with
  | nil => rfl
  | cons instruction instructions ih => simp [itemBytes, ih]; omega

theorem resolveItems_append (labels all : Labels) (head tail : List Item) (pc : Nat) :
    resolveItems labels all (head ++ tail) pc = (do
      let a ← resolveItems labels all head pc
      let b ← resolveItems labels all tail (pc + itemBytes head)
      return a ++ b) := by
  have same := Certificate.resolveItems_append labels all (head.map toS3Item) (tail.map toS3Item) pc
  simpa only [← List.map_append, resolveItems_transport, itemBytes_transport] using same

theorem resolveItems_length (items : List Item) (pc : Nat) (labels all : Labels)
    (instructions : List Arm64.Instr) (h : resolveItems labels all items pc = .ok instructions) :
    4 * instructions.length = itemBytes items := by
  have same := Simulation.Frames.resolveItems_length (items.map toS3Item) pc labels all instructions
    (by simpa only [resolveItems_transport] using h)
  simpa only [itemBytes_transport] using same
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
