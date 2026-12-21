//! Evaluation: variables, `ans`, constants and functions.

use std::collections::BTreeMap;

use crate::error::Error;
use crate::format;
use crate::lexer::tokenize;
use crate::parser::{BinOp, Expr, parse};

type Func = fn(f64) -> f64;

pub const FUNCTIONS: &[(&str, Func)] = &[
    ("sqrt", f64::sqrt),
    ("abs", f64::abs),
    ("ln", f64::ln),
    ("log", f64::log10),
    ("log10", f64::log10),
    ("log2", f64::log2),
    ("exp", f64::exp),
    ("sin", f64::sin),
    ("cos", f64::cos),
    ("tan", f64::tan),
    ("asin", f64::asin),
    ("acos", f64::acos),
    ("atan", f64::atan),
    ("floor", f64::floor),
    ("ceil", f64::ceil),
    ("round", f64::round),
];

pub const CONSTANTS: &[(&str, f64)] = &[("pi", std::f64::consts::PI), ("e", std::f64::consts::E)];

fn function(name: &str) -> Option<Func> {
    FUNCTIONS.iter().find(|(n, _)| *n == name).map(|&(_, f)| f)
}

#[derive(Default)]
pub struct Env {
    pub vars: BTreeMap<String, f64>,
    pub ans: Option<f64>,
}

impl Env {
    /// Evaluates one input line and returns the formatted result.
    pub fn run(&mut self, line: &str) -> Result<String, Error> {
        let tokens = tokenize(line)?;
        let stmt = parse(tokens, line.chars().count())?;

        if let Some(name) = &stmt.assign {
            if matches!(name.as_str(), "ans" | "base" | "eng" | "sci") || function(name).is_some() {
                return Err(Error::at(format!("cannot assign to '{name}'"), 0));
            }
        }

        let value = self.eval(&stmt.expr)?;
        if !value.is_finite() {
            return Err(Error::new("result is not a finite number"));
        }

        self.ans = Some(value);
        let shown = format::format(value, &stmt.target);
        Ok(match stmt.assign {
            Some(name) => {
                self.vars.insert(name.clone(), value);
                format!("{name} = {shown}")
            }
            None => shown,
        })
    }

    fn lookup(&self, name: &str, at: usize) -> Result<f64, Error> {
        if let Some(&v) = self.vars.get(name) {
            return Ok(v);
        }
        if name == "ans" {
            return self
                .ans
                .ok_or_else(|| Error::at("'ans' is not set yet", at));
        }
        if let Some(&(_, v)) = CONSTANTS.iter().find(|(n, _)| *n == name) {
            return Ok(v);
        }
        Err(Error::at(format!("unknown variable '{name}'"), at))
    }

    fn eval(&self, expr: &Expr) -> Result<f64, Error> {
        Ok(match expr {
            Expr::Num(n) => *n,
            Expr::Var(name, at) => self.lookup(name, *at)?,
            Expr::Neg(e) => -self.eval(e)?,
            Expr::Bin(op, a, b, at) => {
                let a = self.eval(a)?;
                let b = self.eval(b)?;
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div | BinOp::Mod if b == 0.0 => {
                        return Err(Error::at("division by zero", *at));
                    }
                    BinOp::Div => a / b,
                    BinOp::Mod => a % b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(name, args, at) => {
                let f = function(name)
                    .ok_or_else(|| Error::at(format!("unknown function '{name}'"), *at))?;
                if args.len() != 1 {
                    return Err(Error::at(
                        format!("'{name}' takes 1 argument, got {}", args.len()),
                        *at,
                    ));
                }
                f(self.eval(&args[0])?)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(line: &str) -> String {
        Env::default().run(line).unwrap()
    }

    #[test]
    fn precedence() {
        assert_eq!(run("1 + 2 * 3"), "7");
        assert_eq!(run("(1 + 2) * 3"), "9");
        assert_eq!(run("-2^2"), "-4");
        assert_eq!(run("2^3^2"), "512");
        assert_eq!(run("2^-1"), "500m");
        assert_eq!(run("7 % 4"), "3");
        assert_eq!(run("10 - 4 - 3"), "3");
    }

    #[test]
    fn prefixes_and_functions() {
        assert_eq!(run("1/(2*pi*10k*100n)"), "159.155");
        assert_eq!(run("sqrt(4u)"), "2m");
        assert_eq!(run("log(1k)"), "3");
    }

    #[test]
    fn conversions() {
        assert_eq!(run("10m -> n"), "10000000n");
        assert_eq!(run("10m to n"), "10000000n");
        assert_eq!(run("1500 -> k"), "1.5k");
        assert_eq!(run("4.7k -> base"), "4700");
        assert_eq!(run("4.7k -> 1"), "4700");
        assert_eq!(run("100n -> u"), "0.1u");
    }

    #[test]
    fn variables_and_ans() {
        let mut env = Env::default();
        assert_eq!(env.run("x = 10k").unwrap(), "x = 10k");
        assert_eq!(env.run("x * 2").unwrap(), "20k");
        assert_eq!(env.run("ans + 1").unwrap(), "20.001k");
        assert_eq!(env.run("x -> sci").unwrap(), "1e4");
        // Prefix letters are free to use as variable names.
        assert_eq!(env.run("m = 3").unwrap(), "m = 3");
        assert_eq!(env.run("m * 2m").unwrap(), "6m");
    }

    #[test]
    fn errors() {
        let mut env = Env::default();
        assert!(env.run("ans").is_err());
        assert!(env.run("1/0").is_err());
        assert!(env.run("y + 1").is_err());
        assert!(env.run("foo(1)").is_err());
        assert!(env.run("sqrt(-1)").is_err());
        assert!(env.run("1 +").is_err());
        assert!(env.run("(1").is_err());
        assert!(env.run("1 -> x").is_err());
        assert!(env.run("sqrt = 2").is_err());
        assert!(env.run("2 3").is_err());
    }
}
