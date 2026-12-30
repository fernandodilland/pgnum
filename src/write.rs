//! From a number to its text.

use crate::{
    number::Value,
    template::{Kind, Layout, Part, Sign},
};

/// The width of a Roman numeral, which is the one of 3888.
const ROMAN_WIDTH: usize = 15;

pub fn write(layout: &Layout, value: &Value) -> String {
    match layout.kind {
        Kind::Exponent => exponent(layout, value),
        Kind::Roman => roman(layout, value),
        Kind::Digits => digits(layout, value),
    }
}

/// With `EEEE` nothing else of the template is written.
fn exponent(layout: &Layout, value: &Value) -> String {
    let Value::Scientific {
        is_negative,
        digit,
        decimals,
        exponent,
    } = value
    else {
        // Infinity and NaN.
        return format!(
            " {}.{}",
            "#".repeat(layout.integers),
            "#".repeat(layout.decimals + 4)
        );
    };
    let sign = if *is_negative { '-' } else { ' ' };
    let point = if decimals.is_empty() { "" } else { "." };
    let side = if *exponent < 0 { '-' } else { '+' };
    format!(
        "{sign}{digit}{point}{decimals}e{side}{:02}",
        exponent.unsigned_abs()
    )
}

fn roman(layout: &Layout, value: &Value) -> String {
    let numeral = match value {
        Value::Finite {
            is_negative: false,
            integers,
            ..
        } => integers.parse().ok().and_then(to_roman),
        _ => None,
    };
    let numeral = numeral.unwrap_or_else(|| "#".repeat(ROMAN_WIDTH));
    let mut text = String::new();
    for part in &layout.parts {
        match part {
            Part::Roman { is_upper } => {
                if !layout.is_compact {
                    text.extend(std::iter::repeat_n(' ', ROMAN_WIDTH - numeral.len()));
                }
                text += &if *is_upper {
                    numeral.clone()
                } else {
                    numeral.to_ascii_lowercase()
                };
            }
            Part::Group if !layout.is_compact => text.push(' '),
            Part::Currency => text.push(' '),
            Part::Literal(letter) => text.push(*letter),
            _ => {}
        }
    }
    text
}

