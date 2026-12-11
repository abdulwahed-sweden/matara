//! Fraction arithmetic and diagnosis of student fraction answers.

use std::fmt;

use crate::text::{Text, t};
use crate::topic::Misconception;

/// Largest numerator or denominator accepted from a student.
const MAX_TERM: i64 = 10_000;

/// A non-negative fraction with a positive denominator. Not auto-simplified:
/// how a student writes a fraction matters for diagnosis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frac {
    pub n: i64,
    pub d: i64,
}

impl Frac {
    pub const fn new(n: i64, d: i64) -> Self {
        Self { n, d }
    }

    /// Parses `a/b` with optional whitespace. Rejects negative values, a zero
    /// denominator, and unreasonably large terms.
    pub fn parse(input: &str) -> Option<Self> {
        let (n, d) = input.trim().split_once('/')?;
        let n = parse_term(n)?;
        let d = parse_term(d)?;
        (d > 0).then_some(Self { n, d })
    }

    pub fn equivalent(self, other: Self) -> bool {
        self.n * other.d == other.n * self.d
    }

    pub fn is_simplest(self) -> bool {
        gcd(self.n, self.d) == 1
    }

    #[cfg(test)]
    pub fn simplest(self) -> Self {
        let g = gcd(self.n, self.d).max(1);
        Self::new(self.n / g, self.d / g)
    }

    pub fn scale(self, k: i64) -> Self {
        Self::new(self.n * k, self.d * k)
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.n, self.d)
    }
}

/// Parses a whole number answer in `0..=MAX_TERM`.
pub fn parse_term(input: &str) -> Option<i64> {
    let input = input.trim();
    if input.is_empty() || !input.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    input.parse().ok().filter(|v| *v <= MAX_TERM)
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// What a fraction answer must satisfy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FractionRule {
    /// The fraction the answer must be equivalent to.
    pub base: Frac,
    /// Required denominator, if the task names one.
    pub denominator: Option<i64>,
    /// The answer must be in simplest form.
    pub simplest: bool,
    /// The answer must be written with other numbers than `base`.
    pub must_differ: bool,
}

impl FractionRule {
    pub fn equivalent_to(base: Frac) -> Self {
        Self {
            base,
            denominator: None,
            simplest: false,
            must_differ: false,
        }
    }
}

/// Result of checking one answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub correct: bool,
    pub misconception: Option<Misconception>,
    /// Item-specific explanation of why the answer is wrong.
    pub why: Option<Text>,
}

impl Check {
    pub fn correct() -> Self {
        Self {
            correct: true,
            misconception: None,
            why: None,
        }
    }

    pub fn wrong(misconception: Option<Misconception>, why: Option<Text>) -> Self {
        Self {
            correct: false,
            misconception,
            why,
        }
    }
}

/// Checks a fraction answer and, when it is wrong, identifies the most likely
/// misconception from the relationship between the given and the expected
/// fraction.
pub fn check_fraction(rule: &FractionRule, given: Frac) -> Check {
    let base = rule.base;
    if given.equivalent(base) {
        if let Some(d) = rule.denominator.filter(|d| given.d != *d) {
            return Check::wrong(
                None,
                Some(t(
                    format!("{given} är lika stort som {base}, men nämnaren ska vara {d}."),
                    format!("{given} يساوي {base}، لكن يجب أن يكون المقام {d}."),
                )),
            );
        }
        if rule.simplest && !given.is_simplest() {
            let g = gcd(given.n, given.d);
            return Check::wrong(
                Some(Misconception::IncompleteSimplification),
                Some(t(
                    format!(
                        "{given} är lika stort som {base}, men både {} och {} går fortfarande att dela med {g}.",
                        given.n, given.d
                    ),
                    format!(
                        "{given} يساوي {base}، لكن ما زال من الممكن قسمة {} و{} على {g}.",
                        given.n, given.d
                    ),
                )),
            );
        }
        if rule.must_differ && given == base {
            return Check::wrong(
                None,
                Some(t(
                    format!("Det är samma bråk, {base}. Skriv det med andra tal."),
                    format!("هذا هو الكسر نفسه {base}. اكتبه بأعداد أخرى."),
                )),
            );
        }
        return Check::correct();
    }

    let not_equal = t(
        format!("{given} är inte lika stort som {base}."),
        format!("{given} لا يساوي {base}."),
    );
    Check::wrong(diagnose(base, given), Some(not_equal))
}

