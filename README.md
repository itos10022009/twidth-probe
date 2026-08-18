# twidth-probe

Probe terminal width from `--width`, `COLUMNS`, or `stty size`, then wrap standard input to that column count.

```sh
printf 'one two three four five six\n' | cargo run -- --fallback 80
```
