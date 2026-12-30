//! Cases one by one, and what has to be true for any number.

use pgnum::{Error, Template};
use proptest::prelude::*;

fn decimal(number: &str, template: &str) -> String {
    Template::new(template).unwrap().decimal(number).unwrap()
}

fn read(text: &str, template: &str) -> Result<String, Error> {
    Template::new(template).unwrap().read(text)
}

#[test]
fn from_the_documentation_of_postgres() {
    // Table 9.33 of https://www.postgresql.org/docs/current/functions-formatting.html
    for (number, template, expected) in [
        ("-0.1", "99.99", "  -.10"),
        ("-0.1", "FM9.99", "-.1"),
        ("-0.1", "FM90.99", "-0.1"),
        ("0.1", "0.9", " 0.1"),
        ("12", "9990999.9", "    0012.0"),
        ("12", "FM9990999.9", "0012."),
        ("485", "999", " 485"),
        ("-485", "999", "-485"),
        ("485", "9 9 9", " 4 8 5"),
        ("1485", "9,999", " 1,485"),
        ("1485", "9G999", " 1,485"),
        ("148.5", "999.999", " 148.500"),
        ("148.5", "FM999.999", "148.5"),
        ("148.5", "FM999.990", "148.500"),
        ("148.5", "999D999", " 148.500"),
        ("3148.5", "9G999D999", " 3,148.500"),
        ("-485", "999S", "485-"),
        ("-485", "999MI", "485-"),
        ("485", "999MI", "485 "),
        ("485", "FM999MI", "485"),
        ("485", "PL999", "+ 485"),
        ("485", "SG999", "+485"),
        ("-485", "SG999", "-485"),
        ("-485", "9SG99", "4-85"),
        ("-485", "999PR", "<485>"),
        ("485", "L999", "  485"),
        ("485", "RN", "        CDLXXXV"),
        ("485", "FMRN", "CDLXXXV"),
        ("5.2", "FMRN", "V"),
        ("482", "999th", " 482nd"),
        ("485", "\"Good number:\"999", "Good number: 485"),
        ("485.8", "\"Pre:\"999\" Post:\" .999", "Pre: 485 Post: .800"),
        ("12", "99V999", " 12000"),
        ("12.4", "99V999", " 12400"),
        ("12.45", "99V9", " 125"),
        ("0.0004859", "9.99EEEE", " 4.86e-04"),
    ] {
        assert_eq!(
            decimal(number, template),
            expected,
            "{number} with {template}"
        );
    }
}

#[test]
fn each_type_rounds_in_its_way() {
    let template = Template::new("FM90.9").unwrap();
    assert_eq!(
        (template.decimal("0.25").unwrap(), template.float(0.25)),
        ("0.3".to_owned(), "0.2".to_owned())
    );
    assert_eq!(template.integer(7), "7.");
    // An exact number has no negative zero.
    assert_eq!(
        (
            decimal("-0.001", "9.99MI"),
            Template::new("9.99MI").unwrap().float(-0.001)
        ),
        (" .00 ".to_owned(), " .00-".to_owned())
    );
    assert_eq!(Template::new("9").unwrap().float(-0.0), "-0");
    assert_eq!(
        Template::new("FM99999999999999999999")
            .unwrap()
            .integer(i64::MIN),
        "-9223372036854775808"
    );
}

#[test]
fn an_exponent_has_one_digit_before_the_point() {
    // The same exponent with a numeric as with a double.
    assert_eq!(decimal("99999", "9.9EEEE"), " 1.0e+05");
    assert_eq!(
        Template::new("9.9EEEE").unwrap().float(99_999.0),
        " 1.0e+05"
    );
    assert_eq!(decimal("1e-20000", "9EEEE"), " 1e-20000");
    // No `f64` needs so many digits.
    let long = Template::new(&format!("9.{}EEEE", "9".repeat(70_000))).unwrap();
    assert_eq!(long.float(1.5), format!(" 1.5{}e+00", "0".repeat(69_999)));
}

