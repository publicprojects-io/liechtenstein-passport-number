# PublicProjects.LiechtensteinPassportNumber

Validate the **National Passport Number** of **Liechtenstein** — Reisepass-Nummer (Liechtenstein) — in C#.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C# twin of the Rust crate [`liechtenstein-passport-number`](https://github.com/publicprojects-io/liechtenstein-passport-number/tree/main/implementations/rust): same rules, same results.

## Introduction

Combination of 1 letter and 5 numbers, for example R00536.

**Where to find it:** Liechtenstein passport (Reisepass) issued by the Office of Civil Affairs.

| | |
|---|---|
| Country | Liechtenstein, ISO 3166 code `LI` |
| Identifier | National Passport Number |
| Native name | Reisepass-Nummer |
| Check digit | none published; format rules only |

People mistype identifiers. A check digit, where the scheme has one, catches most single-digit
mistakes and swapped neighbours; format and date rules catch much of the rest. Validating at
the point of entry turns a silent data-quality problem into an immediate, specific message.

Validation is not verification. A valid value is well formed; only the issuing authority can say
whether it was issued, and to whom.

## Installation

```sh
dotnet add package PublicProjects.LiechtensteinPassportNumber
```

The package targets .NET 8 or later. Everything is in the `PublicProjects` namespace, under names unique to this identifier, so it can be used alongside the other identifier packages of this family.

## Quick start

```csharp
using PublicProjects;

// A well-formed value passes.
LiechtensteinPassportNumber.Validate("R00536"); // null
LiechtensteinPassportNumber.IsValid("R00536"); // true

// A malformed value fails with the rule it broke.
LiechtensteinPassportNumber.Validate("\u00a700536"); // LiechtensteinPassportNumberError.Characters
```

## Tutorial

### 1. Validate what the user typed

```csharp
using PublicProjects;
using Xunit;

var typed = "R00536";
if (LiechtensteinPassportNumber.Validate(typed) is null)
{
    // Accept the value.
}
Assert.True(LiechtensteinPassportNumber.IsValid(typed));
```

### 2. Tell the user what is wrong

```csharp
using PublicProjects;
using Xunit;

static string Message(LiechtensteinPassportNumberError error) => error switch
{
        LiechtensteinPassportNumberError.Characters => "This number contains characters that are not allowed.",
        LiechtensteinPassportNumberError.Length => "This number has the wrong number of characters.",
        LiechtensteinPassportNumberError.Checksum => "This number looks mistyped: its check digit does not match.",
        LiechtensteinPassportNumberError.Date => "The date of birth in this number is not a real date.",
        LiechtensteinPassportNumberError.Structure => "This number does not follow the issuing rules.",
    _ => "This number is not valid.",
};

var error = LiechtensteinPassportNumber.Validate("\u00a700536");
Assert.Equal("This number contains characters that are not allowed.", error is { } e ? Message(e) : "");
```

### 3. Keep the validated value

```csharp
using PublicProjects;
using Xunit;

static string Record(LiechtensteinPassportNumber id) => $"stored {id.Value.Length} characters";

var id = LiechtensteinPassportNumber.Parse("R00536");
Assert.Equal("R00536", id.Value);
Assert.Equal("stored 6 characters", Record(id));
```

### 4. Normalize before storing

```csharp
using PublicProjects;
using Xunit;

Assert.Equal("R00536", LiechtensteinPassportNumber.Compact("R00536"));
```

### 5. Check many values at once

```csharp
using PublicProjects;
using Xunit;

string[] inputs = ["R00536", "\u00a700536", ""];
var accepted = inputs.Where(LiechtensteinPassportNumber.IsValid).ToArray();
Assert.Equal(new[] { "R00536" }, accepted);

var problems = inputs.Select(LiechtensteinPassportNumber.Validate).Where(error => error is not null).ToArray();
Assert.Equal(2, problems.Length);
```

### 6. Catch an invalid value

```csharp
using PublicProjects;
using Xunit;

var thrown = Assert.Throws<LiechtensteinPassportNumberException>(() => LiechtensteinPassportNumber.Parse("\u00a700536"));
Assert.Equal(LiechtensteinPassportNumberError.Characters, thrown.Error);
Assert.False(LiechtensteinPassportNumber.TryParse("\u00a700536", out _));
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `R00536` | `null` |
| `R0053` | `LiechtensteinPassportNumberError.Length` |
| `000536` | `LiechtensteinPassportNumberError.Structure` |
| `§00536` | `LiechtensteinPassportNumberError.Characters` |

## Format

1 letter followed by 5 digits (e.g. R00536).

## Validation rules

One upper-case letter followed by five digits. No check digit is published.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `LiechtensteinPassportNumberError.Characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§00536` |
| `LiechtensteinPassportNumberError.Length` | too few or too many characters once separators are removed | `R0053` |
| `LiechtensteinPassportNumberError.Structure` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `000536` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `LiechtensteinPassportNumber.Validate(string) : LiechtensteinPassportNumberError?` | Check a value; on failure, name the rule it broke. |
| `LiechtensteinPassportNumber.IsValid(string?) : bool` | Check a value when only yes or no matters. |
| `LiechtensteinPassportNumber.Compact(string) : string` | The normalized form that is validated and stored. |
| `LiechtensteinPassportNumber` | A validated value: `Parse` (throws), `TryParse`, `Value`, `ToString`, equality; implements `IParsable`. |
| `LiechtensteinPassportNumberError` | `Characters`, `Length`, `Checksum`, `Date`, `Structure`. |
| `LiechtensteinPassportNumber.Describe(LiechtensteinPassportNumberError) : string` | A fixed description of each error kind. |
| `LiechtensteinPassportNumberException` | Thrown by `Parse`; `Error` names the rule. Extends `FormatException`. |

A null string is a programming error, not invalid data: `Validate`, `Compact` and `Parse` throw `ArgumentNullException`, while `IsValid` and `TryParse` return false. Full documentation is in the XML documentation comments.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the XML documentation and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Nullable reference types, warnings as errors, and the recommended .NET analyzers; trimming- and AOT-compatible.
- **Same as Rust.** Results match the Rust crate `liechtenstein-passport-number` for every input.

## Privacy and security

A national identifier is personal data, and in many countries a sensitive one. Validate it where
it is entered; store it only where it is needed; keep it out of logs, URLs, analytics and error
messages. This package never logs, stores or transmits anything, and its errors carry no part
of the input.

## Limitations

- A valid value is well formed, not necessarily issued, current or belonging to the person who
  presents it. Only the issuing authority can confirm that.
- Only published rules are applied. This scheme publishes no check-digit algorithm, so format rules are all that can be checked.
- Rules follow the scheme as documented in the references below; issuing practice can change.

## Development

```sh
dotnet test     # unit tests, worked examples and the README examples
dotnet pack -c Release
```

## References

- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
- [Specification](spec/index.md)
- Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
