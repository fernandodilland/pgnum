//! From a text to its number.

use crate::{
    Error,
    number::Digits,
    template::{Kind, Layout, Part, Sign},
    write::to_roman,
};

/// Reads the letters of a Roman numeral, and says how many there are.
fn roman(text: &[u8]) -> Result<(usize, u16), Error> {
    /// The most letters that one has.
    const LONGEST: usize = 15;
    let value = |letter: u8| match letter.to_ascii_uppercase() {
        b'I' => Some(1),
        b'V' => Some(5),
        b'X' => Some(10),
        b'L' => Some(50),
        b'C' => Some(100),
        b'D' => Some(500),
        b'M' => Some(1000),
        _ => None,
    };
    let values: Vec<u16> = text
        .iter()
        .take(LONGEST)
        .map_while(|&letter| value(letter))
        .collect();
    // A letter before a larger one is taken away.
    let mut total = 0;
    for (place, &value) in values.iter().enumerate() {
        if values.get(place + 1).is_some_and(|&next| next > value) {
            total -= i32::from(value);
        } else {
            total += i32::from(value);
        }
    }
    // Only one way of writing each number is right.
    let number = u16::try_from(total).map_err(|_| Error::Number)?;
    let letters = &text[..values.len()];
    if to_roman(number).is_some_and(|right| right.as_bytes().eq_ignore_ascii_case(letters)) {
        Ok((letters.len(), number))
    } else {
        Err(Error::Number)
    }
}

/// The digits that were read.
#[derive(Default)]
struct Found {
    is_negative: bool,
    integers: String,
    decimals: String,
}

impl Found {
    const fn is_empty(&self) -> bool {
        self.integers.is_empty() && self.decimals.is_empty()
    }

    fn finish(&self, layout: &Layout) -> Result<String, Error> {
        if self.is_empty() {
            return Err(Error::Number);
        }
        let count = |length: usize| i64::try_from(length).unwrap_or(i64::MAX);
        let digits = [&*self.integers, &self.decimals].concat();
        let point = count(self.integers.len()).saturating_sub(count(layout.shift));
        let number = Digits::new(self.is_negative, &digits, point);
        if number.point > count(layout.width()) {
            return Err(Error::Overflow);
        }
        // A zero also keeps its decimals.
        let length = digits.len().saturating_sub(self.integers.len()) + layout.shift;
        let (integers, mut decimals) = number.split();
        decimals.extend(std::iter::repeat_n(
            '0',
            length.saturating_sub(decimals.len()),
        ));
        let sign = if number.is_negative { "-" } else { "" };
        let point = if decimals.is_empty() { "" } else { "." };
        Ok(format!("{sign}{integers}{point}{decimals}"))
    }
}

/// What PostgreSQL does not skip.
const fn is_data(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'.' | b',' | b'+' | b'-')
}

/// How many bytes a letter has, from the first one.
const fn letter_length(byte: u8) -> usize {
    match byte {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xff => 4,
        _ => 1,
    }
}

