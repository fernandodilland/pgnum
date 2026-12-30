//! Writes and reads numbers with the templates of `to_char` and `to_number` of PostgreSQL.
//!
//! ```
//! use pgnum::{Error, Template};
//!
//! # fn main() -> Result<(), Error> {
//! let money = Template::new("FM9,999,990.00")?;
//! assert_eq!(money.decimal("1234.5")?, "1,234.50"); // Like numeric: exact.
//! assert_eq!(money.float(0.1), "0.10"); // Like double precision.
//! assert_eq!(money.integer(7), "7.00"); // Like bigint.
//!
//! let signed = Template::new("99PR")?;
//! assert_eq!(signed.decimal("-12")?, "<12>");
//! assert_eq!(signed.read("<12>")?, "-12");
//! assert_eq!(signed.read("<12>x"), Err(Error::Text(4)));
//! # Ok(())
//! # }
//! ```
//!
//! # Templates
//!
//! | Pattern | |
//! |---|---|
//! | `9`, `0` | A digit. `0` also writes the zeros at the start |
//! | `.` or `D`, `,` or `G` | The point, and the thousands separator |
//! | `S`, `MI`, `PL`, `SG`, `PR` | Where the sign goes. `PR` writes `<12>` |
//! | `FM` | Without spaces, and without zeros at the end |
//! | `V` | Moves the point: `99V9` writes 1.2 as `12` |
//! | `TH`, `RN`, `EEEE` | `2ND`, Roman numerals, and `1.2e+04`. Also `th` and `rn` |
//! | `L` | The currency, which here is a space |
//! | `"text"` | Text as it is. What is not a pattern, such as `$`, does not need the quotes |
//!
//! A number that does not fit gives `#`, as in PostgreSQL.
//!
//! It is independent, and it is not a part of PostgreSQL.
mod number;
mod read;
mod template;
mod write;

use number::{Number, Value};
use std::{error, fmt, str::FromStr};

/// A template such as `9,999.99`, ready to write and read numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template(template::Layout);

/// What is not right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The template is not valid. The text is the one of PostgreSQL.
    Template(&'static str),
    /// The text is not a number.
    Number,
    /// The text does not follow the template from this byte.
    Text(usize),
    /// The number has more digits than the template.
    Overflow,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Template(message) => f.write_str(message),
            Self::Number => f.write_str("the text is not a number"),
            Self::Text(place) => {
                write!(f, "the text does not follow the template from byte {place}")
            }
            Self::Overflow => f.write_str("the number has more digits than the template"),
        }
    }
}

impl error::Error for Error {}

impl Template {
    /// Reads a template.
    ///
    /// # Errors
    ///
    /// [`Error::Template`], for the same templates as PostgreSQL. There is one more: `PR` before `MI`, `PL` or `SG`,
    /// which PostgreSQL only refuses in the other order.
    pub fn new(template: &str) -> Result<Self, Error> {
        template::Layout::new(template)
            .map(Self)
            .map_err(Error::Template)
    }

    /// Writes an exact number, like `to_char` with a `numeric`. A half goes away from zero.
    ///
    /// It takes a text such as `-1234.5` or `1.2e-7`, and also `NaN` and `Infinity`.
    ///
    /// # Errors
    ///
    /// [`Error::Number`] if the text is not a number.
    pub fn decimal(&self, number: &str) -> Result<String, Error> {
        Ok(write::write(
            &self.0,
            &Value::exact(number.parse()?, &self.0),
        ))
    }

    /// Writes a number like `to_char` with a `double precision`: with at most 15 digits, and a half goes to the even
    /// one.
    #[must_use]
    pub fn float(&self, number: f64) -> String {
        write::write(&self.0, &Value::float(number, &self.0))
    }

    /// Writes a number like `to_char` with a `bigint`.
    #[must_use]
    pub fn integer(&self, number: i64) -> String {
        write::write(&self.0, &Value::exact(Number::from(number), &self.0))
    }

    /// Reads a number that was written with this template.
    ///
    /// The text can have fewer zeros, spaces and thousands separators than what [`Template::decimal`] writes, but the
    /// rest has to be the same: it does not leave anything out. The result is a text such as `-1234.50`, to keep all the
    /// digits.
    ///
    /// # Errors
    ///
    /// [`Error::Text`] if there is something else, [`Error::Overflow`] if there are more digits than in the template,
    /// [`Error::Number`] if there are no digits, and [`Error::Template`] with `EEEE`, which PostgreSQL does not read.
    pub fn read(&self, text: &str) -> Result<String, Error> {
        read::strict(&self.0, text)
    }

    /// Reads a number like `to_number`, which ignores what it does not understand.
    ///
    /// This can lose digits: with `FM9,999.00`, the text `1,234.56` gives 1234.5. It is for programs that have to give
    /// the same as PostgreSQL. In the others, use [`Template::read`].
    ///
    /// # Errors
    ///
    /// [`Error::Number`] if it does not find digits, [`Error::Overflow`] if the number is larger than the template, and
    /// [`Error::Template`] with `EEEE`.
    pub fn read_like_postgres(&self, text: &str) -> Result<String, Error> {
        read::like_postgres(&self.0, text)
    }
}

impl FromStr for Template {
    type Err = Error;

    fn from_str(template: &str) -> Result<Self, Error> {
        Self::new(template)
    }
}
