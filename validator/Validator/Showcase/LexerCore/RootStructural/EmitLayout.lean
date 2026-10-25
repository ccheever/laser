import Validator.Showcase.LexerCore.RootStructural.EmitMetadata

/-!
[observed] Explicit projection of emit's forty local bindings after borrowing.
This closed shape certificate avoids re-evaluating root-name searches in each
metadata obligation. Lean checks its equality to the computed allocation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compact kernel-checked frame certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
set_option maxRecDepth 16384

def emitLayout (base : Nat) (slots : StateSlots) : List Binding :=
  [⟨⟨"kind@937",(.int .w32 .unsigned .machine),"kind@937"⟩,base,base⟩,
   ⟨⟨"begin@948",(.int .w64 .unsigned .size),"begin@948"⟩,base+1,base+1⟩,
   ⟨⟨"end@961",(.int .w64 .unsigned .size),"end@961"⟩,base+2,base+2⟩,
   ⟨⟨"col@972",(.int .w64 .unsigned .size),"col@972"⟩,base+3,base+3⟩,
   ⟨⟨"s@989.ntok",(.int .w64 .unsigned .size),"s@989"⟩,slots.ntok,slots.root⟩,
   ⟨⟨"s@989.nref",(.int .w64 .unsigned .size),"s@989"⟩,slots.nref,slots.root⟩,
   ⟨⟨"s@989.depth",(.int .w64 .unsigned .size),"s@989"⟩,slots.depth,slots.root⟩,
   ⟨⟨"s@989.line",(.int .w32 .unsigned .machine),"s@989"⟩,slots.line,slots.root⟩,
   ⟨⟨"s@989.base",(.int .w64 .unsigned .size),"s@989"⟩,slots.base,slots.root⟩,
   ⟨⟨"s@989.seen",(.int .w64 .unsigned .size),"s@989"⟩,slots.seen,slots.root⟩,
   ⟨⟨"s@989.first",(.int .w32 .unsigned .machine),"s@989"⟩,slots.first,slots.root⟩,
   ⟨⟨"s@989.second",(.int .w32 .unsigned .machine),"s@989"⟩,slots.second,slots.root⟩,
   ⟨⟨"$equalityLeft0",(.int .w64 .unsigned .size),"$equalityLeft0"⟩,base+12,base+12⟩,
   ⟨⟨"$equalityRight1",(.int .w64 .unsigned .size),"$equalityRight1"⟩,base+13,base+13⟩,
   ⟨⟨"$index2",(.int .w64 .unsigned .size),"$index2"⟩,base+14,base+14⟩,
   ⟨⟨"$conversionArg3",(.int .w64 .unsigned .size),"$conversionArg3"⟩,base+15,base+15⟩,
   ⟨⟨"$optionPayload4",(.int .w32 .unsigned .machine),"$optionPayload4"⟩,base+16,base+16⟩,
   ⟨⟨"$receiver5",.bool,"$receiver5"⟩,base+17,base+17⟩,
   ⟨⟨"$receiver6",(.int .w32 .unsigned .machine),"$receiver6"⟩,base+18,base+18⟩,
   ⟨⟨"$assignmentRhs7",(.int .w32 .unsigned .machine),"$assignmentRhs7"⟩,base+19,base+19⟩,
   ⟨⟨"$index8",(.int .w64 .unsigned .size),"$index8"⟩,base+20,base+20⟩,
   ⟨⟨"$conversionArg9",(.int .w64 .unsigned .size),"$conversionArg9"⟩,base+21,base+21⟩,
   ⟨⟨"$optionPayload10",(.int .w32 .unsigned .machine),"$optionPayload10"⟩,base+22,base+22⟩,
   ⟨⟨"$receiver11",.bool,"$receiver11"⟩,base+23,base+23⟩,
   ⟨⟨"$receiver12",(.int .w32 .unsigned .machine),"$receiver12"⟩,base+24,base+24⟩,
   ⟨⟨"$assignmentRhs13",(.int .w32 .unsigned .machine),"$assignmentRhs13"⟩,base+25,base+25⟩,
   ⟨⟨"$index14",(.int .w64 .unsigned .size),"$index14"⟩,base+26,base+26⟩,
   ⟨⟨"$assignmentRhs15",(.int .w32 .unsigned .machine),"$assignmentRhs15"⟩,base+27,base+27⟩,
   ⟨⟨"$index16",(.int .w64 .unsigned .size),"$index16"⟩,base+28,base+28⟩,
   ⟨⟨"$conversionArg17",(.int .w64 .unsigned .size),"$conversionArg17"⟩,base+29,base+29⟩,
   ⟨⟨"$optionPayload18",(.int .w32 .unsigned .machine),"$optionPayload18"⟩,base+30,base+30⟩,
   ⟨⟨"$receiver19",.bool,"$receiver19"⟩,base+31,base+31⟩,
   ⟨⟨"$receiver20",(.int .w32 .unsigned .machine),"$receiver20"⟩,base+32,base+32⟩,
   ⟨⟨"$lhs21",(.int .w32 .unsigned .machine),"$lhs21"⟩,base+33,base+33⟩,
   ⟨⟨"$rhs22",(.int .w64 .signed .i53),"$rhs22"⟩,base+34,base+34⟩,
   ⟨⟨"$lhs23",(.int .w32 .unsigned .machine),"$lhs23"⟩,base+35,base+35⟩,
   ⟨⟨"$rhs24",(.int .w32 .unsigned .machine),"$rhs24"⟩,base+36,base+36⟩,
   ⟨⟨"$assignmentRhs25",(.int .w32 .unsigned .machine),"$assignmentRhs25"⟩,base+37,base+37⟩,
   ⟨⟨"$compoundPlace26",(.int .w64 .unsigned .size),"$compoundPlace26"⟩,base+38,base+38⟩,
   ⟨⟨"$assignmentRhs27",(.int .w64 .unsigned .size),"$assignmentRhs27"⟩,base+39,base+39⟩]

 theorem emit_bindings_layout (base : Nat) (slots : StateSlots) :
    emitBindings base slots = emitLayout base slots := rfl

#print axioms emit_bindings_layout
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
