use std::{
    cell::RefCell,
    fmt::{Debug, Display},
    ops::Range,
    sync::Arc,
};

use arc_slice::ArcSlice;

use crate::{
    error::ParseError,
    syntax::{
        Alternation, Atom, Character, CharacterOrGrouped, Concatenation, EmptyConcatenation,
        MaybeAlternation, MaybeConcatenation, NodeType, OneOrMore, Regex, ZeroOrMore, ZeroOrOne,
    },
    utf8::Utf8CharIndexIterator,
};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub column: usize,
}

impl Display for Column {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.column)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Document {
    document: ArcSlice<str>,
    /// Byte offset of remaining text in the original document.
    pos: RefCell<usize>,
}

impl Document {
    pub fn new(document: ArcSlice<str>) -> Self {
        Self {
            document: document,
            pos: RefCell::new(0),
        }
    }

    pub fn from_str(string: &str) -> Self {
        Self {
            document: ArcSlice::from_slice(string),
            pos: RefCell::new(0),
        }
    }

    pub fn pos(&self) -> usize {
        *self.pos.borrow()
    }

    pub fn set_pos(&self, pos: usize) {
        *self.pos.borrow_mut() = pos;
    }

    pub fn rest(&self) -> &str {
        &self.document[self.pos()..]
    }

    /// Calculates the 1-indexed column of the current document position.
    pub fn column(&self) -> Column {
        Column {
            column: self.pos() + 1,
        }
    }

    /// Calculates the 1-indexed line number and column for a byte offset.
    pub fn row_column_for_offset(&self, offset: usize) -> Column {
        Column { column: offset + 1 }
    }

    pub fn set_remaining_len(&self, len: usize) -> () {
        *self.pos.borrow_mut() = self.document.len() - len;
    }

    pub fn consume(&self, len: usize) -> () {
        *self.pos.borrow_mut() += len;
    }

    pub fn consume_char(&self) -> Option<char> {
        let (chr, len) = Utf8CharIndexIterator::new(self.rest()).next()?;
        *self.pos.borrow_mut() += len;
        Some(chr)
    }

    pub fn strip_char(&self, prefix: char) -> Option<()> {
        let (chr, len) = Utf8CharIndexIterator::new(self.rest()).next()?;

        if chr == prefix {
            *self.pos.borrow_mut() += len;
            Some(())
        } else {
            None
        }
    }
}

impl Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Document")
            .field("rest", &self.rest())
            .field("pos", &self.pos())
            .finish()
    }
}

pub trait Parser {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized;

    /// Get the range this node occupies in the source document as a pair of byte offsets.
    #[allow(dead_code)]
    fn span(&self) -> &Range<usize>;
}

impl Parser for Regex {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let Some(inner) = MaybeAlternation::parse_from(document)? else {
            return Ok(None);
        };
        Ok(Some(Self(inner.into())))
    }
    fn span(&self) -> &Range<usize> {
        self.0.span()
    }
}

impl Parser for MaybeAlternation {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        if let Some(node) = Alternation::parse_from(document)? {
            Ok(Some(Self::Alteranation(node.into())))
        } else if let Some(node) = EmptyConcatenation::parse_from(document)? {
            Ok(Some(Self::MaybeConcatenation(node.into())))
        } else {
            Ok(None)
        }
    }

    fn span(&self) -> &Range<usize> {
        match self {
            MaybeAlternation::MaybeConcatenation(node) => node.span(),
            MaybeAlternation::Alteranation(node) => node.span(),
        }
    }
}

impl Parser for Alternation {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();
        let Some(left) = EmptyConcatenation::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };
        let Some(_) = parsed_document.strip_char('|') else {
            return Ok(None);
        };
        let Some(right) = MaybeAlternation::parse_from(&mut parsed_document)? else {
            return Err(ParseError::new(
                parsed_document,
                NodeType::Alternation,
                "expression after alternation '|'",
            ));
        };

        *document = parsed_document;

        Ok(Some(Self {
            left: left.into(),
            right: right.into(),
            span: start..document.pos(),
        }))
    }

    fn span(&self) -> &Range<usize> {
        &self.span
    }
}

impl Parser for EmptyConcatenation {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        if let Some(node) = MaybeConcatenation::parse_from(document)? {
            Ok(Some(Self::MaybeConcatenation(node.into())))
        } else {
            Ok(Some(Self::Empty(document.pos()..document.pos())))
        }
    }

    fn span(&self) -> &Range<usize> {
        match self {
            EmptyConcatenation::MaybeConcatenation(node) => node.span(),
            EmptyConcatenation::Empty(span) => span,
        }
    }
}

impl Parser for MaybeConcatenation {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        if let Some(node) = Concatenation::parse_from(document)? {
            Ok(Some(Self::Concatenation(node.into())))
        } else if let Some(node) = Atom::parse_from(document)? {
            Ok(Some(Self::Atom(node.into())))
        } else {
            Ok(None)
        }
    }

    fn span(&self) -> &Range<usize> {
        match self {
            MaybeConcatenation::Atom(node) => node.span(),
            MaybeConcatenation::Concatenation(node) => node.span(),
        }
    }
}

impl Parser for Concatenation {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();
        let Some(left) = Atom::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };

        let Some(right) = MaybeConcatenation::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };

        *document = parsed_document;

        Ok(Some(Self {
            left: left.into(),
            right: right.into(),
            span: start..document.pos(),
        }))
    }

    fn span(&self) -> &Range<usize> {
        &self.span
    }
}

impl Parser for Atom {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        if let Some(many) = ZeroOrMore::parse_from(document)? {
            Ok(Some(Self::ZeroOrMore(many.into())))
        } else if let Some(many) = OneOrMore::parse_from(document)? {
            Ok(Some(Self::OneOrMore(many.into())))
        } else if let Some(one) = ZeroOrOne::parse_from(document)? {
            Ok(Some(Self::ZeroOrOne(one.into())))
        } else if let Some(single) = CharacterOrGrouped::parse_from(document)? {
            Ok(Some(Self::Single(single.into())))
        } else {
            Ok(None)
        }
    }

    fn span(&self) -> &Range<usize> {
        match self {
            Atom::Single(node) => node.span(),
            Atom::ZeroOrMore(node) => node.span(),
            Atom::OneOrMore(node) => node.span(),
            Atom::ZeroOrOne(node) => node.span(),
        }
    }
}

impl Parser for ZeroOrMore {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();
        let Some(value) = CharacterOrGrouped::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };

        if !parsed_document.strip_char('*').is_some() {
            return Ok(None);
            // return Err(ParseError::new(&mut parsed_document.clone(), NodeType::Many, "expected *"))
        }

        *document = parsed_document;

        Ok(Some(Self {
            value: Arc::new(value),
            span: start..document.pos(),
        }))
    }
    fn span(&self) -> &Range<usize> {
        &self.span
    }
}

impl Parser for OneOrMore {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();
        let Some(value) = CharacterOrGrouped::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };

        if !parsed_document.strip_char('+').is_some() {
            return Ok(None);
        }

        *document = parsed_document;

        Ok(Some(Self {
            value: Arc::new(value),
            span: start..document.pos(),
        }))
    }
    fn span(&self) -> &Range<usize> {
        &self.span
    }
}

impl Parser for ZeroOrOne {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();
        let Some(value) = CharacterOrGrouped::parse_from(&mut parsed_document)? else {
            return Ok(None);
        };

        if !parsed_document.strip_char('?').is_some() {
            return Ok(None);
        }

        *document = parsed_document;

        Ok(Some(Self {
            value: Arc::new(value),
            span: start..document.pos(),
        }))
    }
    fn span(&self) -> &Range<usize> {
        &self.span
    }
}

impl Parser for CharacterOrGrouped {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let mut parsed_document = document.clone();

        if let Some(_) = parsed_document.strip_char('(') {
            let Some(inner) = MaybeAlternation::parse_from(&mut parsed_document)? else {
                return Err(ParseError::new(
                    parsed_document,
                    NodeType::CharacterOrAlternation,
                    "expression after '('",
                ));
            };
            let Some(_) = parsed_document.strip_char(')') else {
                return Err(ParseError::new(
                    parsed_document,
                    NodeType::CharacterOrAlternation,
                    "')'",
                ));
            };

            *document = parsed_document;

            Ok(Some(Self::Grouped(inner.into(), start..document.pos())))
        } else {
            let Some(chr) = Character::parse_from(&mut parsed_document)? else {
                return Ok(None);
            };

            *document = parsed_document;

            Ok(Some(Self::Character(chr.into())))
        }
    }

    fn span(&self) -> &Range<usize> {
        match self {
            CharacterOrGrouped::Character(node) => node.span(),
            CharacterOrGrouped::Grouped(_, span) => span,
        }
    }
}

impl Parser for Character {
    fn parse_from(document: &mut Document) -> Result<Option<Self>, ParseError>
    where
        Self: Sized,
    {
        let start = document.pos();
        let parsed_document = document.clone();

        // TODO: Don't recognize characters like '(' or ')'

        let Some(next_char) = parsed_document.consume_char() else {
            return Ok(None);
        };

        let character = match next_char {
            '\\' => parsed_document.consume_char().ok_or_else(|| {
                ParseError::new(
                    parsed_document.clone(),
                    NodeType::Character,
                    "character to be escaped",
                )
            })?,
            '(' | ')' | '|' | '*' => return Ok(None),
            character => character,
        };

        *document = parsed_document;

        Ok(Some(Self {
            character: character,
            span: start..document.pos(),
        }))
    }

    fn span(&self) -> &Range<usize> {
        &self.span
    }
}