/// Each part of the template takes something from the text, also if it is not what it should be.
pub fn like_postgres(layout: &Layout, text: &str) -> Result<String, Error> {
    check_kind(layout)?;
    let text = text.as_bytes();
    let is_in_place = layout
        .parts
        .iter()
        .any(|part| matches!(part, Part::Minus | Part::Plus | Part::Sign));
    let has_s = matches!(layout.sign, Sign::Before | Sign::After);
    let mut found = Found::default();
    let mut numeral = None;
    let mut has_sign = false;
    let mut has_point = false;
    let mut at = 0;
    for part in &layout.parts {
        let Some(&next) = text.get(at) else { break };
        let skip = if is_data(next) {
            0
        } else {
            letter_length(next)
        };
        match *part {
            Part::Digit | Part::Point => {
                at += usize::from(next == b' ');
                if *part == Part::Digit && !has_sign && found.is_empty() {
                    has_sign = match text.get(at) {
                        Some(b'-' | b'+') => true,
                        Some(b'<') => layout.sign == Sign::Brackets,
                        _ => false,
                    };
                    if has_sign {
                        found.is_negative = text[at] != b'+';
                        at += 1;
                    }
                }
                let Some(&next) = text.get(at) else { break };
                at += 1;
                match next {
                    b'0'..=b'9' if !has_point => found.integers.push(next.into()),
                    b'0'..=b'9' if found.decimals.len() < layout.decimals => {
                        found.decimals.push(next.into());
                    }
                    b'.' if layout.has_point && !has_point => has_point = true,
                    b'+' | b'-' if is_in_place && !has_sign && !found.is_empty() => {
                        found.is_negative = next == b'-';
                        has_sign = true;
                        continue;
                    }
                    // What does not fit is left out.
                    _ => continue,
                }
                if let (true, false, false, Some(sign @ (b'+' | b'-'))) =
                    (has_s, has_sign, found.is_empty(), text.get(at))
                {
                    found.is_negative = *sign == b'-';
                    has_sign = true;
                    at += 1;
                }
            }
            Part::Group => at += usize::from(next == b',' && !layout.is_compact),
            Part::Minus | Part::Plus | Part::Sign => {
                if (next == b'-' && *part != Part::Plus) || (next == b'+' && *part != Part::Minus) {
                    found.is_negative = next == b'-';
                    has_sign = true;
                    at += 1;
                } else {
                    at += skip;
                }
            }
            Part::Currency => at += skip,
            Part::Ordinal { .. } if layout.has_point || layout.kind == Kind::Roman => {}
            Part::Ordinal { .. } => {
                at += skip;
                at += text.get(at).map_or(0, |&next| {
                    if is_data(next) {
                        0
                    } else {
                        letter_length(next)
                    }
                });
            }
            Part::Roman { .. } => {
                at += text[at..].iter().take_while(|&&byte| byte == b' ').count();
                let (length, number) = roman(&text[at..])?;
                at += length;
                numeral = Some(number);
            }
            Part::Literal(_) => at += letter_length(next),
        }
    }
    // The template can have digits too, but the text cannot have both.
    if let Some(number) = numeral {
        if !found.is_empty() {
            return Err(Error::Overflow);
        }
        found.integers = number.to_string();
    }
    found.finish(layout)
}

fn check_kind(layout: &Layout) -> Result<(), Error> {
    if layout.kind == Kind::Exponent {
        Err(Error::Template("\"EEEE\" not supported for input"))
    } else {
        Ok(())
    }
}

/// Reads what [`crate::write::write`] writes, and nothing else.
pub fn strict(layout: &Layout, text: &str) -> Result<String, Error> {
    check_kind(layout)?;
    if layout.kind == Kind::Roman {
        return Strict::new(layout, text, layout.integers, 0).read();
    }
    // The digits go to the right, so the first question is how many there are. The literals can have digits too.
    let mut literals = [0, 0];
    let mut has_literal_point = false;
    let mut side = 0;
    for part in &layout.parts {
        match part {
            Part::Point => side = 1,
            Part::Literal(letter) => {
                literals[side] += usize::from(letter.is_ascii_digit());
                has_literal_point |= *letter == '.';
            }
            _ => {}
        }
    }
    let count = |text: &str| text.bytes().filter(u8::is_ascii_digit).count();
    let digits = count(text).saturating_sub(literals[0] + literals[1]);
    let (fewest, most) = if has_literal_point {
        // Any of the points can be the one of the number.
        (0, layout.decimals.min(digits))
    } else {
        let decimals = text.split_once('.').map_or(0, |(_, after)| count(after));
        let decimals = decimals.saturating_sub(literals[1]).min(digits);
        (decimals, decimals)
    };
    if most > layout.decimals || digits - most > layout.integers {
        return Err(Error::Overflow);
    }
    let mut error = Error::Number;
    for decimals in (fewest..=most).rev() {
        let Some(start) = layout.integers.checked_sub(digits - decimals) else {
            break;
        };
        match Strict::new(layout, text, start, decimals).read() {
            Ok(number) => return Ok(number),
            // The one that got further says more.
            Err(other) => {
                error = match (error, other) {
                    (Error::Text(place), Error::Text(other)) => Error::Text(place.max(other)),
                    (Error::Text(place), _) => Error::Text(place),
                    (_, other) => other,
                }
            }
        }
    }
    Err(error)
}

struct Strict<'a> {
    layout: &'a Layout,
    text: &'a [u8],
    at: usize,
    /// The first digit of the template that is in the text.
    start: usize,
    /// How many decimals are in the text.
    decimals: usize,
    found: Found,
    has_started: bool,
    has_bracket: bool,
}

impl<'a> Strict<'a> {
    fn new(layout: &'a Layout, text: &'a str, start: usize, decimals: usize) -> Self {
        Self {
            layout,
            text: text.as_bytes(),
            at: 0,
            start,
            decimals,
            found: Found::default(),
            has_started: false,
            has_bracket: false,
        }
    }

