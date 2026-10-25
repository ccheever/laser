import Validator.Showcase.LexerLeaf.Scanners.Common

/-!
[inferred] The identifier summary is invoked after real fresh-cell preparation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — vendor-to-identifier call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config}

def identFrame (k : Nat) (buffers : List Buffer) : Frame :=
  ⟨"ident_end", [⟨⟨"start@811",(.int .w64 .unsigned .size),"start@811"⟩,k+0,k+0⟩,
    ⟨⟨"limit@824",(.int .w64 .unsigned .size),"limit@824"⟩,k+1,k+1⟩,
    ⟨⟨"$initializer0",(.int .w64 .unsigned .size),"$initializer0"⟩,k+2,k+2⟩,
    ⟨⟨"i@857",(.int .w64 .unsigned .size),"i@857"⟩,k+3,k+3⟩,
    ⟨⟨"$lhs1",(.int .w64 .unsigned .size),"$lhs1"⟩,k+4,k+4⟩,
    ⟨⟨"$rhs2",(.int .w64 .unsigned .size),"$rhs2"⟩,k+5,k+5⟩,
    ⟨⟨"$shortCircuitLeft3",.bool,"$shortCircuitLeft3"⟩,k+6,k+6⟩,
    ⟨⟨"$shortCircuitResult4",.bool,"$shortCircuitResult4"⟩,k+7,k+7⟩,
    ⟨⟨"$index5",(.int .w64 .unsigned .size),"$index5"⟩,k+8,k+8⟩,
    ⟨⟨"$loadField6",(.int .w8 .unsigned .machine),"$loadField6"⟩,k+9,k+9⟩,
    ⟨⟨"$eagerPredicateArgument7",(.int .w8 .unsigned .machine),"$eagerPredicateArgument7"⟩,k+10,k+10⟩,
    ⟨⟨"$eagerPredicateArgument8",(.int .w8 .unsigned .machine),"$eagerPredicateArgument8"⟩,k+11,k+11⟩,
    ⟨⟨"$lhs9",(.int .w8 .unsigned .machine),"$lhs9"⟩,k+12,k+12⟩,
    ⟨⟨"$rhs10",(.int .w8 .unsigned .machine),"$rhs10"⟩,k+13,k+13⟩,
    ⟨⟨"$shortCircuitLeft11",.bool,"$shortCircuitLeft11"⟩,k+14,k+14⟩,
    ⟨⟨"$shortCircuitResult12",.bool,"$shortCircuitResult12"⟩,k+15,k+15⟩,
    ⟨⟨"$lhs13",(.int .w8 .unsigned .machine),"$lhs13"⟩,k+16,k+16⟩,
    ⟨⟨"$rhs14",(.int .w8 .unsigned .machine),"$rhs14"⟩,k+17,k+17⟩,
    ⟨⟨"$shortCircuitLeft15",.bool,"$shortCircuitLeft15"⟩,k+18,k+18⟩,
    ⟨⟨"$shortCircuitResult16",.bool,"$shortCircuitResult16"⟩,k+19,k+19⟩,
    ⟨⟨"$lhs17",(.int .w8 .unsigned .machine),"$lhs17"⟩,k+20,k+20⟩,
    ⟨⟨"$rhs18",(.int .w8 .unsigned .machine),"$rhs18"⟩,k+21,k+21⟩,
    ⟨⟨"$shortCircuitLeft19",.bool,"$shortCircuitLeft19"⟩,k+22,k+22⟩,
    ⟨⟨"$shortCircuitResult20",.bool,"$shortCircuitResult20"⟩,k+23,k+23⟩,
    ⟨⟨"$lhs21",(.int .w8 .unsigned .machine),"$lhs21"⟩,k+24,k+24⟩,
    ⟨⟨"$rhs22",(.int .w8 .unsigned .machine),"$rhs22"⟩,k+25,k+25⟩,
    ⟨⟨"$shortCircuitLeft23",.bool,"$shortCircuitLeft23"⟩,k+26,k+26⟩,
    ⟨⟨"$shortCircuitResult24",.bool,"$shortCircuitResult24"⟩,k+27,k+27⟩,
    ⟨⟨"$eagerPredicateArgument25",(.int .w8 .unsigned .machine),"$eagerPredicateArgument25"⟩,k+28,k+28⟩,
    ⟨⟨"$lhs26",(.int .w8 .unsigned .machine),"$lhs26"⟩,k+29,k+29⟩,
    ⟨⟨"$rhs27",(.int .w8 .unsigned .machine),"$rhs27"⟩,k+30,k+30⟩,
    ⟨⟨"$shortCircuitLeft28",.bool,"$shortCircuitLeft28"⟩,k+31,k+31⟩,
    ⟨⟨"$shortCircuitResult29",.bool,"$shortCircuitResult29"⟩,k+32,k+32⟩,
    ⟨⟨"$lhs30",(.int .w8 .unsigned .machine),"$lhs30"⟩,k+33,k+33⟩,
    ⟨⟨"$rhs31",(.int .w8 .unsigned .machine),"$rhs31"⟩,k+34,k+34⟩,
    ⟨⟨"$shortCircuitLeft32",.bool,"$shortCircuitLeft32"⟩,k+35,k+35⟩,
    ⟨⟨"$shortCircuitResult33",.bool,"$shortCircuitResult33"⟩,k+36,k+36⟩,
    ⟨⟨"$equalityLeft34",(.int .w8 .unsigned .machine),"$equalityLeft34"⟩,k+37,k+37⟩,
    ⟨⟨"$equalityRight35",(.int .w8 .unsigned .machine),"$equalityRight35"⟩,k+38,k+38⟩,
    ⟨⟨"$shortCircuitLeft36",.bool,"$shortCircuitLeft36"⟩,k+39,k+39⟩,
    ⟨⟨"$shortCircuitResult37",.bool,"$shortCircuitResult37"⟩,k+40,k+40⟩,
    ⟨⟨"$index38",(.int .w64 .unsigned .size),"$index38"⟩,k+41,k+41⟩,
    ⟨⟨"$loadField39",(.int .w8 .unsigned .machine),"$loadField39"⟩,k+42,k+42⟩,
    ⟨⟨"$equalityLeft40",(.int .w8 .unsigned .machine),"$equalityLeft40"⟩,k+43,k+43⟩,
    ⟨⟨"$equalityRight41",(.int .w8 .unsigned .machine),"$equalityRight41"⟩,k+44,k+44⟩,
    ⟨⟨"$shortCircuitLeft42",.bool,"$shortCircuitLeft42"⟩,k+45,k+45⟩,
    ⟨⟨"$shortCircuitResult43",.bool,"$shortCircuitResult43"⟩,k+46,k+46⟩,
    ⟨⟨"$lhs44",(.int .w64 .unsigned .size),"$lhs44"⟩,k+47,k+47⟩,
    ⟨⟨"$rhs45",(.int .w64 .unsigned .size),"$rhs45"⟩,k+48,k+48⟩,
    ⟨⟨"$callArgument46",(.int .w64 .unsigned .size),"$callArgument46"⟩,k+49,k+49⟩,
    ⟨⟨"$callResult47",(.int .w8 .unsigned .machine),"$callResult47"⟩,k+50,k+50⟩,
    ⟨⟨"$eagerPredicateArgument48",(.int .w8 .unsigned .machine),"$eagerPredicateArgument48"⟩,k+51,k+51⟩,
    ⟨⟨"$lhs49",(.int .w8 .unsigned .machine),"$lhs49"⟩,k+52,k+52⟩,
    ⟨⟨"$rhs50",(.int .w8 .unsigned .machine),"$rhs50"⟩,k+53,k+53⟩,
    ⟨⟨"$shortCircuitLeft51",.bool,"$shortCircuitLeft51"⟩,k+54,k+54⟩,
    ⟨⟨"$shortCircuitResult52",.bool,"$shortCircuitResult52"⟩,k+55,k+55⟩,
    ⟨⟨"$lhs53",(.int .w8 .unsigned .machine),"$lhs53"⟩,k+56,k+56⟩,
    ⟨⟨"$rhs54",(.int .w8 .unsigned .machine),"$rhs54"⟩,k+57,k+57⟩,
    ⟨⟨"$shortCircuitLeft55",.bool,"$shortCircuitLeft55"⟩,k+58,k+58⟩,
    ⟨⟨"$shortCircuitResult56",.bool,"$shortCircuitResult56"⟩,k+59,k+59⟩,
    ⟨⟨"$lhs57",(.int .w8 .unsigned .machine),"$lhs57"⟩,k+60,k+60⟩,
    ⟨⟨"$rhs58",(.int .w8 .unsigned .machine),"$rhs58"⟩,k+61,k+61⟩,
    ⟨⟨"$shortCircuitLeft59",.bool,"$shortCircuitLeft59"⟩,k+62,k+62⟩,
    ⟨⟨"$shortCircuitResult60",.bool,"$shortCircuitResult60"⟩,k+63,k+63⟩,
    ⟨⟨"$lhs61",(.int .w8 .unsigned .machine),"$lhs61"⟩,k+64,k+64⟩,
    ⟨⟨"$rhs62",(.int .w8 .unsigned .machine),"$rhs62"⟩,k+65,k+65⟩,
    ⟨⟨"$compoundPlace63",(.int .w64 .unsigned .size),"$compoundPlace63"⟩,k+66,k+66⟩,
    ⟨⟨"$assignmentRhs64",(.int .w64 .unsigned .size),"$assignmentRhs64"⟩,k+67,k+67⟩], buffers,[.int .w64 .unsigned .size]⟩

