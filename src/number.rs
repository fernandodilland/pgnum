//! Numbers as digits, to round them exactly.

use crate::{
    Error,
    template::{Kind, Layout},
};
use std::str::FromStr;

/// The digits of a number, without zeros at the start: `0.text × 10^point`. Zero has no text and no sign.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Digits {
    pub is_negative: bool,
    /// In ASCII.
    pub text: String,
    pub point: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Number {
    Finite(Digits),
    Infinite { is_negative: bool },
    Nan,
}

/// A number already rounded for a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// It has at least one digit before the point.
    Finite {
        is_negative: bool,
        integers: String,
        decimals: String,
    },
    /// There are more digits than in the template. It has the decimals to fill.
    Large { is_negative: bool, decimals: usize },
    /// `NaN` or `Infinity`, if it fits.
    Word {
        is_negative: bool,
        word: &'static str,
    },
    /// The digits before and after the point, and the exponent.
    Scientific {
        is_negative: bool,
        digit: char,
        decimals: String,
        exponent: i64,
    },
}

fn length(text: &str) -> i64 {
    // No text is so long.
    i64::try_from(text.len()).unwrap_or(i64::MAX)
}

fn wide(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

impl FromStr for Number {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let text = text.trim_ascii();
        let is_negative = text.starts_with('-');
        let text = text.strip_prefix(['-', '+']).unwrap_or(text);
        if text.eq_ignore_ascii_case("infinity") || text.eq_ignore_ascii_case("inf") {
            return Ok(Self::Infinite { is_negative });
        }
        if text.eq_ignore_ascii_case("nan") {
            return Ok(Self::Nan);
        }
        let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let exponent: i32 = exponent.parse().map_err(|_| Error::Number)?;
        let (integers, decimals) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = [integers, decimals].concat();
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::Number);
        }
        Ok(Self::Finite(Digits::new(
            is_negative,
            &digits,
            length(integers).saturating_add(exponent.into()),
        )))
    }
}

impl From<i64> for Number {
    fn from(number: i64) -> Self {
        let text = number.unsigned_abs().to_string();
        Self::Finite(Digits::new(number < 0, &text, length(&text)))
    }
}

impl Digits {
    /// From digits that can have zeros at the start.
    pub fn new(is_negative: bool, digits: &str, point: i64) -> Self {
        let text = digits.trim_start_matches('0');
        if text.is_empty() {
            return Self::default();
        }
        Self {
            is_negative,
            text: text.to_owned(),
            point: point.saturating_sub(length(digits) - length(text)),
        }
    }

    /// Keeps so many digits. A half goes away from zero.
    fn round(mut self, keep: i64) -> Self {
        let Ok(keep) = usize::try_from(keep) else {
            return Self::default();
        };
        let Some(next) = self.text.as_bytes().get(keep) else {
            return self;
        };
        let is_up = *next >= b'5';
        self.text.truncate(keep);
        if is_up {
            self.text.truncate(self.text.trim_end_matches('9').len());
            if let Some(last) = self.text.pop() {
                // It is not a 9.
                self.text
                    .push(char::from_digit(last.to_digit(10).unwrap_or(0) + 1, 10).unwrap_or('9'));
            } else {
                self.text.push('1');
                self.point = self.point.saturating_add(1);
            }
        }
        if self.text.is_empty() {
            Self::default()
        } else {
            self
        }
    }

    /// The digits before the point, and the ones after it. The point has to be near.
    pub fn split(&self) -> (String, String) {
        let Ok(point) = usize::try_from(self.point) else {
            let zeros = usize::try_from(-self.point).unwrap_or(usize::MAX);
            return ("0".to_owned(), "0".repeat(zeros) + &self.text);
        };
        if let Some((integers, decimals)) = self.text.split_at_checked(point) {
            let integers = if integers.is_empty() { "0" } else { integers };
            return (integers.to_owned(), decimals.to_owned());
        }
        (format!("{:0<point$}", self.text), String::new())
    }
}

const NAN: &str = "NaN";
const INFINITY: &str = "Infinity";

impl Value {
    const fn word(is_negative: bool, word: &'static str, layout: &Layout, decimals: usize) -> Self {
        if layout.integers < word.len() {
            Self::Large {
                is_negative,
                decimals,
            }
        } else {
            Self::Word { is_negative, word }
        }
    }

    pub fn exact(number: Number, layout: &Layout) -> Self {
        let mut number = match number {
            Number::Nan => return Self::word(false, NAN, layout, layout.decimals),
            Number::Infinite { is_negative } => {
                return Self::word(is_negative, INFINITY, layout, layout.decimals);
            }
            Number::Finite(number) => number,
        };
        let decimals = layout.decimals;
        if layout.kind == Kind::Exponent {
            let number = number.round(wide(decimals).saturating_add(1));
            let mut digits = number.text.chars();
            let digit = digits.next().unwrap_or('0');
            let exponent = if number.text.is_empty() {
                0
            } else {
                number.point.saturating_sub(1)
            };
            return Self::Scientific {
                is_negative: number.is_negative,
                digit,
                decimals: fill(digits.as_str(), decimals),
                exponent,
            };
        }
        if !number.text.is_empty() {
            number.point = number.point.saturating_add(wide(layout.shift));
        }
        let keep = number.point.saturating_add(wide(decimals));
        let number = number.round(keep);
        if number.point.max(1) > wide(layout.width()) {
            return Self::Large {
                is_negative: number.is_negative,
                decimals,
            };
        }
        let (integers, rest) = number.split();
        Self::Finite {
            is_negative: number.is_negative,
            integers,
            decimals: fill(&rest, decimals),
        }
    }

    pub fn float(number: f64, layout: &Layout) -> Self {
        /// The digits that a `double precision` always has.
        const DIGITS: usize = 15;
        /// No `f64` has more digits than this.
        const LONGEST: usize = 1_100;

        let is_negative = number.is_sign_negative() && !number.is_nan();
        if !number.is_finite() {
            let word = if number.is_nan() { NAN } else { INFINITY };
            // Its letters count as digits.
            let decimals = layout.decimals.min(DIGITS - word.len());
            return Self::word(is_negative, word, layout, decimals);
        }
        let mut number = number.abs();
        if layout.kind == Kind::Exponent {
            let text = format!("{number:.*e}", layout.decimals.min(LONGEST));
            let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
            let (digit, decimals) = mantissa.split_once('.').unwrap_or((mantissa, ""));
            return Self::Scientific {
                is_negative,
                digit: digit.chars().next().unwrap_or('0'),
                decimals: fill(decimals, layout.decimals),
                exponent: exponent.parse().unwrap_or(0),
            };
        }
        if layout.shift > 0 && number > 0.0 {
            number *= format!("1e{}", layout.shift)
                .parse()
                .unwrap_or(f64::INFINITY);
        }
        let digits = format!("{number:.0}").len();
        let decimals = layout.decimals.min(DIGITS.saturating_sub(digits));
        let text = format!("{number:.decimals$}");
        let (integers, rest) = text.split_once('.').unwrap_or((&text, ""));
        if number.is_infinite() || integers.len() > layout.width() {
            return Self::Large {
                is_negative,
                decimals,
            };
        }
        Self::Finite {
            is_negative,
            integers: integers.to_owned(),
            decimals: rest.to_owned(),
        }
    }
}

/// Adds zeros at the end.
fn fill(digits: &str, length: usize) -> String {
    let mut text = digits.to_owned();
    text.extend(std::iter::repeat_n(
        '0',
        length.saturating_sub(digits.len()),
    ));
    text
}
