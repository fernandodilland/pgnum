//! What PostgreSQL 19 answered to templates and numbers made at random.
//!
//! Each line of `data/postgres.txt` has the type, the number or the text, the template, and the answer. An answer with `!`
//! is an error: the message for the template, `number` if there was no number and `overflow` if it did not fit.

use pgnum::{Error, Template};

const ANSWERS: &str = include_str!("data/postgres.txt");

fn unescape(text: &str) -> String {
    text.replace("\\\\", "\0")
        .replace("\\t", "\t")
        .replace("\\n", "\n")
        .replace('\0', "\\")
}

/// Zeros at the end do not change a number, and with `V` PostgreSQL writes more of them.
fn without_zeros(number: &str) -> &str {
    if number.contains('.') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}

fn answer(kind: &str, value: &str, template: &str) -> Result<String, Error> {
    let template = Template::new(template)?;
    match kind {
        "numeric" => template.decimal(value),
        "double" => Ok(template.float(value.parse().unwrap())),
        "bigint" => Ok(template.integer(value.parse().unwrap())),
        _ => template.read_like_postgres(value),
    }
}

#[test]
fn like_postgres() {
    let mut count = 0;
    let mut bad = Vec::new();
    for line in ANSWERS.lines() {
        let fields: Vec<String> = line.split('\t').map(unescape).collect();
        let [kind, value, template, expected] = &fields[..] else {
            panic!("{line}")
        };
        let found = answer(kind, value, template);
        let is_same = match (&found, expected.strip_prefix('!')) {
            (Err(Error::Template(message)), Some(expected)) => *message == expected,
            (Err(Error::Number), Some(expected)) => expected == "number",
            (Err(Error::Overflow), Some(expected)) => expected == "overflow",
            (Ok(found), None) if kind == "read" => without_zeros(found) == without_zeros(expected),
            (Ok(found), None) => found == expected,
            _ => false,
        };
        if !is_same {
            bad.push(format!(
                "{kind} {value:?} {template:?}: {found:?}, and PostgreSQL {expected:?}"
            ));
        }
        count += 1;
    }
    bad.sort_by_key(String::len);
    assert!(
        bad.is_empty(),
        "{} are different:\n{}",
        bad.len(),
        bad[..bad.len().min(25)].join("\n")
    );
    assert!(count > 4_000, "{count}");
}
