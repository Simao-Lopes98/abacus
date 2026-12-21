//! Recursive-descent parser.
//!
//! ```text
//! statement := [IDENT '='] expr [('->' | 'to') target]
//! expr      := term (('+' | '-') term)*
//! term      := unary (('*' | '/' | '%') unary)*
//! unary     := ('-' | '+') unary | power
//! power     := primary ['^' unary]          (right-associative)
//! primary   := NUMBER | IDENT | IDENT '(' [expr (',' expr)*] ')' | '(' expr ')'
//! ```

use crate::error::Error;
use crate::format::Target;
use crate::lexer::{Spanned, Token};

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(String, usize),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>, usize),
    Call(String, Vec<Expr>, usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub assign: Option<String>,
    pub expr: Expr,
    pub target: Target,
}

struct Parser {
    tokens: Vec<Spanned>,
    pos: usize,
    end: usize,
}

pub fn parse(tokens: Vec<Spanned>, input_len: usize) -> Result<Statement, Error> {
    let mut p = Parser {
        tokens,
        pos: 0,
        end: input_len,
    };
    p.statement()
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }

    fn here(&self) -> usize {
        self.tokens.get(self.pos).map_or(self.end, |&(_, p)| p)
    }

    fn next(&mut self) -> Option<Spanned> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn eat(&mut self, tok: &Token) -> bool {
        if self.peek() == Some(tok) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, tok: &Token, what: &str) -> Result<(), Error> {
        if self.eat(tok) {
            Ok(())
        } else {
            Err(Error::at(format!("expected {what}"), self.here()))
        }
    }

    fn statement(&mut self) -> Result<Statement, Error> {
        let mut assign = None;
        if let (Some((Token::Ident(name), _)), Some((Token::Assign, _))) =
            (self.tokens.first(), self.tokens.get(1))
        {
            assign = Some(name.clone());
            self.pos = 2;
        }

        let expr = self.expr()?;

        let mut target = Target::Eng;
        if self.eat(&Token::Arrow) {
            let at = self.here();
            let name = match self.next() {
                Some((Token::Ident(s), _)) => s,
                Some((Token::Number(1.0), _)) => "1".into(),
                _ => return Err(Error::at("expected a prefix, 'base', 'eng' or 'sci'", at)),
            };
            target = Target::parse(&name)
                .ok_or_else(|| Error::at(format!("unknown conversion target '{name}'"), at))?;
        }

        if self.pos < self.tokens.len() {
            return Err(Error::at("unexpected input", self.here()));
        }
        Ok(Statement {
            assign,
            expr,
            target,
        })
    }

    fn expr(&mut self) -> Result<Expr, Error> {
        let mut lhs = self.term()?;
        loop {
            let at = self.here();
            let op = match self.peek() {
                Some(Token::Plus) => BinOp::Add,
                Some(Token::Minus) => BinOp::Sub,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.term()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs), at);
        }
    }

    fn term(&mut self) -> Result<Expr, Error> {
        let mut lhs = self.unary()?;
        loop {
            let at = self.here();
            let op = match self.peek() {
                Some(Token::Star) => BinOp::Mul,
                Some(Token::Slash) => BinOp::Div,
                Some(Token::Percent) => BinOp::Mod,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.unary()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs), at);
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        if self.eat(&Token::Minus) {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        if self.eat(&Token::Plus) {
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr, Error> {
        let base = self.primary()?;
        let at = self.here();
        if self.eat(&Token::Caret) {
            let exp = self.unary()?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp), at));
        }
        Ok(base)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let at = self.here();
        match self.next() {
            Some((Token::Number(n), _)) => Ok(Expr::Num(n)),
            Some((Token::Ident(name), _)) => {
                if self.eat(&Token::LParen) {
                    let mut args = Vec::new();
                    if !self.eat(&Token::RParen) {
                        loop {
                            args.push(self.expr()?);
                            if self.eat(&Token::Comma) {
                                continue;
                            }
                            self.expect(&Token::RParen, "')' or ','")?;
                            break;
                        }
                    }
                    Ok(Expr::Call(name, args, at))
                } else {
                    Ok(Expr::Var(name, at))
                }
            }
            Some((Token::LParen, _)) => {
                let e = self.expr()?;
                self.expect(&Token::RParen, "')'")?;
                Ok(e)
            }
            Some(_) => Err(Error::at("expected a number, variable or '('", at)),
            None => Err(Error::at("unexpected end of input", at)),
        }
    }
}
