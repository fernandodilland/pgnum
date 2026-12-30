# pgnum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

PostgreSQL の `to_char` と `to_number` のテンプレートで、数を書いたり読んだりします。`9,999.99`、`FM999.00`、`S99`、`99PR`、`RN`、`9.99EEEE` などです。

PostgreSQL の SQL を扱うプログラムや、レポートにこれらのテンプレートがあり、データベースなしで同じ文字列が必要なプログラムのためのものです。独立したライブラリで、PostgreSQL の一部ではありません。

## 使い方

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

次は、三つの数をいくつかのテンプレートで書いたものです。空白が見えるように、角かっこで囲んでいます（[report.rs](../examples/report.rs)）。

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

依存クレートはありません。パターンの一覧は[ドキュメント](https://docs.rs/pgnum)に、すべての詳細は [PostgreSQL のドキュメント](https://www.postgresql.org/docs/current/functions-formatting.html)にあります。

## 読み取り

`to_number` は、理解できないものを無視します。PostgreSQL 19 では、`to_number('1,234.56', 'FM9,999.00')` は 1234.5 に、`to_number('(12)', '99PR')` は 1 になり、エラーも出ません。そのため、読み方を二通り用意しています。

- `read` は、テンプレートが書くものを受け付けます。ゼロ、空白、千の位の区切りが少なくても構いません。それ以外のものには、位置を示すエラーを返します。
- `read_like_postgres` は、`to_number` と同じ結果を返します。それが必要なプログラムのためのものです。

どちらも文字列を返すので、お使いの十進数の型ですべての桁を保てます。

## テスト方法

ランダムに作ったテンプレートと数で、PostgreSQL 19 と比べました。下に挙げる四つの違いは除いています。

| | 答え | 同じもの |
|---|---:|---:|
| `to_char` と `numeric` | 80,814 | すべて |
| `to_char` と `double precision` | 26,103 | すべて |
| `to_char` と `bigint` | 9,956 | すべて |
| `to_number` | 79,447 | すべて |

テンプレートのエラーも、同じ文面です。これらの答えの一部は、テストに含まれています。

意図的な違いが四つあります。

- `EEEE` を使うと、`numeric` や `bigint` の指数は、PostgreSQL が `double precision` で返すものと同じになります。99999 に `9.9EEEE` を使うと、`1.0e+05` です。
- `PR` が `MI`、`PL`、`SG` より前にあると、エラーになります。PostgreSQL が拒否するのは逆の順番だけです。
- `TH` は、`NaN` の後や、テンプレートに桁がないときには、語尾を付けません。PostgreSQL では、どちらもエラーになります。
- `V` では、大きな整数でも、その型のエラーにはなりません。このクレートは正確に計算するからです。

## このクレートがしないこと

- 日付。そのためには [sql-values](https://crates.io/crates/sql-values) があります。
- 国ごとの記号。使うのは設定 `C` の記号で、小数点はピリオド、区切りはコンマ、`L` は空白になります。`$` は、そのままテンプレートに書けます。
- Oracle、Snowflake、Spark のテンプレート。見た目は同じですが、答えは異なります。
- 数をその人の言語で表示するには、[icu](https://crates.io/crates/icu) のほうが適しています。

## 仕組み

テンプレートを一度だけ読み、桁がいくつあり、符号がどこに入るかを調べます。数は文字列のまま丸めるので、どんな大きさの `numeric` でも正確です。ドキュメントに書かれていないことは、PostgreSQL のコードからではなく、PostgreSQL に問い合わせて調べました。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/pgnum/discussions) をご利用ください。

## ライセンス

[pgnum](https://github.com/fernandodilland/pgnum) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
