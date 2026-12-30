# pgnum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![crates.io downloads](https://img.shields.io/crates/d/pgnum?style=social&logo=rust)](https://crates.io/crates/pgnum)
[![docs.rs](https://img.shields.io/docsrs/pgnum?style=social&logo=docsdotrs)](https://docs.rs/pgnum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pgnum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pgnum/actions/workflows/ci.yml)

用 PostgreSQL 中 `to_char` 和 `to_number` 的格式模板写出和读取数字：`9,999.99`、`FM999.00`、`S99`、`99PR`、`RN`、`9.99EEEE`。

它适用于使用 PostgreSQL 的 SQL 的程序，也适用于报表中带有这些模板、需要在没有数据库的情况下得到同样文本的程序。它是独立的，不是 PostgreSQL 的一部分。

## 用法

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

下面是三个数字用几种模板写出的结果，放在方括号中，以便看清空格（[report.rs](../examples/report.rs)）：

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

它没有依赖项。各种模式的说明在[文档](https://docs.rs/pgnum)中，全部细节在 [PostgreSQL 的文档](https://www.postgresql.org/docs/current/functions-formatting.html)中。

## 读取

`to_number` 会忽略它不理解的内容。在 PostgreSQL 19 中，`to_number('1,234.56', 'FM9,999.00')` 得到 1234.5，`to_number('(12)', '99PR')` 得到 1，而且都不报错。所以有两种读取方式：

- `read` 接受模板所写出的内容，零、空格和千位分隔符少一些也可以。遇到其他任何内容，它都会给出错误，并指出位置。
- `read_like_postgres` 的结果与 `to_number` 相同，供需要这种行为的程序使用。

两者都返回文本，这样你的十进制类型就能保留所有数字。

## 它是如何检验的

与 PostgreSQL 19 对比，使用随机生成的模板和数字，不包括下面的四处差异：

| | 结果数 | 相同 |
|---|---:|---:|
| `to_char`，使用 `numeric` | 80,814 | 全部 |
| `to_char`，使用 `double precision` | 26,103 | 全部 |
| `to_char`，使用 `bigint` | 9,956 | 全部 |
| `to_number` | 79,447 | 全部 |

模板的错误信息也完全相同。这些结果有一部分收录在测试中。

有四处差异是有意为之：

- 使用 `EEEE` 时，`numeric` 或 `bigint` 的指数与 PostgreSQL 处理 `double precision` 时的结果相同：99999 使用 `9.9EEEE` 会得到 `1.0e+05`。
- `PR` 放在 `MI`、`PL` 或 `SG` 之前是错误。PostgreSQL 只拒绝相反的顺序。
- 在 `NaN` 之后，或者模板中没有数字位时，`TH` 不会写出词尾。在 PostgreSQL 中，这两种情况都是错误。
- 使用 `V` 时，很大的整数不会给出其类型的错误，因为这里的计算是精确的。

## 它不做什么

- 日期。这可以用 [sql-values](https://crates.io/crates/sql-values)。
- 各个国家的符号。它使用 `C` 配置的符号：点、逗号，`L` 则是一个空格。`$` 可以直接写在模板中。
- Oracle、Snowflake 或 Spark 的模板，它们看起来一样，但结果不同。
- 如果要按人们自己的语言显示数字，[icu](https://crates.io/crates/icu) 更合适。

## 工作原理

模板只读取一次，从中得知有多少位数字，以及正负号放在哪里。数字以文本形式舍入，所以任意大小的 `numeric` 都是精确的。文档中没有说明的内容，是通过查询 PostgreSQL 得知的，而不是来自它的代码。

## 最低支持的 Rust 版本

Rust 1.88。它没有依赖项。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/pgnum/discussions) 提问。

## 许可证

[pgnum](https://github.com/fernandodilland/pgnum) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
