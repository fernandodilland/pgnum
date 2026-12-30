# pgnum

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

Escreve e lê números com os modelos de `to_char` e `to_number` do PostgreSQL: `9,999.99`, `FM999.00`, `S99`, `99PR`,
`RN`, `9.99EEEE`.

É para os programas que falam o SQL do PostgreSQL, e para os que têm esses modelos nos seus relatórios e precisam do
mesmo texto sem o banco de dados. É independente e não faz parte do PostgreSQL.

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

Estes são três números com vários modelos, entre colchetes para ver os espaços ([report.rs](../examples/report.rs)):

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

Ele não tem dependências. Os padrões estão na [documentação](https://docs.rs/pgnum), e com todos os detalhes na [do
PostgreSQL](https://www.postgresql.org/docs/current/functions-formatting.html).

## Leitura

`to_number` ignora o que não entende. No PostgreSQL 19, `to_number('1,234.56', 'FM9,999.00')` é 1234,5, e
`to_number('(12)', '99PR')` é 1, sem nenhum erro. Por isso há duas formas de ler:

- `read` aceita o que o modelo escreve, também com menos zeros, espaços e separadores de milhares. Com qualquer outra
  coisa, dá um erro com a posição.
- `read_like_postgres` dá o mesmo que `to_number`, para os programas que precisam disso.

As duas dão um texto, para manter todos os dígitos para o seu tipo decimal.

## Como foi verificado

Contra o PostgreSQL 19, com modelos e números aleatórios, sem as quatro diferenças abaixo:

| | Respostas | Iguais |
|---|---:|---:|
| `to_char` com `numeric` | 80.814 | todas |
| `to_char` com `double precision` | 26.103 | todas |
| `to_char` com `bigint` | 9.956 | todas |
| `to_number` | 79.447 | todas |

Os erros dos modelos também têm o mesmo texto. Uma parte dessas respostas está nos testes.

Há quatro diferenças, de propósito:

- Com `EEEE`, o expoente de um `numeric` ou de um `bigint` é o que o PostgreSQL dá com um `double precision`: 99999
  com `9.9EEEE` é `1.0e+05`.
- `PR` antes de `MI`, `PL` ou `SG` é um erro. O PostgreSQL só recusa a outra ordem.
- `TH` não escreve nenhuma terminação depois de `NaN`, nem se o modelo não tem dígitos. No PostgreSQL, os dois casos
  são erros.
- Com `V`, um inteiro grande não dá o erro do seu tipo, porque aqui o cálculo é exato.

## O que ele não faz

- Datas. Para isso existe o [sql-values](https://crates.io/crates/sql-values).
- Os símbolos de cada país. Ele usa os da configuração `C`: ponto, vírgula, e um espaço para `L`. Um `$` pode ir no
  modelo do jeito que está.
- Os modelos do Oracle, do Snowflake ou do Spark, que são parecidos e dão outras respostas.
- Para mostrar números a pessoas no idioma delas, é melhor o [icu](https://crates.io/crates/icu).

## Como funciona

O modelo é lido uma vez, e diz quantos dígitos há e onde vai o sinal. O número é arredondado como texto, então um
`numeric` de qualquer tamanho é exato. O que a documentação não diz foi descoberto perguntando ao PostgreSQL, e não
no código dele.

## Versão mínima de Rust suportada

Rust 1.88. Ele não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/pgnum/discussions) para perguntas.

## Licença

O [pgnum](https://github.com/fernandodilland/pgnum) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
