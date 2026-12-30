//! From the text of a template to its parts.

/// One part of a template, in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// `9` or `0`.
    Digit,
    /// `.` or `D`.
    Point,
    /// `,` or `G`.
    Group,
    /// `L`, which is a space in the configuration `C`.
    Currency,
    /// `MI`.
    Minus,
    /// `PL`.
    Plus,
    /// `SG`.
    Sign,
    /// `TH` or `th`.
    Ordinal {
        is_upper: bool,
    },
    /// `RN` or `rn`.
    Roman {
        is_upper: bool,
    },
    Literal(char),
}

/// Where the sign goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// Before the first digit, with a space if it is positive.
    Plain,
    /// `S` before the digits: `+` or `-`.
    Before,
    /// `S` after the digits.
    After,
    /// `PR`: `<` and `>`.
    Brackets,
    /// `MI` or `SG`, which are parts.
    InPlace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub parts: Vec<Part>,
    /// How many digits there are before and after the point.
    pub integers: usize,
    pub decimals: usize,
    /// How many places `V` moves the point.
    pub shift: usize,
    /// From which digit there are zeros instead of blanks.
    pub zeros_from: Option<usize>,
    /// How many decimals are written with `FM`, also if they are zeros.
    pub fixed_decimals: usize,
    pub has_point: bool,
    /// `FM`.
    pub is_compact: bool,
    pub sign: Sign,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Digits,
    /// `RN`.
    Roman,
    /// `EEEE`, or `eeee`, which gives the same.
    Exponent,
}

/// What a text of the template means. The ones that are not here are literals.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pattern {
    Nine,
    Zero,
    Part(Part),
    /// `S`.
    Sign,
    Brackets,
    Shift,
    Compact,
    Exponent,
    /// `B`, which does nothing, but before the digits it cannot go with others.
    Blank,
    /// `C` and `SP`, which do nothing.
    Nothing,
}

/// The longest ones first. They are all in upper case or all in lower case.
const PATTERNS: [(&str, Pattern); 22] = [
    ("EEEE", Pattern::Exponent),
    ("FM", Pattern::Compact),
    ("MI", Pattern::Part(Part::Minus)),
    ("PL", Pattern::Part(Part::Plus)),
    ("PR", Pattern::Brackets),
    ("RN", Pattern::Part(Part::Roman { is_upper: true })),
    ("SG", Pattern::Part(Part::Sign)),
    ("SP", Pattern::Nothing),
    ("TH", Pattern::Part(Part::Ordinal { is_upper: true })),
    ("rn", Pattern::Part(Part::Roman { is_upper: false })),
    ("th", Pattern::Part(Part::Ordinal { is_upper: false })),
    (",", Pattern::Part(Part::Group)),
    (".", Pattern::Part(Part::Point)),
    ("0", Pattern::Zero),
    ("9", Pattern::Nine),
    ("B", Pattern::Blank),
    ("C", Pattern::Nothing),
    ("D", Pattern::Part(Part::Point)),
    ("G", Pattern::Part(Part::Group)),
    ("L", Pattern::Part(Part::Currency)),
    ("S", Pattern::Sign),
    ("V", Pattern::Shift),
];

fn pattern(rest: &str) -> Option<(usize, Pattern)> {
    PATTERNS.iter().find_map(|&(name, pattern)| {
        let start = rest.get(..name.len())?;
        let is_same = start == name
            || (start.eq_ignore_ascii_case(name)
                && !start.contains(char::is_uppercase)
                && !is_both(name));
        is_same.then_some((name.len(), pattern))
    })
}

/// These have a pattern for each case.
fn is_both(name: &str) -> bool {
    name.eq_ignore_ascii_case("rn") || name.eq_ignore_ascii_case("th")
}

/// Which patterns there have been, once each.
#[derive(Default)]
struct Seen(Vec<Pattern>);

const POINT: Pattern = Pattern::Part(Part::Point);
const MINUS: Pattern = Pattern::Part(Part::Minus);
const PLUS: Pattern = Pattern::Part(Part::Plus);
const SIGN: Pattern = Pattern::Part(Part::Sign);

impl Seen {
    fn has(&self, pattern: Pattern) -> bool {
        self.0.contains(&pattern)
    }

    /// `MI`, `PL` or `SG`.
    fn has_place(&self) -> bool {
        self.has(MINUS) || self.has(PLUS) || self.has(SIGN)
    }

    fn has_roman(&self) -> bool {
        self.0
            .iter()
            .any(|pattern| matches!(pattern, Pattern::Part(Part::Roman { .. })))
    }

    /// What does not go with `RN` or with `EEEE`.
    fn is_special(&self) -> bool {
        self.has_place()
            || [
                Pattern::Sign,
                Pattern::Brackets,
                Pattern::Shift,
                Pattern::Blank,
            ]
            .iter()
            .any(|&one| self.has(one))
    }