pub fn to_roman(number: u16) -> Option<String> {
    const NUMERALS: [(u16, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if !(1..=3999).contains(&number) {
        return None;
    }
    let mut rest = number;
    let mut text = String::new();
    for (value, numeral) in NUMERALS {
        while rest >= value {
            rest -= value;
            text += numeral;
        }
    }
    Some(text)
}

/// The digits that fill a template, already with their `#`.
struct Digits<'a> {
    layout: &'a Layout,
    is_negative: bool,
    integers: String,
    decimals: String,
    /// The first decimals, which are the ones that are written.
    shown: usize,
    /// The first place that is not blank.
    start: usize,
    is_large: bool,
}

fn digits(layout: &Layout, value: &Value) -> String {
    let (is_negative, integers, decimals, is_large) = match value {
        Value::Finite {
            is_negative,
            integers,
            decimals,
        } => (*is_negative, integers.clone(), decimals.clone(), false),
        Value::Word { is_negative, word } => {
            (*is_negative, (*word).to_owned(), String::new(), false)
        }
        Value::Large {
            is_negative,
            decimals,
        } => (
            *is_negative,
            "#".repeat(layout.integers),
            "#".repeat(*decimals),
            true,
        ),
        // Only `EEEE` has these.
        Value::Scientific { .. } => (
            false,
            "#".repeat(layout.integers),
            "#".repeat(layout.decimals),
            true,
        ),
    };
    let mut shown = decimals.len();
    if layout.is_compact {
        shown = decimals
            .trim_end_matches('0')
            .len()
            .max(layout.fixed_decimals.min(shown));
    }
    let blanks = if integers == "0" && shown > 0 {
        layout.integers
    } else {
        layout.integers.saturating_sub(integers.len())
    };
    let start = layout.zeros_from.map_or(blanks, |zeros| zeros.min(blanks));
    Digits {
        layout,
        is_negative,
        integers,
        decimals,
        shown,
        start,
        is_large,
    }
    .write(matches!(value, Value::Word { .. }))
}

impl Digits<'_> {
    fn write(&self, is_word: bool) -> String {
        let layout = self.layout;
        let blank = if layout.is_compact { "" } else { " " };
        let closing = self.closing(is_word);
        let mut text = String::new();
        let mut slot = 0;
        let mut has_sign = false;
        let mut is_after_digit = false;
        for (place, part) in layout.parts.iter().enumerate() {
            match *part {
                Part::Digit => {
                    if !has_sign && slot >= self.start {
                        text += self.opening(blank);
                        has_sign = true;
                    }
                    if slot < self.start {
                        text += blank;
                    } else if slot < layout.integers {
                        text.push(self.integer(slot));
                        is_after_digit = !self.is_lone_zero(slot);
                    } else {
                        // They are in ASCII.
                        let decimal =
                            self.decimals.as_bytes()[..self.shown].get(slot - layout.integers);
                        text.extend(decimal.map(|&digit| char::from(digit)));
                        is_after_digit = decimal.is_some();
                    }
                    slot += 1;
                }
                Part::Point => {
                    is_after_digit = false;
                    if self.is_large || !self.decimals.is_empty() {
                        if !has_sign && slot >= self.start {
                            text += self.opening(blank);
                            has_sign = true;
                        }
                        text.push('.');
                    }
                }
                Part::Group => text += if is_after_digit { "," } else { blank },
                Part::Currency => text.push(' '),
                Part::Minus => text += if self.is_negative { "-" } else { blank },
                Part::Plus => text += if self.is_negative { blank } else { "+" },
                Part::Sign => text.push(if self.is_negative { '-' } else { '+' }),
                Part::Ordinal { is_upper } => {
                    if !self.is_negative && !layout.has_point && !self.is_large && !is_word {
                        let ending = ordinal(&self.integers);
                        text += &if is_upper {
                            ending.to_ascii_uppercase()
                        } else {
                            ending.to_owned()
                        };
                    }
                }
                Part::Roman { .. } => {}
                Part::Literal(letter) => text.push(letter),
            }
            if Some(place) == closing {
                match layout.sign {
                    Sign::After => text.push(if self.is_negative { '-' } else { '+' }),
                    Sign::Brackets => text += if self.is_negative { ">" } else { blank },
                    _ => {}
                }
            }
        }
        text
    }

    /// The part that has the closing sign after it: the last digit or the point. With a `double precision` of more than
    /// 15 digits, the last one that is written.
    fn closing(&self, is_word: bool) -> Option<usize> {
        let layout = self.layout;
        let is_number = |part: &Part| matches!(part, Part::Digit | Part::Point);
        if is_word || self.decimals.len() == layout.decimals {
            return layout.parts.iter().rposition(is_number);
        }
        // The digits before the point, the point, and the decimals.
        let last = layout.integers + self.decimals.len();
        layout
            .parts
            .iter()
            .enumerate()
            .filter(|(_, part)| is_number(part))
            .nth(last)
            .map(|(place, _)| place)
    }

    fn opening(&self, blank: &'static str) -> &'static str {
        match self.layout.sign {
            Sign::Plain if self.is_negative => "-",
            Sign::Brackets if self.is_negative => "<",
            Sign::Before => {
                if self.is_negative {
                    "-"
                } else {
                    "+"
                }
            }
            Sign::Plain | Sign::Brackets => blank,
            Sign::After | Sign::InPlace => "",
        }
    }

    fn integer(&self, slot: usize) -> char {
        let zeros = self.layout.integers - self.integers.len();
        slot.checked_sub(zeros)
            .and_then(|digit| self.integers.as_bytes().get(digit))
            .map_or('0', |&digit| digit.into())
    }

    /// With `FM`, 0 can be only `0.`, and then it does not count as a digit for the separators.
    fn is_lone_zero(&self, slot: usize) -> bool {
        self.integers == "0"
            && self.shown == 0
            && !self.decimals.is_empty()
            && self.layout.zeros_from.is_none_or(|zeros| zeros > slot)
    }
}

/// The ending of 1st, 2nd, 3rd and 4th.
fn ordinal(digits: &str) -> &'static str {
    let mut last = digits.bytes().rev();
    match (last.next(), last.next()) {
        (_, Some(b'1')) => "th",
        (Some(b'1'), _) => "st",
        (Some(b'2'), _) => "nd",
        (Some(b'3'), _) => "rd",
        _ => "th",
    }
}
