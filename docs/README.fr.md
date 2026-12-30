# pgnum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

Écrit et lit des nombres avec les modèles de `to_char` et `to_number` de PostgreSQL : `9,999.99`, `FM999.00`, `S99`,
`99PR`, `RN`, `9.99EEEE`.

Il est destiné aux programmes qui parlent le SQL de PostgreSQL, et à ceux qui ont ces modèles dans leurs rapports et
ont besoin du même texte sans la base de données. Il est indépendant, et ne fait pas partie de PostgreSQL.

## Utilisation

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

Voici trois nombres avec plusieurs modèles, entre crochets pour voir les espaces
([report.rs](../examples/report.rs)) :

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

Il n'a aucune dépendance. Les motifs sont dans la [documentation](https://docs.rs/pgnum), et avec tous leurs détails
dans [celle de PostgreSQL](https://www.postgresql.org/docs/current/functions-formatting.html).

## Lecture

`to_number` ignore ce qu'il ne comprend pas. Dans PostgreSQL 19, `to_number('1,234.56', 'FM9,999.00')` vaut 1234,5,
et `to_number('(12)', '99PR')` vaut 1, sans aucune erreur. Il y a donc deux façons de lire :

- `read` accepte ce que le modèle écrit, même avec moins de zéros, d'espaces et de séparateurs de milliers. Pour
  toute autre chose, il donne une erreur avec son emplacement.
- `read_like_postgres` donne le même résultat que `to_number`, pour les programmes qui en ont besoin.

Les deux donnent un texte, afin de conserver tous les chiffres pour votre type décimal.

## Comment il a été vérifié

Par rapport à PostgreSQL 19, avec des modèles et des nombres aléatoires, sans les quatre différences ci-dessous :

| | Réponses | Identiques |
|---|---:|---:|
| `to_char` avec `numeric` | 80 814 | toutes |
| `to_char` avec `double precision` | 26 103 | toutes |
| `to_char` avec `bigint` | 9 956 | toutes |
| `to_number` | 79 447 | toutes |

Les erreurs des modèles ont aussi le même texte. Une partie de ces réponses est dans les tests.

Il y a quatre différences, toutes voulues :

- Avec `EEEE`, l'exposant d'un `numeric` ou d'un `bigint` est celui que PostgreSQL donne avec un `double precision` :
  99999 avec `9.9EEEE` donne `1.0e+05`.
- `PR` avant `MI`, `PL` ou `SG` est une erreur. PostgreSQL ne refuse que l'ordre inverse.
- `TH` n'écrit aucune terminaison après `NaN`, ni si le modèle n'a pas de chiffres. Dans PostgreSQL, les deux cas
  sont des erreurs.
- Avec `V`, un grand entier ne donne pas l'erreur de son type, car ici le calcul est exact.

## Ce qu'il ne fait pas

- Les dates. Pour elles, il y a [sql-values](https://crates.io/crates/sql-values).
- Les symboles de chaque pays. Il utilise ceux de la configuration `C` : point, virgule, et un espace pour `L`. Un
  `$` peut être mis tel quel dans le modèle.
- Les modèles d'Oracle, de Snowflake ou de Spark, qui ont la même apparence et donnent d'autres réponses.
- Pour montrer des nombres à des personnes dans leur langue, [icu](https://crates.io/crates/icu) convient mieux.

## Comment il fonctionne

Le modèle est lu une seule fois, et dit combien de chiffres il y a et où va le signe. Le nombre est arrondi sous
forme de texte : un `numeric` de n'importe quelle taille est donc exact. Ce que la documentation ne dit pas a été
trouvé en interrogeant PostgreSQL, et non dans son code.

## Version minimale de Rust prise en charge

Rust 1.88. Il n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/pgnum/discussions) pour vos questions.

## Licence

[pgnum](https://github.com/fernandodilland/pgnum) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