    /// The checks of one more pattern, in the order of PostgreSQL.
    fn add(&mut self, pattern: Pattern) -> Result<(), &'static str> {
        let has_sign = self.has(Pattern::Sign);
        let has_brackets = self.has(Pattern::Brackets);
        let message = match pattern {
            Pattern::Exponent if self.has(Pattern::Exponent) => "cannot use \"EEEE\" twice",
            _ if self.has(Pattern::Exponent) => "\"EEEE\" must be the last pattern used",
            Pattern::Nine if has_brackets => "\"9\" must be ahead of \"PR\"",
            Pattern::Zero if has_brackets => "\"0\" must be ahead of \"PR\"",
            POINT if self.has(POINT) => "multiple decimal points",
            POINT if self.has(Pattern::Shift) => SHIFT_AND_POINT,
            Pattern::Shift if self.has(POINT) => SHIFT_AND_POINT,
            Pattern::Sign if has_sign => "cannot use \"S\" twice",
            Pattern::Sign if has_brackets || self.has_place() => {
                "cannot use \"S\" and \"PL\"/\"MI\"/\"SG\"/\"PR\" together"
            }
            MINUS if has_sign => "cannot use \"S\" and \"MI\" together",
            PLUS if has_sign => "cannot use \"S\" and \"PL\" together",
            SIGN if has_sign => "cannot use \"S\" and \"SG\" together",
            Pattern::Brackets if has_sign || self.has_place() => BRACKETS_AND_SIGN,
            Pattern::Part(Part::Roman { .. }) if self.has_roman() => "cannot use \"RN\" twice",
            Pattern::Exponent
                if self.is_special() || self.has(Pattern::Compact) || self.has_roman() =>
            {
                "\"EEEE\" is incompatible with other formats"
            }
            _ => {
                if !self.has(pattern) {
                    self.0.push(pattern);
                }
                if self.has_roman()
                    && (self.is_special() || self.has(Pattern::Zero) || self.has(POINT))
                {
                    return Err("\"RN\" is incompatible with other formats");
                }
                return Ok(());
            }
        };
        Err(message)
    }
}

const SHIFT_AND_POINT: &str = "cannot use \"V\" and decimal point together";
const BRACKETS_AND_SIGN: &str = "cannot use \"PR\" and \"S\"/\"PL\"/\"MI\"/\"SG\" together";

impl Layout {
    /// How many digits can go before the point. A Roman numeral goes up to 3999.
    pub const fn width(&self) -> usize {
        if matches!(self.kind, Kind::Roman) {
            4
        } else {
            self.integers
        }
    }

    pub fn new(template: &str) -> Result<Self, &'static str> {
        let mut seen = Seen::default();
        let mut parts = Vec::new();
        let (mut integers, mut decimals, mut shift, mut fixed_decimals) = (0, 0, 0, 0);
        let mut zeros_from = None;
        let mut sign_place = 0;
        let mut rest = template;
        while let Some(letter) = rest.chars().next() {
            if letter == '"' {
                rest = literals(&rest[1..], &mut parts);
                continue;
            }
            let Some((length, pattern)) = pattern(rest) else {
                // `\"` is a quote.
                let (letter, length) = if rest.starts_with("\\\"") {
                    ('"', 2)
                } else {
                    (letter, letter.len_utf8())
                };
                parts.push(Part::Literal(letter));
                rest = &rest[length..];
                continue;
            };
            rest = &rest[length..];
            let pattern = if pattern == Pattern::Blank && integers + decimals > 0 {
                Pattern::Nothing
            } else {
                pattern
            };
            seen.add(pattern)?;
            // The digits that `V` adds do not count for the place of the zeros and of the sign.
            let place = integers - shift;
            match pattern {
                Pattern::Nine | Pattern::Zero => {
                    parts.push(Part::Digit);
                    let is_zero = pattern == Pattern::Zero;
                    if seen.has(POINT) {
                        decimals += 1;
                        if is_zero {
                            fixed_decimals = decimals;
                        }
                    } else if is_zero {
                        zeros_from = zeros_from.or(Some(place));
                        integers += 1;
                    } else {
                        integers += 1;
                        shift += usize::from(seen.has(Pattern::Shift));
                    }
                }
                Pattern::Part(part) => parts.push(part),
                Pattern::Sign => sign_place = place,
                _ => {}
            }
        }
        let sign = if seen.has(Pattern::Sign) {
            if sign_place < integers {
                Sign::Before
            } else {
                Sign::After
            }
        } else if seen.has(Pattern::Brackets) {
            if seen.has_place() {
                return Err(BRACKETS_AND_SIGN);
            }
            Sign::Brackets
        } else if seen.has(MINUS) || seen.has(SIGN) {
            Sign::InPlace
        } else {
            Sign::Plain
        };
        let kind = match () {
            () if seen.has_roman() => Kind::Roman,
            () if seen.has(Pattern::Exponent) => Kind::Exponent,
            () => Kind::Digits,
        };
        Ok(Self {
            parts,
            integers,
            decimals,
            shift,
            zeros_from,
            fixed_decimals,
            has_point: seen.has(POINT),
            is_compact: seen.has(Pattern::Compact),
            sign,
            kind,
        })
    }
}

/// Adds what is between quotes, and gives what goes after them.
fn literals<'a>(text: &'a str, parts: &mut Vec<Part>) -> &'a str {
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        let letter = match letter {
            '"' => break,
            '\\' => letters.next().unwrap_or('\\'),
            other => other,
        };
        parts.push(Part::Literal(letter));
    }
    letters.as_str()
}
