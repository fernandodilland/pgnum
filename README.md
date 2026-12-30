# pgnum

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

Writes and reads numbers with the templates of `to_char` and `to_number` of PostgreSQL: `9,999.99`, `FM999.00`, `S99`,
`99PR`, `RN`, `9.99EEEE`.

It is for programs that speak the SQL of PostgreSQL, and for those that have these templates in their reports and need
the same text without the database. It is independent, and it is not a part of PostgreSQL.

## Usage

```sh
cargo add pgnum
```

```rust
use pgnum::Template;

let money = Template::new("FM9,999,990.00")?;
money.decimal("1234.5")?;  // "1,234.50"  like numeric: exact
money.float(0.1);          // "0.10"      like double precision
money.integer(7);          // "7.00"      like bigint

let signed = Template::new("99PR")?;
signed.decimal("-12")?;    // "<12>"
signed.read("<12>")?;      // "-12"
```

These are three numbers with several templates, between brackets to see the spaces ([report.rs](examples/report.rs)):

```text
                        1234.5          -0.456      98765.4321
9,999.99           [ 1,234.50]     [     -.46]     [ #,###.##]
FM9,999.00          [1,234.50]          [-.46]      [#,###.##]
0000.0               [ 1234.5]       [-0000.5]       [ ####.#]
S9999.9              [+1234.5]       [    -.5]       [+####.#]
9999.99PR          [ 1234.50 ]     [    <.46>]     [ ####.## ]
9999th               [ 1235th]       [    0th]         [ ####]
FMRN                 [MCCXXXV][###############][###############]
9.99EEEE           [ 1.23e+03]     [-4.56e-01]     [ 9.88e+04]

1,234.56 with FM9,999.00: 1234.56, and like to_number, 1234.5
```

It has no dependencies. The patterns are in the [documentation](https://docs.rs/pgnum), and with all their details in
[that of PostgreSQL](https://www.postgresql.org/docs/current/functions-formatting.html).

## Reading

`to_number` ignores what it does not understand. In PostgreSQL 19, `to_number('1,234.56', 'FM9,999.00')` is 1234.5, and
`to_number('(12)', '99PR')` is 1, without any error. So there are two ways of reading:

- `read` accepts what the template writes, also with fewer zeros, spaces and thousands separators. With anything else it
  gives an error with its place.
- `read_like_postgres` gives the same as `to_number`, for the programs that need that.

Both give a text, to keep all the digits for your decimal type.

## How it was checked

Against PostgreSQL 19, with templates and numbers made at random, without the four differences below:

| | Answers | The same |
|---|---:|---:|
| `to_char` with `numeric` | 80,814 | all |
| `to_char` with `double precision` | 26,103 | all |
| `to_char` with `bigint` | 9,956 | all |
| `to_number` | 79,447 | all |

The errors of the templates also have the same text. A part of these answers is in the tests.

There are four differences, on purpose:

- With `EEEE`, the exponent of a `numeric` or a `bigint` is the one that PostgreSQL gives with a `double precision`:
  99999 with `9.9EEEE` is `1.0e+05`.
- `PR` before `MI`, `PL` or `SG` is an error. PostgreSQL only refuses the other order.
- `TH` writes no ending after `NaN`, or if the template has no digits. In PostgreSQL both are errors.
- With `V`, a large integer does not give the error of its type, because here it is calculated exactly.

## What it does not do

- Dates. For those there is [sql-values](https://crates.io/crates/sql-values).
- The symbols of each country. It uses the ones of the configuration `C`: point, comma, and a space for `L`. A `$` can
  go in the template as it is.
- The templates of Oracle, Snowflake or Spark, which look the same and give other answers.
- To show numbers to people in their language, [icu](https://crates.io/crates/icu) is better.

## How it works

The template is read once, and says how many digits there are and where the sign goes. The number is rounded as text, so a
`numeric` of any size is exact. What the documentation does not say was found by asking PostgreSQL, and not from its code.

## Minimum supported Rust version

Rust 1.88. It has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/pgnum/discussions) for questions.

## License

[pgnum](https://github.com/fernandodilland/pgnum) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
