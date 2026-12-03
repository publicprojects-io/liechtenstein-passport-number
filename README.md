# National Passport Number (Liechtenstein)

Validate the **National Passport Number** of **Liechtenstein** — Reisepass-Nummer (Liechtenstein) across
15 programming languages, backed by a single language-neutral specification.

## At a glance

| | |
|---|---|
| Country | Liechtenstein, ISO 3166 code `LI` |
| Identifier | National Passport Number |
| Native name | Reisepass-Nummer |
| Example | `R00536` (compact form `R00536`) |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length`, `Structure` |

Combination of 1 letter and 5 numbers, for example R00536.

**Where to find it:** Liechtenstein passport (Reisepass) issued by the Office of Civil Affairs.

## Format and validation rules

**Format:** 1 letter followed by 5 digits (e.g. R00536).

**Rules:** One upper-case letter followed by five digits. No check digit is published.

Validation is not verification: a valid value is well formed, not proof that the identifier was
issued or belongs to a particular person.

## Specification

- [Language-neutral specification](../specifications/liechtenstein-passport-number-with-specifications/spec/index.md)
- [Algorithm (pseudocode)](../specifications/liechtenstein-passport-number-with-specifications/spec/algorithm.md)
- [Test vectors (JSON)](../specifications/liechtenstein-passport-number-with-specifications/test-vectors.json)
- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)

## Implementations

Every package is standalone, has zero runtime dependencies, and agrees with the Rust reference
crate on every input:

| Language | Package | Documentation | Package spec |
|---|---|---|---|
| C | [`liechtenstein-passport-number-c`](liechtenstein-passport-number-c/) | [README](liechtenstein-passport-number-c/README.md) | [spec](liechtenstein-passport-number-c/spec/index.md) |
| C++ | [`liechtenstein-passport-number-cpp`](liechtenstein-passport-number-cpp/) | [README](liechtenstein-passport-number-cpp/README.md) | [spec](liechtenstein-passport-number-cpp/spec/index.md) |
| C# | [`liechtenstein-passport-number-csharp`](liechtenstein-passport-number-csharp/) | [README](liechtenstein-passport-number-csharp/README.md) | [spec](liechtenstein-passport-number-csharp/spec/index.md) |
| Elixir | [`liechtenstein-passport-number-elixir`](liechtenstein-passport-number-elixir/) | [README](liechtenstein-passport-number-elixir/README.md) | [spec](liechtenstein-passport-number-elixir/spec/index.md) |
| Go | [`liechtenstein-passport-number-go`](liechtenstein-passport-number-go/) | [README](liechtenstein-passport-number-go/README.md) | [spec](liechtenstein-passport-number-go/spec/index.md) |
| Java | [`liechtenstein-passport-number-java`](liechtenstein-passport-number-java/) | [README](liechtenstein-passport-number-java/README.md) | [spec](liechtenstein-passport-number-java/spec/index.md) |
| JavaScript | [`liechtenstein-passport-number-javascript`](liechtenstein-passport-number-javascript/) | [README](liechtenstein-passport-number-javascript/README.md) | [spec](liechtenstein-passport-number-javascript/spec/index.md) |
| Kotlin | [`liechtenstein-passport-number-kotlin`](liechtenstein-passport-number-kotlin/) | [README](liechtenstein-passport-number-kotlin/README.md) | [spec](liechtenstein-passport-number-kotlin/spec/index.md) |
| PHP | [`liechtenstein-passport-number-php`](liechtenstein-passport-number-php/) | [README](liechtenstein-passport-number-php/README.md) | [spec](liechtenstein-passport-number-php/spec/index.md) |
| Python | [`liechtenstein-passport-number-python`](liechtenstein-passport-number-python/) | [README](liechtenstein-passport-number-python/README.md) | [spec](liechtenstein-passport-number-python/spec/index.md) |
| Ruby | [`liechtenstein-passport-number-ruby`](liechtenstein-passport-number-ruby/) | [README](liechtenstein-passport-number-ruby/README.md) | [spec](liechtenstein-passport-number-ruby/spec/index.md) |
| Rust | [`liechtenstein-passport-number-rust`](liechtenstein-passport-number-rust/) | [README](liechtenstein-passport-number-rust/README.md) | [spec](liechtenstein-passport-number-rust/spec/index.md) |
| Swift | [`liechtenstein-passport-number-swift`](liechtenstein-passport-number-swift/) | [README](liechtenstein-passport-number-swift/README.md) | [spec](liechtenstein-passport-number-swift/spec/index.md) |
| TypeScript | [`liechtenstein-passport-number-typescript`](liechtenstein-passport-number-typescript/) | [README](liechtenstein-passport-number-typescript/README.md) | [spec](liechtenstein-passport-number-typescript/spec/index.md) |
| Zig | [`liechtenstein-passport-number-zig`](liechtenstein-passport-number-zig/) | [README](liechtenstein-passport-number-zig/README.md) | [spec](liechtenstein-passport-number-zig/spec/index.md) |

## Privacy and security

A national identifier is personal data. Validate it at the point of entry, store it only where
needed, and keep it out of logs, URLs, analytics, and error messages. None of these packages log,
store, or transmit input, and their errors carry no part of the rejected value.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](../LICENSE.md).
