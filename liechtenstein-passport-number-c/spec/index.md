# Spec: National Passport Number (Liechtenstein) — C

- **Package**: `liechtenstein-passport-number-with-c`
- **Source**: [`src/liechtenstein_passport_number.c`](../src/liechtenstein_passport_number.c)
- **Status**: implemented
- **Twin**: the Rust crate `liechtenstein-passport-number`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `liechtenstein-passport-number` components and validator; [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)

This file is the contract for the package and the source of truth. Where the code, the
Doxygen comments, the README or the tests disagree with it, this file wins: fix the other file, or
change this spec on purpose and bring the others, and the Rust twin, into line in the same change.

## Identifier

| | |
|---|---|
| Country | Liechtenstein |
| ISO 3166 code | `LI` |
| Identifier | National Passport Number |
| Native name | Reisepass-Nummer |
| Check digit | none published |

Combination of 1 letter and 5 numbers, for example R00536.

Where a person finds it: Liechtenstein passport (Reisepass) issued by the Office of Civil Affairs.

## Format

1 letter followed by 5 digits (e.g. R00536).

## Normalization

### `size_t liechtenstein_passport_number_compact(const char *value, char *out, size_t out_size)`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; `NULL` compacts to the empty string; returns the full length and writes at most `out_size` bytes, NUL included.
- Idempotent: `compact(compact(x)) == compact(x)`.

| Input | `compact` |
|---|---|
| `R00536` | `R00536` |

## Contract

### `liechtenstein_passport_number_result liechtenstein_passport_number_validate(const char *value)`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: One upper-case letter followed by five digits. No check digit is published.
- The rules are tried in this order and the first broken is returned:

1. `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH`: too few or too many characters once separators are removed.
3. `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE`: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `LIECHTENSTEIN_PASSPORT_NUMBER_OK` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `LIECHTENSTEIN_PASSPORT_NUMBER_OK`, `Err(Error::K)` ↔ `LIECHTENSTEIN_PASSPORT_NUMBER_K`).

- `liechtenstein_passport_number_validate` returns `LIECHTENSTEIN_PASSPORT_NUMBER_OK` (zero) or exactly one of the five error kinds; `NULL` gives `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS`.
- `liechtenstein_passport_number_is_valid(x)` is true exactly when `liechtenstein_passport_number_validate(x)` is `LIECHTENSTEIN_PASSPORT_NUMBER_OK`.
- `liechtenstein_passport_number_compact(x, out, size)` returns the length of the compact form and, when `out` is not `NULL` and `size` is not zero, writes as much of it as fits followed by a NUL (as `snprintf` does); `out` may be `NULL` (then nothing is written).
- `liechtenstein_passport_number_parse(x, &v)` returns what `liechtenstein_passport_number_validate(x)` returns; on `LIECHTENSTEIN_PASSPORT_NUMBER_OK`, `v.compact` holds the compact form, otherwise the empty string.
- `liechtenstein_passport_number_describe(k)` returns the fixed description of `k`, the same text as the Rust crate's `Display`.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS` | `characters that cannot appear in this identifier` | yes |
| `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH` | `the wrong number of characters` | yes |
| `LIECHTENSTEIN_PASSPORT_NUMBER_CHECKSUM` | `the check digit or check letter does not match` | no |
| `LIECHTENSTEIN_PASSPORT_NUMBER_DATE` | `an embedded date that is not a real calendar date` | no |
| `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE` | `a structural rule of the scheme is broken` | yes |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `R00536` | `LIECHTENSTEIN_PASSPORT_NUMBER_OK` |
| `R0053` | `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH` |
| `000536` | `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE` |
| `§00536` | `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS` |

## Invariants

- Pure: no I/O, no global state, no locale; the same input always gives the same result.
- Total: no string makes validation fail with anything other than an error kind, including empty
  strings, multi-byte characters at any position and strings of any length.
- No runtime dependencies, no code shared with other packages.
- Errors never echo the input.

## Out of scope

- Whether the identifier was issued, is current, or belongs to a particular person.
- Formatting an identifier for display with separators.
- Other identifiers issued by the same authority with a different shape.

## Change workflow

A change to a rule, a signature or an error condition updates, together and in the same change:

1. this file, and the Rust twin's spec;
2. the code in `src/liechtenstein_passport_number.c`, and the Rust twin's;
3. the Doxygen comments and the README;
4. the tests, including the worked examples table above.

## References

- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
- Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` component documentation.
