# Spec: National Passport Number (Liechtenstein) — C#

- **Package**: `PublicProjects.LiechtensteinPassportNumber`
- **Source**: [`src/PublicProjects.LiechtensteinPassportNumber/LiechtensteinPassportNumber.cs`](../src/PublicProjects.LiechtensteinPassportNumber/LiechtensteinPassportNumber.cs)
- **Status**: implemented
- **Twin**: the Rust crate `liechtenstein-passport-number`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `liechtenstein-passport-number` components and validator; [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)

This file is the contract for the package and the source of truth. Where the code, the
XML documentation, the README or the tests disagree with it, this file wins: fix the other file, or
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

### `LiechtensteinPassportNumber.Compact(string value) : string`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; throws `ArgumentNullException` only for null.
- Idempotent: `Compact(Compact(x)) == Compact(x)`.

| Input | `compact` |
|---|---|
| `R00536` | `R00536` |

## Contract

### `LiechtensteinPassportNumber.Validate(string value) : LiechtensteinPassportNumberError?`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: One upper-case letter followed by five digits. No check digit is published.
- The rules are tried in this order and the first broken is returned:

1. `LiechtensteinPassportNumberError.Characters`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `LiechtensteinPassportNumberError.Length`: too few or too many characters once separators are removed.
3. `LiechtensteinPassportNumberError.Structure`: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `null` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `null`, `Err(Error::K)` ↔ `LiechtensteinPassportNumberError.K`).

- `LiechtensteinPassportNumber.IsValid(x)` is true exactly when `Validate(x)` is null; it is false for null.
- `LiechtensteinPassportNumber.Parse(x)` throws `LiechtensteinPassportNumberException` with `Error == e` exactly when `Validate(x) == e`; otherwise it holds `Compact(x)`.
- `LiechtensteinPassportNumber.TryParse(x, out id)` returns false exactly when `Parse` would throw.
- `Value` and `ToString()` give the compact form; equality and hashing compare it.
- The constructor is private; `default` holds an empty string and was never validated.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `LiechtensteinPassportNumberError.Characters` | `characters that cannot appear in this identifier` | yes |
| `LiechtensteinPassportNumberError.Length` | `the wrong number of characters` | yes |
| `LiechtensteinPassportNumberError.Checksum` | `the check digit or check letter does not match` | no |
| `LiechtensteinPassportNumberError.Date` | `an embedded date that is not a real calendar date` | no |
| `LiechtensteinPassportNumberError.Structure` | `a structural rule of the scheme is broken` | yes |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `R00536` | `null` |
| `R0053` | `LiechtensteinPassportNumberError.Length` |
| `000536` | `LiechtensteinPassportNumberError.Structure` |
| `§00536` | `LiechtensteinPassportNumberError.Characters` |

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
2. the code in `src/PublicProjects.LiechtensteinPassportNumber/LiechtensteinPassportNumber.cs`, and the Rust twin's;
3. the XML documentation and the README;
4. the tests, including the worked examples table above.

## References

- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
- Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` component documentation.