def identCallee (a : EntryInput) (c : Config) (dst : Name) (start limit : Nat) : Config :=
  { state := (({c.state with nextCell := c.state.nextCell+68}).setCell c.state.nextCell (u64 start)).setCell (c.state.nextCell+1) (u64 limit)
    frame := identFrame c.state.nextCell
      (⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ :: c.frame.buffers.filter (·.role == .constant))
    todo := []
    callers := ⟨c.frame,c.todo,[dst]⟩ :: c.callers }

theorem ident_frame_cells (k : Nat) (buffers : List Buffer) :
    (identFrame k buffers).bindings.map (·.cell) = (List.range 68).map (k+·) := rfl

theorem ident_frame_roots (k : Nat) (buffers : List Buffer) :
    (identFrame k buffers).bindings.map (·.root) = (List.range 68).map (k+·) := rfl

theorem ident_frame_distinct (k : Nat) (buffers : List Buffer) : CellDistinct (identFrame k buffers) := by
  rw [CellDistinct,ident_frame_cells]
  exact List.Pairwise.map _ (fun _ _ h he => h (Nat.add_left_cancel he)) List.nodup_range

theorem ident_frame_decl_roots (k : Nat) (buffers : List Buffer) :
    ((identFrame k buffers).bindings.map (·.decl.root)).Nodup := by
  simp only [identFrame,List.map_cons,List.map_nil]
  decide


end Validator.Showcase.FragmentV1.Lexer.Scanners
