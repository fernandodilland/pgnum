# pgnum

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

Escribe y lee números con las plantillas de `to_char` y `to_number` de PostgreSQL: `9,999.99`, `FM999.00`, `S99`,
`99PR`, `RN`, `9.99EEEE`.

Es para los programas que hablan el SQL de PostgreSQL, y para los que tienen estas plantillas en sus reportes y necesitan
el mismo texto sin la base. Es independiente y no es parte de PostgreSQL.

## Uso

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

Estos son tres números con varias plantillas, entre corchetes para ver los espacios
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

No tiene dependencias. Los patrones están en la [documentación](https://docs.rs/pgnum), y con cada detalle en
[la de PostgreSQL](https://www.postgresql.org/docs/current/functions-formatting.html).

## Leer

`to_number` ignora lo que no entiende. En PostgreSQL 19, `to_number('1,234.56', 'FM9,999.00')` es 1234.5, y
`to_number('(12)', '99PR')` es 1, sin ningún error. Por eso hay dos formas de leer:

- `read` acepta lo que escribe la plantilla, también con menos ceros, espacios y separadores de miles. Con cualquier otra
  cosa da un error con su lugar.
- `read_like_postgres` da lo mismo que `to_number`, para los programas que necesitan eso.

Las dos dan un texto, para que tu tipo decimal conserve las cifras.

## Cómo se comprobó

Contra PostgreSQL 19, con plantillas y números al azar, sin las cuatro diferencias de abajo:

| | Respuestas | Iguales |
|---|---:|---:|
| `to_char` con `numeric` | 80,814 | todas |
| `to_char` con `double precision` | 26,103 | todas |
| `to_char` con `bigint` | 9,956 | todas |
| `to_number` | 79,447 | todas |

Los errores de las plantillas también tienen el mismo texto. Una parte de estas respuestas está en las pruebas.

Hay cuatro diferencias, a propósito:

- Con `EEEE`, el exponente de un `numeric` o `bigint` es el que PostgreSQL da con un `double precision`: 99999 con
  `9.9EEEE` es `1.0e+05`.
- `PR` antes de `MI`, `PL` o `SG` es un error. PostgreSQL solo rechaza el otro orden.
- `TH` no escribe terminación después de `NaN`, ni si la plantilla no tiene cifras. En PostgreSQL las dos cosas son un
  error.
- Con `V`, un entero grande no da el error de su tipo, porque aquí se calcula exacto.

## Lo que no hace

- Fechas. Para eso está [sql-values](https://crates.io/crates/sql-values).
- Los símbolos de cada país. Usa los de la configuración `C`: punto, coma, y un espacio para `L`. Un `$` puede ir en la
  plantilla tal cual.
- Las plantillas de Oracle, Snowflake o Spark, que se parecen y dan otras respuestas.
- Para mostrar números a personas en su idioma conviene [icu](https://crates.io/crates/icu).

## Cómo funciona

La plantilla se lee una vez, y dice cuántas cifras hay y dónde va el signo. El número se redondea como texto, así que un
`numeric` de cualquier tamaño es exacto. Lo que la documentación no dice se averiguó preguntándole a PostgreSQL, y no de
su código.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/pgnum/discussions) para las preguntas.

## Licencia

[pgnum](https://github.com/fernandodilland/pgnum) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
