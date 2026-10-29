import SClean.All

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — strict required statement pin; absence must fail this command.
example : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
    SClean.cleanImage.toArtifact := SClean.lexer_clean_refines
#print axioms SClean.lexer_clean_refines