    /// Takes these bytes if they are next.
    fn take(&mut self, bytes: &[u8]) -> bool {
        let is_next = self.text[self.at..].starts_with(bytes);
        if is_next {
            self.at += bytes.len();
        }
        is_next
    }

    fn need(&mut self, bytes: &[u8]) -> Result<(), Error> {
        if self.take(bytes) {
            Ok(())
        } else {
            Err(Error::Text(self.at))
        }
    }

    fn blanks(&mut self) {
        while self.take(b" ") {}
    }

    /// In place of the first digits there can be spaces.
    fn blanks_at_start(&mut self) {
        if !self.has_started {
            self.blanks();
        }
    }

    fn sign(&mut self) -> Result<(), Error> {
        self.found.is_negative = self.take(b"-");
        if self.found.is_negative {
            Ok(())
        } else {
            self.need(b"+")
        }
    }

    /// Before the first digit or the point.
    fn open(&mut self) -> Result<(), Error> {
        if self.has_started {
            return Ok(());
        }
        self.has_started = true;
        self.blanks();
        match self.layout.sign {
            Sign::Plain => self.found.is_negative = self.take(b"-"),
            Sign::Brackets => {
                self.has_bracket = self.take(b"<");
                self.found.is_negative = self.has_bracket;
            }
            Sign::Before => self.sign()?,
            Sign::After | Sign::InPlace => {}
        }
        Ok(())
    }

    fn digit(&mut self) -> Option<char> {
        let digit = *self
            .text
            .get(self.at)
            .filter(|byte| byte.is_ascii_digit())?;
        self.at += 1;
        Some(digit.into())
    }

    fn read(mut self) -> Result<String, Error> {
        let layout = self.layout;
        let closing = layout
            .parts
            .iter()
            .rposition(|part| matches!(part, Part::Digit | Part::Point));
        let mut slot = 0;
        let mut has_point = false;
        for (place, part) in layout.parts.iter().enumerate() {
            match *part {
                Part::Digit if layout.kind == Kind::Roman => {}
                Part::Digit => {
                    if slot >= self.start {
                        self.open()?;
                        if slot < layout.integers {
                            let digit = self.digit().ok_or(Error::Text(self.at))?;
                            self.found.integers.push(digit);
                        } else if has_point && self.found.decimals.len() < self.decimals {
                            let digit = self.digit().ok_or(Error::Text(self.at))?;
                            self.found.decimals.push(digit);
                        }
                    }
                    slot += 1;
                }
                Part::Point => {
                    self.open()?;
                    has_point = self.take(b".");
                }
                Part::Group => {
                    let _ = self.has_started && self.take(b",");
                }
                Part::Currency => self.blanks(),
                Part::Minus => {
                    self.blanks_at_start();
                    if self.take(b"-") {
                        self.found.is_negative = true;
                    } else {
                        self.take(b" ");
                    }
                }
                Part::Plus => {
                    self.blanks_at_start();
                    let _ = self.take(b"+") || self.take(b" ");
                }
                Part::Sign => {
                    self.blanks_at_start();
                    self.sign()?;
                }
                Part::Ordinal { .. } => {
                    if let Some(ending) = self.text.get(self.at..self.at + 2)
                        && ["st", "nd", "rd", "th"]
                            .iter()
                            .any(|one| ending.eq_ignore_ascii_case(one.as_bytes()))
                    {
                        self.at += 2;
                    }
                }
                Part::Roman { .. } => {
                    self.blanks();
                    let (length, number) =
                        roman(&self.text[self.at..]).map_err(|_| Error::Text(self.at))?;
                    self.at += length;
                    self.has_started = true;
                    self.found.integers = number.to_string();
                }
                // The spaces at the ends can be missing, and what is before can have taken this one.
                Part::Literal(' ') => {
                    let is_enough = self.take(b" ")
                        || !self.has_started
                        || self.at == self.text.len()
                        || self.text[..self.at].ends_with(b" ");
                    if !is_enough {
                        return Err(Error::Text(self.at));
                    }
                }
                Part::Literal(letter) => {
                    self.blanks_at_start();
                    self.need(letter.encode_utf8(&mut [0; 4]).as_bytes())?;
                }
            }
            if Some(place) == closing {
                match layout.sign {
                    Sign::After => self.sign()?,
                    Sign::Brackets if self.has_bracket => self.need(b">")?,
                    Sign::Brackets => _ = self.take(b" "),
                    _ => {}
                }
            }
        }
        self.blanks();
        if self.at < self.text.len() {
            return Err(Error::Text(self.at));
        }
        self.found.finish(layout)
    }
}
