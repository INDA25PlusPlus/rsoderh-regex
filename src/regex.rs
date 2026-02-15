use crate::{
    automata::{self, dfa},
    parse::Document,
    syntax,
    utf8::{Utf8IndexIterator, Utf8Iterator},
};

pub struct Regex {
    dfa: dfa::Dfa,
}

impl Regex {
    pub fn compile(regex: &str) -> anyhow::Result<Self> {
        let ast = syntax::parse(Document::from_str(regex))?;
        let dfa = automata::from_regex(ast);

        Ok(Self { dfa })
    }

    /// Searches `string` for match, and returns the index of the first occurrence if found.
    pub fn find(&self, string: &str) -> Option<usize> {
        for start in Utf8IndexIterator::new(string) {
            let inputs = Utf8Iterator::new(&string[start..]).map(|chr| dfa::Input::Character(chr));

            if let Some(_) = self.dfa.execute(inputs, false) {
                return Some(start);
            };
        }

        // Didn't find a match at any index.
        None
    }

    /// Tests if this regex matches the entire string.
    pub fn matches_all(&self, string: &str) -> bool {
        let inputs = Utf8Iterator::new(&string)
            .map(|chr| dfa::Input::Character(chr))
            .collect::<Box<[_]>>();
        let inputs_len = inputs.len();

        let Some(len) = self.dfa.execute(inputs, true) else {
            // Didn't find a match.
            return false;
        };
        if len != inputs_len {
            // Match didn't match entire string.
            return false;
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use crate::regex::Regex;

    #[test]
    fn regex_example_matches_all() {
        let regex = Regex::compile("(ab)*|cd").unwrap();

        assert_eq!(regex.matches_all("abababab"), true);
        assert_eq!(regex.matches_all(""), true);
        assert_eq!(regex.matches_all("cd"), true);
        assert_eq!(regex.matches_all("c"), false);
    }

    #[test]
    fn regex_example_find() {
        let regex = Regex::compile("ab(ab)*|cd").unwrap();

        assert_eq!(regex.find("Hi abba!"), Some(3));
        assert_eq!(regex.find("something else"), None);
    }

    #[test]
    fn regex_one_or_more() {
        let regex = Regex::compile("(ab)+").unwrap();

        assert_eq!(regex.matches_all("ab"), true);
        assert_eq!(regex.matches_all(""), false);
    }

    #[test]
    fn regex_zero_or_one() {
        let regex = Regex::compile("(ab)?").unwrap();

        assert_eq!(regex.matches_all("ab"), true);
        assert_eq!(regex.matches_all(""), true);
        assert_eq!(regex.matches_all("something else"), false);
    }
}
