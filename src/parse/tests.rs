use crate::{
    parse::{Document, Parser},
    syntax::{
        Alternation, Atom, Character, CharacterOrGrouped, Concatenation, EmptyConcatenation,
        MaybeAlternation, MaybeConcatenation, Regex, ZeroOrMore,
    },
};

macro_rules! assert_parse {
    ($node_type:ty, $document:expr, $result:expr $(,)?) => {
        let parsed = <$node_type>::parse_from(&mut $document);
        similar_asserts::assert_eq!($document.rest().len(), 0);
        similar_asserts::assert_eq!(parsed, $result,);
    };
}

#[test]
fn parse_empty_regex() {
    let mut document = Document::from_str("");
    assert_parse!(
        Regex,
        document,
        Ok(Some(Regex(
            MaybeAlternation::MaybeConcatenation(EmptyConcatenation::Empty(0..0).into(),).into()
        ))),
    );
}

#[test]
fn parse_alternation() {
    let mut document = Document::from_str("a|b");
    assert_parse!(
        Alternation,
        document,
        Ok(Some(Alternation {
            left: EmptyConcatenation::MaybeConcatenation(
                MaybeConcatenation::Atom(
                    Atom::Single(
                        CharacterOrGrouped::Character(
                            Character {
                                character: 'a',
                                span: 0..1,
                            }
                            .into()
                        )
                        .into()
                    )
                    .into()
                )
                .into()
            )
            .into(),
            right: MaybeAlternation::MaybeConcatenation(
                EmptyConcatenation::MaybeConcatenation(
                    MaybeConcatenation::Atom(
                        Atom::Single(
                            CharacterOrGrouped::Character(
                                Character {
                                    character: 'b',
                                    span: 2..3,
                                }
                                .into()
                            )
                            .into()
                        )
                        .into()
                    )
                    .into()
                )
                .into()
            )
            .into(),
            span: 0..3,
        })),
    );
}

#[test]
fn parse_empty_right() {
    let mut document = Document::from_str("a|");
    assert_parse!(
        Alternation,
        document,
        Ok(Some(Alternation {
            left: EmptyConcatenation::MaybeConcatenation(
                MaybeConcatenation::Atom(
                    Atom::Single(
                        CharacterOrGrouped::Character(
                            Character {
                                character: 'a',
                                span: 0..1,
                            }
                            .into()
                        )
                        .into()
                    )
                    .into()
                )
                .into()
            )
            .into(),
            right: MaybeAlternation::MaybeConcatenation(EmptyConcatenation::Empty(2..2).into())
                .into(),
            span: 0..2,
        })),
    );
}

#[test]
fn parse_empty_left() {
    let mut document = Document::from_str("|a");
    assert_parse!(
        Alternation,
        document,
        Ok(Some(Alternation {
            left: EmptyConcatenation::Empty(0..0).into(),
            right: MaybeAlternation::MaybeConcatenation(
                EmptyConcatenation::MaybeConcatenation(
                    MaybeConcatenation::Atom(
                        Atom::Single(
                            CharacterOrGrouped::Character(
                                Character {
                                    character: 'a',
                                    span: 1..2,
                                }
                                .into()
                            )
                            .into()
                        )
                        .into()
                    )
                    .into()
                )
                .into()
            )
            .into(),
            span: 0..2,
        })),
    );
}

// #[test]
// fn parse_empty_right() {
//     let mut document = Document::from_str("a|");
//     assert_parse!(
//         Alternation,
//         document,
//         Ok(Some(Regex(
//             MaybeAlternation::MaybeConcatenation(
//                 EmptyConcatenation::MaybeConcatenation(
//                     MaybeConcatenation::Concatenation(
//                         Concatenation {
//                             left: Atom::Single().into()
//                         }.into()
//                     ).into()
//                 ).into()
//             )
//             .into()
//         ))),
//     );
// }

#[test]
fn parse_group_concatenation_many_alternation() {
    let mut document = Document::from_str("(ab)*|cd");
    assert_parse!(
        Regex,
        document,
        Ok(Some(Regex(
            MaybeAlternation::Alteranation(
                Alternation {
                    left: EmptyConcatenation::MaybeConcatenation(
                        MaybeConcatenation::Atom(
                            Atom::ZeroOrMore(
                                ZeroOrMore {
                                    value: CharacterOrGrouped::Grouped(
                                        MaybeAlternation::MaybeConcatenation(
                                            EmptyConcatenation::MaybeConcatenation(
                                                MaybeConcatenation::Concatenation(
                                                    Concatenation {
                                                        left: Atom::Single(
                                                            CharacterOrGrouped::Character(
                                                                Character {
                                                                    character: 'a',
                                                                    span: 1..2,
                                                                }
                                                                .into()
                                                            )
                                                            .into()
                                                        )
                                                        .into(),
                                                        right: MaybeConcatenation::Atom(
                                                            Atom::Single(
                                                                CharacterOrGrouped::Character(
                                                                    Character {
                                                                        character: 'b',
                                                                        span: 2..3,
                                                                    }
                                                                    .into()
                                                                )
                                                                .into()
                                                            )
                                                            .into()
                                                        )
                                                        .into(),
                                                        span: 1..3,
                                                    }
                                                    .into()
                                                )
                                                .into()
                                            )
                                            .into()
                                        )
                                        .into(),
                                        0..4,
                                    )
                                    .into(),
                                    span: 0..5,
                                }
                                .into()
                            )
                            .into()
                        )
                        .into()
                    )
                    .into(),
                    right: MaybeAlternation::MaybeConcatenation(
                        EmptyConcatenation::MaybeConcatenation(
                            MaybeConcatenation::Concatenation(
                                Concatenation {
                                    left: Atom::Single(
                                        CharacterOrGrouped::Character(
                                            Character {
                                                character: 'c',
                                                span: 6..7,
                                            }
                                            .into()
                                        )
                                        .into()
                                    )
                                    .into(),
                                    right: MaybeConcatenation::Atom(
                                        Atom::Single(
                                            CharacterOrGrouped::Character(
                                                Character {
                                                    character: 'd',
                                                    span: 7..8,
                                                }
                                                .into()
                                            )
                                            .into()
                                        )
                                        .into()
                                    )
                                    .into(),
                                    span: 6..8,
                                }
                                .into()
                            )
                            .into()
                        )
                        .into()
                    )
                    .into(),
                    span: 0..8
                }
                .into()
            )
            .into()
        ))),
    );
}
