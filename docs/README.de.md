# pgnum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

Schreibt und liest Zahlen mit den Formatvorlagen von `to_char` und `to_number` aus PostgreSQL: `9,999.99`,
`FM999.00`, `S99`, `99PR`, `RN`, `9.99EEEE`.

Es ist für Programme, die das SQL von PostgreSQL sprechen, und für solche, die diese Vorlagen in ihren Berichten
haben und denselben Text ohne die Datenbank brauchen. Es ist unabhängig und kein Teil von PostgreSQL.

## Verwendung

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

Das sind drei Zahlen mit verschiedenen Vorlagen, in eckigen Klammern, damit man die Leerzeichen sieht
([report.rs](../examples/report.rs)):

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

Es hat keine Abhängigkeiten. Die Muster stehen in der [Dokumentation](https://docs.rs/pgnum) und mit allen
Einzelheiten in [der von PostgreSQL](https://www.postgresql.org/docs/current/functions-formatting.html).

## Lesen

`to_number` ignoriert, was es nicht versteht. In PostgreSQL 19 ergibt `to_number('1,234.56', 'FM9,999.00')`
1234,5, und `to_number('(12)', '99PR')` ergibt 1, ohne jeden Fehler. Deshalb gibt es zwei Arten zu lesen:

- `read` akzeptiert, was die Vorlage schreibt, auch mit weniger Nullen, Leerzeichen und Tausendertrennzeichen. Bei
  allem anderen gibt es einen Fehler mit der Stelle.
- `read_like_postgres` liefert dasselbe wie `to_number`, für Programme, die genau das brauchen.

Beide liefern einen Text, damit dein Dezimaltyp alle Ziffern behält.

## Wie es geprüft wurde

Gegen PostgreSQL 19, mit zufällig erzeugten Vorlagen und Zahlen, ohne die vier Unterschiede weiter unten:

| | Antworten | Gleich |
|---|---:|---:|
| `to_char` mit `numeric` | 80.814 | alle |
| `to_char` mit `double precision` | 26.103 | alle |
| `to_char` mit `bigint` | 9.956 | alle |
| `to_number` | 79.447 | alle |

Auch die Fehler der Vorlagen haben denselben Text. Ein Teil dieser Antworten ist in den Tests.

Es gibt vier Unterschiede, mit Absicht:

- Mit `EEEE` ist der Exponent eines `numeric` oder `bigint` der, den PostgreSQL bei `double precision` liefert: 99999
  mit `9.9EEEE` ergibt `1.0e+05`.
- `PR` vor `MI`, `PL` oder `SG` ist ein Fehler. PostgreSQL lehnt nur die umgekehrte Reihenfolge ab.
- `TH` schreibt keine Endung nach `NaN` oder wenn die Vorlage keine Ziffern hat. In PostgreSQL ist beides ein
  Fehler.
- Mit `V` ergibt eine große ganze Zahl nicht den Fehler ihres Typs, weil hier exakt gerechnet wird.

## Was es nicht macht

- Datumsangaben. Dafür gibt es [sql-values](https://crates.io/crates/sql-values).
- Die Zeichen des jeweiligen Landes. Es benutzt die der Konfiguration `C`: Punkt, Komma und ein Leerzeichen für
  `L`. Ein `$` kann so, wie es ist, in der Vorlage stehen.
- Die Vorlagen von Oracle, Snowflake oder Spark, die gleich aussehen und andere Antworten liefern.
- Um Menschen Zahlen in ihrer Sprache zu zeigen, ist [icu](https://crates.io/crates/icu) besser.

## Wie es funktioniert

Die Vorlage wird einmal gelesen und sagt, wie viele Ziffern es gibt und wo das Vorzeichen steht. Die Zahl wird als
Text gerundet, deshalb ist ein `numeric` jeder Größe exakt. Was die Dokumentation nicht sagt, wurde durch Abfragen
an PostgreSQL herausgefunden und stammt nicht aus dessen Code.

## Minimal unterstützte Rust-Version

Rust 1.88. Es hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/pgnum/discussions) für Fragen.

## Lizenz

[pgnum](https://github.com/fernandodilland/pgnum) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
