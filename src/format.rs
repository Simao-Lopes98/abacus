//! SI prefix table and number formatting (engineering, scientific, fixed prefix).

/// Engineering prefixes from femto to tera: (symbol, exponent of 10).
const PREFIXES: &[(&str, i32)] = &[
    ("f", -15),
    ("p", -12),
    ("n", -9),
    ("u", -6),
    ("m", -3),
    ("", 0),
    ("k", 3),
    ("M", 6),
    ("G", 9),
    ("T", 12),
];

/// Significant digits shown by the default engineering display.
const ENG_DIGITS: usize = 6;
/// Significant digits shown for explicit conversions (keeps full precision
/// while hiding floating-point noise).
const EXACT_DIGITS: usize = 15;

/// Exponent of 10 for a prefix symbol, accepting the usual aliases.
fn prefix_exponent(sym: &str) -> Option<i32> {
    let canonical = match sym {
        "µ" | "μ" => "u",
        "K" => "k",
        s => s,
    };
    PREFIXES
        .iter()
        .find(|(s, _)| !s.is_empty() && *s == canonical)
        .map(|&(_, e)| e)
}

/// Multiplier for a prefix symbol (`"n"` → 1e-9), or `None` if unknown.
pub fn prefix_factor(sym: &str) -> Option<f64> {
    prefix_exponent(sym).map(pow10)
}

fn pow10(e: i32) -> f64 {
    10f64.powi(e)
}

/// How a result should be displayed.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// Automatic engineering prefix (the default).
    Eng,
    /// Scientific notation, e.g. `4.7e-3`.
    Sci,
    /// A fixed prefix; the exponent is 0 for "no prefix".
    Prefix(i32),
}

impl Target {
    /// Parses a conversion target name: a prefix letter, `1`/`base`, `eng` or `sci`.
    pub fn parse(name: &str) -> Option<Target> {
        match name {
            "eng" => Some(Target::Eng),
            "sci" => Some(Target::Sci),
            "1" | "base" => Some(Target::Prefix(0)),
            s => prefix_exponent(s).map(Target::Prefix),
        }
    }
}

pub fn format(value: f64, target: &Target) -> String {
    match target {
        Target::Eng => eng(value),
        Target::Sci => sci(value, EXACT_DIGITS),
        Target::Prefix(exp) => fixed(value, *exp),
    }
}

fn symbol(exp: i32) -> &'static str {
    PREFIXES
        .iter()
        .find(|&&(_, e)| e == exp)
        .map(|&(s, _)| s)
        .unwrap_or("")
}

/// Engineering notation: mantissa in [1, 1000) plus the matching prefix.
pub fn eng(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }

    let mut exp = (value.abs().log10() / 3.0).floor() as i32 * 3;
    let mut m = value / pow10(exp);
    // Correct for log10/division rounding at the boundaries.
    while m.abs() >= 1000.0 {
        m /= 1000.0;
        exp += 3;
    }
    while m.abs() < 1.0 {
        m *= 1000.0;
        exp -= 3;
    }

    let mut text = sig(m, ENG_DIGITS);
    // Rounding to fewer digits may carry over, e.g. 999.9996 → 1000.
    if text.trim_start_matches('-').parse::<f64>().unwrap_or(0.0) >= 1000.0 {
        m /= 1000.0;
        exp += 3;
        text = sig(m, ENG_DIGITS);
    }

    if !(-15..=12).contains(&exp) {
        return sci(value, ENG_DIGITS);
    }
    format!("{text}{}", symbol(exp))
}

/// Scientific notation with up to `digits` significant digits.
pub fn sci(value: f64, digits: usize) -> String {
    if value == 0.0 {
        return "0".into();
    }
    let s = format!("{:.*e}", digits - 1, value);
    let (mantissa, exponent) = s.split_once('e').expect("LowerExp always has an 'e'");
    format!("{}e{exponent}", trim_zeros(mantissa))
}

/// The value expressed in a fixed prefix, e.g. 0.01 in nano → `10000000n`.
fn fixed(value: f64, exp: i32) -> String {
    let suffix = symbol(exp);
    let m = value / pow10(exp);
    if m == 0.0 {
        return format!("0{suffix}");
    }
    // Too large or too small to write out in plain decimal.
    if m.abs() >= 1e15 || m.abs() < 1e-6 {
        return format!("{}{suffix}", sci(m, EXACT_DIGITS));
    }
    format!("{}{suffix}", sig(m, EXACT_DIGITS))
}

/// Plain decimal with up to `digits` significant digits, trailing zeros trimmed.
fn sig(m: f64, digits: usize) -> String {
    if m == 0.0 {
        return "0".into();
    }
    let int_digits = m.abs().log10().floor() as i32 + 1;
    let decimals = (digits as i32 - int_digits).max(0) as usize;
    let text = trim_zeros(&format!("{m:.decimals$}")).to_string();
    if text == "-0" { "0".into() } else { text }
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eng_basic() {
        assert_eq!(eng(0.0), "0");
        assert_eq!(eng(0.0047), "4.7m");
        assert_eq!(eng(-0.0047), "-4.7m");
        assert_eq!(eng(4700.0), "4.7k");
        assert_eq!(eng(1.0), "1");
        assert_eq!(eng(999.0), "999");
        assert_eq!(eng(1e-9), "1n");
        assert_eq!(eng(1e12), "1T");
        assert_eq!(eng(1.0 / 3.0), "333.333m");
    }

    #[test]
    fn eng_rounding_carry() {
        assert_eq!(eng(999.9996), "1k");
        assert_eq!(eng(0.9999996), "1");
    }

    #[test]
    fn eng_out_of_range() {
        assert_eq!(eng(1e-18), "1e-18");
        assert_eq!(eng(4.7e15), "4.7e15");
    }

    #[test]
    fn fixed_prefix() {
        assert_eq!(format(0.01, &Target::parse("n").unwrap()), "10000000n");
        assert_eq!(format(1500.0, &Target::parse("k").unwrap()), "1.5k");
        assert_eq!(format(4700.0, &Target::parse("base").unwrap()), "4700");
        assert_eq!(format(4700.0, &Target::parse("1").unwrap()), "4700");
        assert_eq!(format(1e12, &Target::parse("f").unwrap()), "1e27f");
        assert_eq!(format(2.2e-6, &Target::parse("µ").unwrap()), "2.2u");
    }

    #[test]
    fn sci_target() {
        assert_eq!(format(0.0047, &Target::Sci), "4.7e-3");
        assert_eq!(format(0.0, &Target::Sci), "0");
    }

    #[test]
    fn unknown_target() {
        assert_eq!(Target::parse("x"), None);
    }
}
