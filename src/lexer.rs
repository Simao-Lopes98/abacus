//! Turns an input line into tokens. SI prefixes attached to a number literal
//! are applied here, so the parser only ever sees plain `f64` values.

use crate::error::Error;
use crate::format::prefix_factor;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Assign,
    /// `->` or the keyword `to`
    Arrow,
}

/// A token together with its starting position (in chars) in the input.
pub type Spanned = (Token, usize);

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn tokenize(input: &str) -> Result<Vec<Spanned>, Error> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        let start = i;

        if c.is_whitespace() {
            i += 1;
            continue;
        }

        if c.is_ascii_digit() || c == '.' {
            let (value, next) = lex_number(&chars, i)?;
            tokens.push((Token::Number(value), start));
            i = next;
            continue;
        }

        if is_ident_start(c) {
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let tok = if word == "to" {
                Token::Arrow
            } else {
                Token::Ident(word)
            };
            tokens.push((tok, start));
            continue;
        }

        let tok = match c {
            '+' => Token::Plus,
            '-' if chars.get(i + 1) == Some(&'>') => {
                i += 1;
                Token::Arrow
            }
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            '=' => Token::Assign,
            _ => return Err(Error::at(format!("unexpected character '{c}'"), start)),
        };
        i += 1;
        tokens.push((tok, start));
    }

    Ok(tokens)
}

/// Lexes a number literal starting at `i`, including an optional exponent and
/// an optional SI prefix suffix. Returns the value and the index after it.
fn lex_number(chars: &[char], mut i: usize) -> Result<(f64, usize), Error> {
    let start = i;
    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
        i += 1;
    }

    // Exponent: only when `e`/`E` is followed by a digit or a sign and a digit.
    if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
        let mut j = i + 1;
        if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
            j += 1;
        }
        if j < chars.len() && chars[j].is_ascii_digit() {
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        }
    }

    let text: String = chars[start..i].iter().collect();
    let mut value: f64 = text
        .parse()
        .map_err(|_| Error::at(format!("invalid number '{text}'"), start))?;

    // Prefix suffix: the whole word glued to the number must be one prefix letter.
    if i < chars.len() && is_ident_start(chars[i]) {
        let suffix_start = i;
        while i < chars.len() && is_ident_char(chars[i]) {
            i += 1;
        }
        let suffix: String = chars[suffix_start..i].iter().collect();
        let factor = prefix_factor(&suffix).ok_or_else(|| {
            Error::at(
                format!("unknown prefix '{suffix}' (use f p n u m k M G T)"),
                suffix_start,
            )
        })?;
        value *= factor;
    }

    Ok((value, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(input: &str) -> f64 {
        match tokenize(input).unwrap().as_slice() {
            [(Token::Number(v), _)] => *v,
            other => panic!("expected one number, got {other:?}"),
        }
    }

    fn close(a: f64, b: f64) -> bool {
        ((a - b) / b).abs() < 1e-12
    }

    #[test]
    fn prefixes() {
        assert!(close(num("4.7k"), 4700.0));
        assert!(close(num("4.7K"), 4700.0));
        assert!(close(num("2.2u"), 2.2e-6));
        assert!(close(num("2.2µ"), 2.2e-6));
        assert!(close(num("3f"), 3e-15));
        assert!(close(num("10m"), 0.01));
        assert!(close(num("10M"), 1e7));
        assert!(close(num("1T"), 1e12));
    }

    #[test]
    fn exponents() {
        assert!(close(num("2e-3"), 2e-3));
        assert!(close(num("1e3k"), 1e6));
        assert!(close(num(".5"), 0.5));
    }

    #[test]
    fn bad_suffix() {
        assert!(tokenize("10x").is_err());
        assert!(tokenize("10mn").is_err());
        assert!(tokenize("2e").is_err());
    }

    #[test]
    fn arrow_and_to() {
        let t = tokenize("10m -> n").unwrap();
        assert_eq!(t[1].0, Token::Arrow);
        let t = tokenize("10m to n").unwrap();
        assert_eq!(t[1].0, Token::Arrow);
        assert_eq!(t[2].0, Token::Ident("n".into()));
    }
}