/// A pattern goes all in capitals or all in small letters. If not, it is a text.
#[test]
fn mixed_letters() {
    for (number, template, expected) in [
        ("-5", "9Mi", "-5Mi"),
        ("-5", "9mI", "-5mI"),
        ("-5", "9mi", "5-"),
        ("-5", "9Pr", "-5Pr"),
        ("-5", "9pr", "<5>"),
        ("1.5", "9d9", " 1.5"),
        ("12345", "99g999", " 12,345"),
        ("5", "9Th", " 5Th"),
        ("5", "9tH", " 5tH"),
        ("5", "9th", " 5th"),
        ("1234", "9.9Eeee", " #.#Eeee"),
        ("1234", "9.9eeee", " 1.2e+03"),
        ("5", "Fm9", "Fm 5"),
        ("5", "fm9", "5"),
        // PostgreSQL gives an error with these two.
        ("NaN", "999TH", " NaN"),
        ("-Infinity", "99999999th", "-Infinity"),
        ("Infinity", "99999999th", " Infinity"),
    ] {
        assert_eq!(
            decimal(number, template),
            expected,
            "{number} with {template}"
        );
    }
}

#[test]
fn numbers_that_are_far() {
    for number in ["1e2147483647", "-1e999999", "9999.5", "Infinity"] {
        assert!(decimal(number, "9999").ends_with("####"), "{number}");
    }
    assert_eq!(decimal("1e-2147483648", "0.99"), " 0.00");
    assert_eq!(
        Template::new(&format!("9V{}", "9".repeat(400)))
            .unwrap()
            .float(0.0)
            .trim(),
        "0"
    );
    for bad in [
        "",
        " ",
        "-",
        ".",
        "1.2.3",
        "1e",
        "1e5.5",
        "0x10",
        "1_000",
        "--1",
        "e5",
        "1 2",
        "٣",
        "1e2147483648",
    ] {
        assert_eq!(
            Template::new("9").unwrap().decimal(bad),
            Err(Error::Number),
            "{bad:?}"
        );
    }
    assert_eq!(decimal(" +007.50 ", "9.99"), " 7.50");
}

#[test]
fn brackets_go_alone() {
    // PostgreSQL only refuses the other order.
    for template in ["99PRSG", "99PRMI", "99PRPL", "SG99PR"] {
        let error = Template::new(template).unwrap_err();
        assert_eq!(
            error.to_string(),
            "cannot use \"PR\" and \"S\"/\"PL\"/\"MI\"/\"SG\" together",
            "{template}"
        );
    }
}

#[test]
fn reads_what_it_writes_and_nothing_else() {
    for (text, template, expected) in [
        ("1,234.56", "FM9,999.00", Ok("1234.56")),
        ("1234.5", "9,999.99", Ok("1234.5")),
        ("<12>", "99PR", Ok("-12")),
        (" 12 ", "99PR", Ok("12")),
        ("(12)", "99PR", Err(Error::Text(0))),
        ("<12", "99PR", Err(Error::Text(3))),
        ("12.345", "99.99", Err(Error::Overflow)),
        ("123", "99", Err(Error::Overflow)),
        ("12x", "99", Err(Error::Text(2))),
        ("1 2", "99", Err(Error::Text(1))),
        ("", "99", Err(Error::Number)),
        ("###", "999", Err(Error::Text(0))),
        ("-.5", "9.9", Ok("-0.5")),
        ("-0.0", "9.9", Ok("0.0")),
        ("+12", "99", Err(Error::Text(0))),
        ("12", "S99", Err(Error::Text(0))),
        ("+12", "S99", Ok("12")),
        ("12-", "99S", Ok("-12")),
        ("12-", "99MI", Ok("-12")),
        ("- 5", "MI99", Ok("-5")),
        ("$ 5", "$99", Ok("5")),
        ("5", "$99", Err(Error::Text(0))),
        ("125", "99V9", Ok("12.5")),
        ("2nd", "9th", Ok("2")),
        ("2xx", "9th", Err(Error::Text(1))),
        (",123", "9,999", Err(Error::Text(0))),
        ("MMMDCCCLXXXVIIII", "RN\"I\"", Ok("3888")),
        ("mcmxcix", "RN", Ok("1999")),
        ("IIII", "RN", Err(Error::Text(0))),
        ("XII5", "RN", Err(Error::Text(3))),
        ("No. 9: 5", "\"No. 9: \"99", Ok("5")),
        ("No. 9: 5.5", "\"No. 9: \"99.9", Ok("5.5")),
        // With `FM`, a 0 is only `0.`, and the 5 is of the template.
        ("0.5", "FM9.9\"5\"", Ok("0")),
        ("0.  +", "FM9.L9 SG", Ok("0")),
        ("0.75", "FM9.99\"5\"", Ok("0.7")),
        (
            "1.2e+04",
            "9.9EEEE",
            Err(Error::Template("\"EEEE\" not supported for input")),
        ),
    ] {
        assert_eq!(
            read(text, template),
            expected.map(str::to_owned),
            "{text:?} with {template}"
        );
    }
    // This is what `to_number` does.
    let template = Template::new("FM9,999.00").unwrap();
    assert_eq!(template.read_like_postgres("1,234.56").unwrap(), "1234.5");
}

