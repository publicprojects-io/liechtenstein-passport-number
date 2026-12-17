# liechtenstein-passport-number-with-c

Validate the **National Passport Number** of **Liechtenstein** — Reisepass-Nummer (Liechtenstein) — in C.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C twin of the Rust crate [`liechtenstein-passport-number`](https://github.com/publicprojects-io/liechtenstein-passport-number/tree/main/implementations/rust): same rules, same results.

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

Copy `include/liechtenstein_passport_number.h` and `src/liechtenstein_passport_number.c` into your project, or build the static library:

```sh
make            # build/libliechtenstein_passport_number.a
make test       # unit tests, worked examples, README examples, and a sanitizer run
```

or with CMake:

```sh
cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
```

The library needs a C11 compiler and nothing else: no allocation in the common case, no global state, no locale. Include it as `#include "liechtenstein_passport_number.h"`.

## Quick start

```c
#include "liechtenstein_passport_number.h"

/* A well-formed value passes. */
liechtenstein_passport_number_validate("R00536"); /* LIECHTENSTEIN_PASSPORT_NUMBER_OK */
liechtenstein_passport_number_is_valid("R00536"); /* true */

/* A malformed value fails with the rule it broke. */
liechtenstein_passport_number_validate("§00536"); /* LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS */
```

## Tutorial

### 1. Validate what the user typed

```c
#include <assert.h>
#include "liechtenstein_passport_number.h"

void example_validate(void) {
    const char *typed = "R00536";
    if (liechtenstein_passport_number_validate(typed) == LIECHTENSTEIN_PASSPORT_NUMBER_OK) {
        /* Accept the value. */
    }
    assert(liechtenstein_passport_number_is_valid(typed));
}
```

### 2. Tell the user what is wrong

```c
#include <assert.h>
#include <string.h>
#include "liechtenstein_passport_number.h"

static const char *message(liechtenstein_passport_number_result result) {
    switch (result) {
    case LIECHTENSTEIN_PASSPORT_NUMBER_OK:
        return "";
    case LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS:
        return "This number contains characters that are not allowed.";
    case LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH:
        return "This number has the wrong number of characters.";
    case LIECHTENSTEIN_PASSPORT_NUMBER_CHECKSUM:
        return "This number looks mistyped: its check digit does not match.";
    case LIECHTENSTEIN_PASSPORT_NUMBER_DATE:
        return "The date of birth in this number is not a real date.";
    case LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE:
        return "This number does not follow the issuing rules.";
    }
    return "This number is not valid.";
}

void example_message(void) {
    assert(strcmp(message(liechtenstein_passport_number_validate("§00536")), "This number contains characters that are not allowed.") == 0);
}
```

### 3. Keep the validated value

```c
#include <assert.h>
#include <string.h>
#include "liechtenstein_passport_number.h"

void example_parse(void) {
    liechtenstein_passport_number_value id;
    if (liechtenstein_passport_number_parse("R00536", &id) == LIECHTENSTEIN_PASSPORT_NUMBER_OK) {
        /* id.compact holds the compact form, ready to store. */
        assert(strcmp(id.compact, "R00536") == 0);
    }
}
```

### 4. Normalize before storing

```c
#include <assert.h>
#include <string.h>
#include "liechtenstein_passport_number.h"

void example_compact(void) {
    char out[64];
    /* Returns the length the compact form needs, like snprintf. */
    size_t needed = liechtenstein_passport_number_compact("R00536", out, sizeof out);
    assert(needed < sizeof out);
    assert(strcmp(out, "R00536") == 0);
}
```

### 5. Check many values at once

```c
#include <assert.h>
#include "liechtenstein_passport_number.h"

void example_many(void) {
    const char *inputs[] = {"R00536", "§00536", ""};
    size_t accepted = 0;
    size_t problems = 0;
    for (size_t i = 0; i < sizeof inputs / sizeof inputs[0]; i++) {
        if (liechtenstein_passport_number_is_valid(inputs[i])) {
            accepted++;
        } else {
            problems++;
        }
    }
    assert(accepted == 1 && problems == 2);
}
```

### 6. Describe an invalid value

```c
#include <assert.h>
#include <string.h>
#include "liechtenstein_passport_number.h"

void example_describe(void) {
    liechtenstein_passport_number_result result = liechtenstein_passport_number_validate("§00536");
    assert(result == LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS);
    /* The description names the rule; it never contains any part of the input. */
    assert(strcmp(liechtenstein_passport_number_describe(result), "characters that cannot appear in this identifier") == 0);
}
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `R00536` | `LIECHTENSTEIN_PASSPORT_NUMBER_OK` |
| `R0053` | `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH` |
| `000536` | `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE` |
| `§00536` | `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS` |

## Format

1 letter followed by 5 digits (e.g. R00536).

## Validation rules

One upper-case letter followed by five digits. No check digit is published.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§00536` |
| `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH` | too few or too many characters once separators are removed | `R0053` |
| `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `000536` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `liechtenstein_passport_number_result liechtenstein_passport_number_validate(const char *value)` | Check a value: `LIECHTENSTEIN_PASSPORT_NUMBER_OK`, or the kind of the first rule it broke. |
| `bool liechtenstein_passport_number_is_valid(const char *value)` | Check a value when only yes or no matters. |
| `size_t liechtenstein_passport_number_compact(const char *value, char *out, size_t out_size)` | Write the normalized form that is validated and stored; returns the length it needs, like `snprintf`. |
| `liechtenstein_passport_number_validate_n`, `liechtenstein_passport_number_is_valid_n`, `liechtenstein_passport_number_compact_n` | The same, for a string given by pointer and length (which may hold NUL bytes). |
| `liechtenstein_passport_number_result liechtenstein_passport_number_parse(const char *value, liechtenstein_passport_number_value *out)` | Validate and keep the compact form in a `liechtenstein_passport_number_value`. |
| `const char *liechtenstein_passport_number_describe(liechtenstein_passport_number_result result)` | A short description of the rule, which never contains any part of the input. |
| `liechtenstein_passport_number_result` | `LIECHTENSTEIN_PASSPORT_NUMBER_OK` (0), `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS`, `LIECHTENSTEIN_PASSPORT_NUMBER_LENGTH`, `LIECHTENSTEIN_PASSPORT_NUMBER_CHECKSUM`, `LIECHTENSTEIN_PASSPORT_NUMBER_DATE`, `LIECHTENSTEIN_PASSPORT_NUMBER_STRUCTURE`. |

Every function is total over NUL-terminated strings, of any length and any bytes, and never reads or writes out of bounds. A `NULL` value is rejected as `LIECHTENSTEIN_PASSPORT_NUMBER_CHARACTERS` (and compacts to the empty string). Every public symbol starts with `liechtenstein_passport_number_` or `LIECHTENSTEIN_PASSPORT_NUMBER_`, so this library links together with the other libraries of its family. Full documentation is in the Doxygen comments of `include/liechtenstein_passport_number.h`.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Doxygen comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Built with `-std=c11 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion`, and tested under AddressSanitizer and UndefinedBehaviorSanitizer; byte-level ASCII tests, as the Rust crate's.
- **No allocation in the common case.** The compact form is built in a 256-byte stack buffer; only a compact form longer than that (far beyond any identifier) is built on the heap, so even a very long string gets exactly the Rust crate's answer.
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
make test    # unit tests, worked examples, README examples, sanitizer run
make clean
```

## References

- [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
- [Specification](spec/index.md)
- Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