/// Identifies the misconception behind a non-equivalent answer, if any.
fn diagnose(base: Frac, given: Frac) -> Option<Misconception> {
    if given.n * base.n == given.d * base.d && base.n != base.d {
        return Some(Misconception::Inverted);
    }
    let added = given.n - base.n;
    if added != 0 && added == given.d - base.d {
        return Some(Misconception::Additive);
    }
    if (given.d == base.d) != (given.n == base.n) {
        return Some(Misconception::OnePartOnly);
    }
    if plausible_factors(base, given) || plausible_factors(given, base) {
        return Some(Misconception::DifferentFactors);
    }
    None
}

/// Whether `to` is `from` with numerator and denominator multiplied by two
/// different small whole numbers, as a student scaling by hand would do.
fn plausible_factors(from: Frac, to: Frac) -> bool {
    if from.n == 0 || from.d == 0 || to.n % from.n != 0 || to.d % from.d != 0 {
        return false;
    }
    let (a, b) = (to.n / from.n, to.d / from.d);
    a != b && (1..=10).contains(&a) && (1..=10).contains(&b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(n: i64, d: i64) -> Frac {
        Frac::new(n, d)
    }

    #[test]
    fn parses_fractions_and_rejects_invalid_input() {
        assert_eq!(Frac::parse(" 3 / 4 "), Some(f(3, 4)));
        assert_eq!(Frac::parse("3/0"), None);
        assert_eq!(Frac::parse("-3/4"), None);
        assert_eq!(Frac::parse("3"), None);
        assert_eq!(Frac::parse("a/b"), None);
        assert_eq!(Frac::parse("99999/2"), None);
        assert_eq!(parse_term("12"), Some(12));
        assert_eq!(parse_term("1.5"), None);
    }

    #[test]
    fn equivalence_and_simplest_form() {
        assert!(f(2, 3).equivalent(f(8, 12)));
        assert!(!f(2, 3).equivalent(f(3, 4)));
        assert!(f(3, 4).is_simplest());
        assert!(!f(6, 8).is_simplest());
        assert_eq!(f(18, 24).simplest(), f(3, 4));
    }

    #[test]
    fn accepts_equivalent_answers() {
        let rule = FractionRule::equivalent_to(f(3, 5));
        assert!(check_fraction(&rule, f(6, 10)).correct);
        assert!(check_fraction(&rule, f(3, 5)).correct);
        let differ = FractionRule {
            must_differ: true,
            ..rule
        };
        assert!(!check_fraction(&differ, f(3, 5)).correct);
    }

    #[test]
    fn identifies_misconceptions() {
        let rule = FractionRule::equivalent_to(f(2, 3));
        let diagnosed = |given| check_fraction(&rule, given).misconception;

        assert_eq!(diagnosed(f(4, 5)), Some(Misconception::Additive));
        assert_eq!(diagnosed(f(11, 12)), Some(Misconception::Additive));
        assert_eq!(diagnosed(f(2, 12)), Some(Misconception::OnePartOnly));
        assert_eq!(diagnosed(f(8, 3)), Some(Misconception::OnePartOnly));
        assert_eq!(diagnosed(f(4, 12)), Some(Misconception::DifferentFactors));
        assert_eq!(diagnosed(f(3, 2)), Some(Misconception::Inverted));
        assert_eq!(diagnosed(f(7, 13)), None);

        // Dividing 32/40 by 32 and 20 is not how students simplify.
        let simplify = FractionRule::equivalent_to(f(32, 40));
        assert_eq!(check_fraction(&simplify, f(1, 2)).misconception, None);
        assert_eq!(
            check_fraction(&simplify, f(8, 5)).misconception,
            Some(Misconception::DifferentFactors)
        );
    }

    #[test]
    fn identifies_incomplete_simplification_and_wrong_denominator() {
        let simplest = FractionRule {
            simplest: true,
            ..FractionRule::equivalent_to(f(18, 24))
        };
        assert!(check_fraction(&simplest, f(3, 4)).correct);
        assert_eq!(
            check_fraction(&simplest, f(9, 12)).misconception,
            Some(Misconception::IncompleteSimplification)
        );

        let denominator = FractionRule {
            denominator: Some(20),
            ..FractionRule::equivalent_to(f(3, 4))
        };
        assert!(check_fraction(&denominator, f(15, 20)).correct);
        let wrong = check_fraction(&denominator, f(6, 8));
        assert!(!wrong.correct);
        assert_eq!(wrong.misconception, None);
        assert!(wrong.why.is_some());
    }
}
