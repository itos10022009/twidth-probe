# twidth-probe

Probe terminal width from `--width`, `COLUMNS`, or `stty size`, then wrap standard input to that column count. Resolution falls back to 80 columns when probing fails.

```sh
printf 'one two three four five six\n' | cargo run -- --fallback 80
```

Long words are split by character count; blank lines pass through.