/// Templates that are right, and that write all the digits.
fn templates() -> impl Strategy<Value = String> {
    let digits = prop::sample::select(vec![
        "9", "9", "9", "0", "9,", "9G", "9 ", "9\"x\"", "9\"5\"", "9\".\"", "é9", "$9", "L9", "B9",
    ]);
    let ends = vec![
        ("", ""),
        ("S", ""),
        ("", "S"),
        ("MI", ""),
        ("", "MI"),
        ("SG", ""),
        ("", "SG"),
        ("PL", ""),
        ("", "PL"),
        ("", "PR"),
        ("9MI", ""),
        ("", "\"z\""),
    ];
    let point = prop::sample::select(vec![".", "D"]);
    (
        prop::collection::vec(digits.clone(), 6..12),
        prop::collection::vec(digits, 0..5),
        point,
        prop::sample::select(ends),
        any::<bool>(),
    )
        .prop_map(|(integers, decimals, point, (before, after), is_compact)| {
            let fill = if is_compact { "FM" } else { "" };
            let point = if decimals.is_empty() { "" } else { point };
            format!(
                "{fill}{before}{}{point}{}{after}",
                integers.concat(),
                decimals.concat()
            )
        })
}

fn any_template() -> impl Strategy<Value = String> {
    let pieces = vec![
        "9", "9", "9", "0", ".", "D", ",", "G", "S", "MI", "PL", "SG", "PR", "V", "FM", "TH", "th",
        "L", "RN", "rn", "EEEE", "B", "C", "SP", " ", "\"a", "\"", "\\", "é", "x",
    ];
    prop::collection::vec(prop::sample::select(pieces), 0..9).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// What is written is read back, with the decimals that the template has.
    #[test]
    fn round_trip(template in templates(), number in -999_999_i32..=999_999, scale in 0_i32..5) {
        let template = Template::new(&template).unwrap();
        let text = template.decimal(&format!("{number}e-{scale}")).unwrap();
        let again = template.read(&text);
        prop_assert!(again.is_ok(), "{text:?}: {again:?}");
        let again = again.unwrap();
        prop_assert_eq!(template.decimal(&again).unwrap(), text.clone());
        // It is the nearest one, also without the spaces.
        let decimals = again.split_once('.').map_or(0, |(_, decimals)| decimals.len());
        let (exact, near) = (f64::from(number.unsigned_abs()) / 10_f64.powi(scale), again.trim_start_matches('-').parse::<f64>().unwrap());
        prop_assert!((exact - near).abs() <= 0.500_001 * 10_f64.powi(-i32::try_from(decimals).unwrap()), "{number}e-{scale}: {again}");
        prop_assert_eq!(template.read(text.trim()), Ok(again));
    }

    /// Nothing panics.
    #[test]
    fn any_text(template in any_template(), text in "[-+<>0-9., xMCXVI\u{e9}]{0,9}|\\PC{0,6}", number in any::<f64>(), integer in any::<i64>()) {
        if let Ok(template) = Template::new(&template) {
            let _ = template.decimal(&text);
            let _ = template.decimal(&number.to_string());
            let _ = template.float(number);
            let _ = template.integer(integer);
            let _ = template.read(&text);
            let _ = template.read_like_postgres(&text);
        }
    }
}
