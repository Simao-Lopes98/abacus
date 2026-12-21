# abacus
Engineering Calculator

> [!WARNING]
> **Vibe coded.** This project was written largely by an AI assistant (Claude)
> and has had only light human review. It has unit tests, but double-check
> results before relying on them for anything important.

A terminal calculator built around power-of-3 SI prefixes. Results are shown
in engineering notation by default (`0.0047` → `4.7m`).

## Build

```sh
cargo build --release   # binary at target/release/abacus
```

## Usage

```sh
abacus                      # interactive REPL (history in ~/.abacus_history)
abacus "10m -> n"           # one-shot: prints 10000000n and exits
abacus 10m to n             # same; 'to' avoids quoting the '>'
```

### Prefixes

Write the prefix directly after a number: `4.7k`, `100n`, `2.2u`, `1e3k`.

| f | p | n | u / µ | m | k / K | M | G | T |
|---|---|---|---|---|---|---|---|---|
| 1e-15 | 1e-12 | 1e-9 | 1e-6 | 1e-3 | 1e3 | 1e6 | 1e9 | 1e12 |

Letters are case-sensitive (`m` = milli, `M` = mega). A letter that is not
glued to a number is a variable name, so `m * 2m` multiplies variable `m` by 2 milli.

### Expressions

- Operators: `+ - * / % ^` and parentheses (`-2^2` = `-4`)
- Functions: `sqrt abs ln log log10 log2 exp sin cos tan asin acos atan floor ceil round`
- Constants: `pi`, `e`
- Variables: `x = 10k`, then use `x`; `ans` holds the last result

### Conversion

`<expr> -> <target>` or `<expr> to <target>`, where the target is:

| Target | Example | Result |
|---|---|---|
| prefix letter | `10m -> n` | `10000000n` |
| `base` / `1` | `4.7k -> base` | `4700` |
| `eng` (default) | `4700 -> eng` | `4.7k` |
| `sci` | `4.7m -> sci` | `4.7e-3` |

### REPL commands

`help`, `vars`, `quit` / `exit` (or Ctrl-D)
