pub struct Utf8IndexIterator<'a> {
    head: &'a str,
    offset: usize,
}

impl<'a> Utf8IndexIterator<'a> {
    pub fn new(string: &'a str) -> Self {
        Self {
            head: string,
            offset: 0,
        }
    }

    fn decode_head(&mut self) -> usize {
        let len = char_len_from_first_byte(self.head[self.offset..].as_bytes()[0]);
        len
    }
}

impl<'a> Iterator for Utf8IndexIterator<'a> {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.head.len() == self.offset {
            return None;
        }
        let result = self.offset;
        self.offset += self.decode_head();
        Some(result)
    }
}

pub struct Utf8Iterator<'a> {
    head: &'a str,
}

impl<'a> Utf8Iterator<'a> {
    pub fn new(string: &'a str) -> Self {
        Self { head: string }
    }

    // fn head_char_slice(&self) ->

    fn decode_head(&mut self) -> Option<(char, usize)> {
        if self.head.len() == 0 {
            return None;
        }
        let len = char_len_from_first_byte(self.head.as_bytes()[0]);
        let codepoint = match &self.head.as_bytes()[0..len] {
            [a] => *a as u32 & 0b0111_1111,
            [a, b] => ((*a as u32 & 0b0001_1111) << 6) | *b as u32 & 0b0011_1111,
            [a, b, c] => {
                ((*a as u32 & 0b0000_1111) << 12)
                    | ((*b as u32 & 0b0011_1111) << 6)
                    | (*c as u32 & 0b0011_1111)
            }
            [a, b, c, d] => {
                ((*a as u32 & 0b0000_0111) << 18)
                    | ((*b as u32 & 0b0011_1111) << 12)
                    | ((*c as u32 & 0b0011_1111) << 6)
                    | (*d as u32 & 0b0011_1111)
            }
            _ => unreachable!(),
        };

        Some((char::from_u32(codepoint).unwrap(), len))
    }
}

/// Returns the length of a UTF-8 encoded character which has `first_byte` as its first byte.
fn char_len_from_first_byte(first_byte: u8) -> usize {
    match first_byte.leading_ones() {
        0 => 1,
        len @ 2..=4 => len as usize,
        leading => panic!(
            "Invalid UTF-8: {} leading ones at character boundary",
            leading
        ),
    }
}

impl<'a> Iterator for Utf8Iterator<'a> {
    type Item = char;
    fn next(&mut self) -> Option<Self::Item> {
        let (chr, len) = self.decode_head()?;
        self.head = &self.head[len..];
        Some(chr)
    }
}

pub struct Utf8CharIndexIterator<'a> {
    inner: Utf8Iterator<'a>,
}

impl<'a> Utf8CharIndexIterator<'a> {
    pub fn new(string: &'a str) -> Self {
        Self {
            inner: Utf8Iterator::new(string),
        }
    }
}

impl<'a> Iterator for Utf8CharIndexIterator<'a> {
    type Item = (char, usize);
    fn next(&mut self) -> Option<Self::Item> {
        self.inner.decode_head()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::utf8::{Utf8IndexIterator, Utf8Iterator};

    #[test]
    fn utf8_char_indices() {
        let string = "häy ✨ 👀";

        assert_eq!(
            Utf8IndexIterator::new(string).collect::<Vec<_>>(),
            vec![0, 1, 3, 4, 5, 8, 9],
        );
    }

    #[test]
    fn utf8_chars() {
        let string = "häy ✨ 👀";

        // Check that we've covered all character lengths.
        assert_eq!(
            string
                .chars()
                .map(char::len_utf8)
                .collect::<BTreeSet<usize>>(),
            BTreeSet::from([1, 2, 3, 4])
        );

        assert_eq!(
            Utf8Iterator::new(string).collect::<Vec<_>>(),
            vec!['h', 'ä', 'y', ' ', '✨', ' ', '👀'],
        );
    }
}
