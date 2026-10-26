import S4Homes.Recipe.Headline

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind the public recipe image to its checked snapshot.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe

theorem lexerImage_eq : Recipe.lexerImage = Recipe.R1.lexerImage :=
  Except.ok.inj (lexer_compiles.symm.trans R1.candidate_compiles)

#print axioms lexerImage_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe
