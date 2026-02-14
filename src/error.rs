use std::fmt::Display;

use crate::{parse::Document, syntax::NodeType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    document: Document,
    /// The type of node which was being parsed.
    node_type: NodeType,
    expected: &'static str,
}

impl ParseError {
    pub fn new(document: Document, node_type: NodeType, expected: &'static str) -> Self {
        Self {
            document,
            node_type,
            expected,
        }
    }
}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Expected {} at {}",
            self.expected,
            self.document.column()
        )
    }
}
