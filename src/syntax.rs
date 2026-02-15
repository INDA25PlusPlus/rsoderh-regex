use std::{ops::Range, sync::Arc};

use anyhow::anyhow;

use crate::parse::{Document, Parser};

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum NodeType {
    Regex,
    MaybeAlternation,
    Alternation,
    MaybeConcatenation,
    Concatenation,
    MaybeEmptyAtom,
    Atom,
    Many,
    CharacterOrAlternation,
    Character,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Regex(pub Arc<MaybeAlternation>);

#[derive(Debug, PartialEq, Eq)]
pub enum MaybeAlternation {
    MaybeConcatenation(Arc<EmptyConcatenation>),
    Alteranation(Arc<Alternation>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Alternation {
    pub left: Arc<EmptyConcatenation>,
    pub right: Arc<MaybeAlternation>,
    pub(crate) span: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum EmptyConcatenation {
    MaybeConcatenation(Arc<MaybeConcatenation>),
    Empty(Range<usize>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum MaybeConcatenation {
    Atom(Arc<Atom>),
    Concatenation(Arc<Concatenation>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Concatenation {
    pub left: Arc<Atom>,
    pub right: Arc<MaybeConcatenation>,
    pub(crate) span: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Atom {
    Single(Arc<CharacterOrGrouped>),
    ZeroOrMore(Arc<ZeroOrMore>),
    OneOrMore(Arc<OneOrMore>),
    ZeroOrOne(Arc<ZeroOrOne>),
}

/// Represents a Kleene closure, i.e. zero or more repetitions of the inner expression.
#[derive(Debug, PartialEq, Eq)]
pub struct ZeroOrMore {
    pub value: Arc<CharacterOrGrouped>,
    pub(crate) span: Range<usize>,
}

/// Represents `.+`, i.e. one or more repetitions of the inner expression.
#[derive(Debug, PartialEq, Eq)]
pub struct OneOrMore {
    pub value: Arc<CharacterOrGrouped>,
    pub(crate) span: Range<usize>,
}

/// Represents `.?`, i.e. exactly one or none of the inner expression.
#[derive(Debug, PartialEq, Eq)]
pub struct ZeroOrOne {
    pub value: Arc<CharacterOrGrouped>,
    pub(crate) span: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CharacterOrGrouped {
    Character(Arc<Character>),
    Grouped(Arc<MaybeAlternation>, Range<usize>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Character {
    pub character: char,
    pub(crate) span: Range<usize>,
}

pub fn parse(mut document: Document) -> anyhow::Result<Regex> {
    let ast = Regex::parse_from(&mut document)
        .map_err(|error| anyhow!("{}", error))?
        .ok_or_else(|| anyhow!("Document didn't contain Regex"))?;

    if document.rest().len() != 0 {
        return Err(anyhow!("Parsing didn't consume entire document."));
    }

    Ok(ast)
}
