---
title: "Format: National Passport Number (Liechtenstein)"
identifier: liechtenstein-passport-number
version: 0.1.0
status: accepted
---

# Format: National Passport Number (Liechtenstein)

## Written format

1 letter followed by 5 digits (e.g. R00536).

## Rules in brief

One upper-case letter followed by five digits. No check digit is published.

The rules are defined exactly, and in order, in [algorithm.md](algorithm.md).

## Normalization

`compact(value)` returns the form that is validated and stored.

The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.

Precisely: every space (U+0020), full stop `.`, hyphen-minus `-` and solidus `/` is removed, wherever it appears; every other character, including other whitespace, letters of any case and non-ASCII characters, is kept in order. See [`strip_separators`](algorithm.md#strip_separators).

`compact` is total (it returns for every string and never fails) and idempotent
(`compact(compact(x)) == compact(x)`). It decides nothing: whether the value is acceptable is
decided by `validate`, which reads `compact(value)`.

| Example | Input | `compact(input)` |
|---|---|---|
| [CV-1](test-vectors.md#cv-1) | `R00536` | `R00536` |

## Example

`R00536` is valid; its compact form is `R00536`.
