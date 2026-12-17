---
title: "Identifier: National Passport Number (Liechtenstein)"
identifier: liechtenstein-passport-number
version: 0.1.0
status: accepted
---

# Identifier: National Passport Number (Liechtenstein)

| | |
|---|---|
| Country | Liechtenstein |
| Country (native) | Liechtenstein |
| ISO 3166 code | `LI` |
| Identifier | National Passport Number |
| Native name | Reisepass-Nummer |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length`, `Structure` |

## Description

Combination of 1 letter and 5 numbers, for example R00536.

## Where it is found

Liechtenstein passport (Reisepass) issued by the Office of Civil Affairs.

## Validation is not verification

A value that passes `validate` is well formed. Only the issuing authority can say whether it was
issued, whether it is current, and to whom it belongs.

## References

- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
- Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` components, whose documented format
  and validator the family follows.
- The reference implementation, the Rust crate [`liechtenstein-passport-number`](https://github.com/publicprojects-io/liechtenstein-passport-number/tree/main/implementations/rust).
