//! # National Passport Number — Liechtenstein
//!
//! Validate the National Passport Number of Liechtenstein (Reisepass-Nummer).
//!
//! Combination of 1 letter and 5 numbers, for example R00536.
//!
//! **Where to find it:** Liechtenstein passport (Reisepass) issued by the Office of Civil Affairs.
//!
//! |  |  |
//! |---|---|
//! | Country | Liechtenstein, ISO 3166 code `LI` |
//! | Identifier | National Passport Number |
//! | Native name | Reisepass-Nummer |
//! | Check digit | none published; format rules only |
//! | Errors this crate can report | [`Error::Characters`], [`Error::Length`], [`Error::Structure`] |
//!
//! ## Format
//!
//! 1 letter followed by 5 digits (e.g. R00536).
//!
//! ## Validation rules
//!
//! One upper-case letter followed by five digits. No check digit is published.
//!
//! The rules are tried in order and the first one broken is reported:
//!
//! - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
//! - [`Error::Length`]: too few or too many characters once separators are removed.
//! - [`Error::Structure`]: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
//!
//! A string that breaks a rule is invalid data, so it is reported, never repaired: nothing is
//! trimmed to length, padded, re-cased or guessed. A value that passes is well formed; it does not
//! prove that the identifier was issued, or that it belongs to the person presenting it.
//!
//! ## Normalization
//!
//! The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
//! See [`compact`].
//!
//! ## Quick start
//!
//! ```
//! use liechtenstein_passport_number::{is_valid, validate, Error};
//!
//! assert_eq!(validate("R00536"), Ok(()));
//! assert!(is_valid("R00536"));
//! assert_eq!(validate("§00536"), Err(Error::Characters));
//! ```
//!
//! ## Handling errors
//!
//! Every [`Error`] variant names the rule that failed, so a form can say exactly what is wrong.
//!
//! ```
//! use liechtenstein_passport_number::{validate, Error};
//!
//! match validate("R00536") {
//!     Ok(()) => println!("valid"),
//!     Err(Error::Characters) => println!("characters: {error_text}", error_text = Error::Characters),
//!     Err(Error::Length) => println!("length: {error_text}", error_text = Error::Length),
//!     Err(Error::Structure) => println!("structure: {error_text}", error_text = Error::Structure),
//!     Err(other) => println!("invalid: {other}"),
//! }
//! ```
//!
//! ## Keeping a validated value
//!
//! [`LiechtensteinPassportNumber`] holds an identifier that has passed [`validate`], in its
//! [`compact`] form, so code that
//! receives one never needs to validate it again.
//!
//! ```
//! use liechtenstein_passport_number::LiechtensteinPassportNumber;
//!
//! let id: LiechtensteinPassportNumber = "R00536".parse()?;
//! assert_eq!(id.as_str(), "R00536");
//! # Ok::<(), liechtenstein_passport_number::Error>(())
//! ```
//!
//! ## Worked examples
//!
//! ```
//! use liechtenstein_passport_number::{validate, Error};
//!
//! assert_eq!(validate("R00536"), Ok(()));
//! assert_eq!(validate("R0053"), Err(Error::Length));
//! assert_eq!(validate("000536"), Err(Error::Structure));
//! assert_eq!(validate("§00536"), Err(Error::Characters));
//! ```
//!
//! ## Privacy
//!
//! A national identifier is personal data. Validate it where it is entered, store it only where
//! it is needed, and keep it out of logs, URLs and error messages. This crate never logs, stores or
//! transmits anything; [`Error`] values carry no part of the input.
//!
//! ## Specification
//!
//! The contract this crate implements, with every rule and worked example, is in `spec/index.md`
//! in the crate's source. The spec is the source of truth: a change to a rule changes the spec,
//! the code, this documentation and the tests together.
//!
//! ## References
//!
//! - [Liechtenstein passport](https://en.wikipedia.org/wiki/Liechtenstein_passport)
//! - Lily Design System `liechtenstein-passport-number-input` and `liechtenstein-passport-number-view` components, whose documented format
//!   and validator this crate follows.
//!
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::pedantic)]

use core::fmt;
use core::str::FromStr;

/// Why an identifier failed validation: which rule it broke.
///
/// [`validate`] reports the first rule broken. The variants are the same in every identifier
/// crate of this family, so code that handles several identifiers can treat their errors alike.
/// An `Error` carries no part of the rejected input, so it is safe to log.
///
/// # Examples
///
/// ```
/// use liechtenstein_passport_number::{validate, Error};
///
/// let error = validate("§00536").unwrap_err();
/// assert_eq!(error, Error::Characters);
/// assert_eq!(error.to_string(), "characters that cannot appear in this identifier");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    /// Characters that cannot appear in this identifier. This crate reports it for a character
    /// outside the identifier's alphabet, such as a letter where only digits belong, a lower-case
    /// letter, or a symbol.
    ///
    /// ```
    /// assert_eq!(liechtenstein_passport_number::validate("§00536"), Err(liechtenstein_passport_number::Error::Characters));
    /// ```
    Characters,

    /// The wrong number of characters. This crate reports it for too few or too many characters
    /// once separators are removed.
    ///
    /// ```
    /// assert_eq!(liechtenstein_passport_number::validate("R0053"), Err(liechtenstein_passport_number::Error::Length));
    /// ```
    Length,

    /// The check digit or check letter does not match. This identifier's rules never report this
    /// variant; it exists so that every identifier crate has the same error type.
    Checksum,

    /// An embedded date of birth that is not a real calendar date. This identifier's rules never
    /// report this variant; it exists so that every identifier crate has the same error type.
    Date,

    /// Another structural rule of the scheme (an unassigned prefix, a reserved block, an impossible
    /// serial). This crate reports it for a rule of the scheme is broken, such as an unassigned
    /// prefix, a reserved block, a region code that does not exist, or a serial that is never
    /// issued.
    ///
    /// ```
    /// assert_eq!(liechtenstein_passport_number::validate("000536"), Err(liechtenstein_passport_number::Error::Structure));
    /// ```
    Structure,
}

/// Writes a short lower-case description of the rule that failed, suitable for a log line or
/// as the basis of a user-facing message.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Characters => "characters that cannot appear in this identifier",
            Self::Length => "the wrong number of characters",
            Self::Checksum => "the check digit or check letter does not match",
            Self::Date => "an embedded date that is not a real calendar date",
            Self::Structure => "a structural rule of the scheme is broken",
        })
    }
}

/// `Error` is a standard error, so it works with `?`, `Box<dyn std::error::Error>` and error
/// reporting crates.
impl std::error::Error for Error {}

/// Short alias used by the validator below, so that each rule reads `Err(E::Checksum)`.
type E = Error;

/// Validates a National Passport Number (Liechtenstein).
///
/// One upper-case letter followed by five digits. No check digit is published.
///
/// The value is first reduced to its [`compact`] form; the rules then run in order and the
/// first one broken is returned.
///
/// # Arguments
///
/// * `value` — the identifier as typed or stored, with or without separators.
///
/// # Returns
///
/// `Ok(())` when every rule passes. A passing value is well formed; it is not proof that the
/// identifier was issued.
///
/// # Errors
///
/// - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
/// - [`Error::Length`]: too few or too many characters once separators are removed.
/// - [`Error::Structure`]: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
///
/// # Examples
///
/// ```
/// use liechtenstein_passport_number::{validate, Error};
///
/// assert_eq!(validate("R00536"), Ok(()));
/// assert_eq!(validate("§00536"), Err(Error::Characters));
/// ```
pub fn validate(value: &str) -> Result<(), Error> {
    // Separators are removed first, then the identifier's own rules run on what remains.
    validate_compact(&compact(value))
}

/// True when [`validate`] accepts the identifier.
///
/// Use it where only a yes or no is needed, such as filtering a list; use [`validate`] when the
/// reason for a rejection matters.
///
/// # Examples
///
/// ```
/// use liechtenstein_passport_number::is_valid;
///
/// assert!(is_valid("R00536"));
/// assert!(!is_valid(""));
/// ```
#[must_use]
pub fn is_valid(value: &str) -> bool {
    validate(value).is_ok()
}

/// A National Passport Number (Liechtenstein) that has passed [`validate`], held in its
/// [`compact`] form.
///
/// The only ways to make one are [`LiechtensteinPassportNumber::parse`], [`str::parse`] and [`TryFrom<&str>`], and each
/// validates first, so holding a `LiechtensteinPassportNumber` proves the value is well formed. Equality, ordering
/// and hashing use the compact form, so two spellings of the same identifier compare equal.
///
/// # Examples
///
/// ```
/// use liechtenstein_passport_number::LiechtensteinPassportNumber;
///
/// let id: LiechtensteinPassportNumber = "R00536".parse()?;
/// assert_eq!(id.as_str(), "R00536");
/// assert_eq!(id.to_string(), "R00536");
/// # Ok::<(), liechtenstein_passport_number::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LiechtensteinPassportNumber(String);

impl LiechtensteinPassportNumber {
    /// Validates the identifier and keeps its [`compact`] form.
    ///
    /// # Errors
    ///
    /// The first rule the identifier breaks, as an [`Error`]; see [`validate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use liechtenstein_passport_number::{LiechtensteinPassportNumber, Error};
    ///
    /// assert!(LiechtensteinPassportNumber::parse("R00536").is_ok());
    /// assert_eq!(LiechtensteinPassportNumber::parse("§00536"), Err(Error::Characters));
    /// ```
    pub fn parse(value: &str) -> Result<Self, Error> {
        let normalized = compact(value);
        validate_compact(&normalized)?;
        Ok(Self(normalized))
    }

    /// The identifier in its [`compact`] form.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = liechtenstein_passport_number::LiechtensteinPassportNumber::parse("R00536").unwrap();
    /// assert_eq!(id.as_str(), "R00536");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The identifier in its [`compact`] form, as an owned string.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = liechtenstein_passport_number::LiechtensteinPassportNumber::parse("R00536").unwrap();
    /// assert_eq!(id.into_string(), "R00536");
    /// ```
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// Parses with [`LiechtensteinPassportNumber::parse`], so `"...".parse::<LiechtensteinPassportNumber>()` validates.
impl FromStr for LiechtensteinPassportNumber {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Converts with [`LiechtensteinPassportNumber::parse`], so `LiechtensteinPassportNumber::try_from("...")` validates.
impl TryFrom<&str> for LiechtensteinPassportNumber {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Writes the [`compact`] form, without separators.
impl fmt::Display for LiechtensteinPassportNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Borrows the [`compact`] form.
impl AsRef<str> for LiechtensteinPassportNumber {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
///
/// [`validate`] calls this first, and [`LiechtensteinPassportNumber`] stores its result. It never fails and never
/// panics: validation, not normalization, decides whether the value is acceptable. Applying it
/// twice gives the same result as applying it once.
///
/// # Examples
///
/// ```
/// assert_eq!(liechtenstein_passport_number::compact("R00536"), "R00536");
/// ```
#[must_use]
pub fn compact(value: &str) -> String {
    strip_separators(value)
}

// ---------------------------------------------------------------------------------------------
// The validator. It receives the compact form and applies the scheme's rules in order,
// returning the first rule broken. Every slice it takes is preceded by a character or
// length check, so slicing never splits a multi-byte character and never panics.

fn validate_compact(s: &str) -> Result<(), E> {
    // Format only: one letter then five digits. No check digit is applied because none is
    // published.
    letters_then_digits(s, 1, 5)
}
/// Checks that `s` is exactly `letters` upper-case letters followed by `digits` digits:
/// a non-alphanumeric or lower-case character is `Characters`, the wrong total length is
/// `Length`, and letters and digits in the wrong places are `Structure`.
fn letters_then_digits(s: &str, letters: usize, digits: usize) -> Result<(), E> {
    // Reject anything outside digits and upper-case letters first.
    if !is_upper_alnum(s) {
        return Err(E::Characters);
    }
    // The total length is fixed by the layout.
    if s.len() != letters + digits {
        return Err(E::Length);
    }
    // The prefix must be all letters and the rest all digits.
    if is_upper(&s[..letters]) && is_digits(&s[letters..]) {
        Ok(())
    } else {
        Err(E::Structure)
    }
}

// ---------------------------------------------------------------------------------------------
// Private helpers. Each identifier crate carries its own copy of the helpers it uses, so the
// crates share no code and have no dependencies.

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
fn strip_separators(value: &str) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-' | '/'))
        .collect()
}

/// True when `s` is non-empty and every character is an ASCII digit.
fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// True when `s` is non-empty and every character is an ASCII upper-case letter.
fn is_upper(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// True when `s` is non-empty and every character is an ASCII digit or upper-case letter.
fn is_upper_alnum(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
}

/// The README's code examples, compiled and run as doctests so that the README cannot drift
/// from the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The documented example is valid, and every constructor agrees with `validate`.
    #[test]
    fn example_is_valid() {
        assert_eq!(validate("R00536"), Ok(()));
        assert!(is_valid("R00536"));
        let id = LiechtensteinPassportNumber::parse("R00536").unwrap();
        assert_eq!(id.as_str(), compact("R00536"));
        assert_eq!(id.as_str(), "R00536");
        assert_eq!(id.to_string(), id.as_ref());
        assert_eq!(
            LiechtensteinPassportNumber::try_from("R00536"),
            Ok(id.clone())
        );
        assert_eq!(
            "R00536".parse::<LiechtensteinPassportNumber>(),
            Ok(id.clone())
        );
        assert_eq!(id.into_string(), compact("R00536"));
    }

    /// Every worked example in the spec gives the documented result.
    #[test]
    fn worked_examples() {
        assert_eq!(validate("R00536"), Ok(()));
        assert_eq!(validate("R0053"), Err(E::Length));
        assert_eq!(validate("000536"), Err(E::Structure));
        assert_eq!(validate("§00536"), Err(E::Characters));
    }

    /// Invariant: `compact` is idempotent, and validating a value or its compact form agrees.
    #[test]
    fn compact_is_idempotent() {
        for (value, _) in WORKED {
            let once = compact(value);
            assert_eq!(compact(&once), once);
            assert_eq!(validate(value), validate(&once));
        }
    }

    /// Invariant: validation is total. No input panics, including multi-byte characters at
    /// every position and strings of every length up to well past the identifier's.
    #[test]
    fn never_panics() {
        let example: Vec<char> = "R00536".chars().collect();
        for i in 0..example.len() {
            for replacement in ['é', '€', '𝟘', '\u{0}', 'a', 'Z', '-', ' '] {
                let mut chars = example.clone();
                chars[i] = replacement;
                let value: String = chars.iter().collect();
                let _ = validate(&value);
                let _ = compact(&value);
            }
        }
        // A two-byte character in place of two one-byte characters keeps the byte length the
        // same, which catches a validator that checks the length in bytes and then slices.
        for i in 0..example.len().saturating_sub(1) {
            for replacement in ['é', 'ß', 'Ñ'] {
                let mut chars = example.clone();
                chars[i] = replacement;
                chars.remove(i + 1);
                let _ = validate(&chars.iter().collect::<String>());
            }
        }
        for n in 0..40 {
            for c in ['0', '9', 'A', 'é', '€', '§'] {
                let _ = validate(&c.to_string().repeat(n));
            }
        }
    }

    /// Invariant: an `Error` displays as a fixed description and never echoes the input.
    #[test]
    fn errors_do_not_echo_input() {
        let error = validate("§00536").unwrap_err();
        assert_eq!(error, E::Characters);
        assert!(!error.to_string().contains('§'));
        assert_eq!(
            E::Checksum.to_string(),
            "the check digit or check letter does not match"
        );
    }

    /// The worked examples, shared by the tests above.
    const WORKED: &[(&str, Result<(), Error>)] = &[
        ("R00536", Ok(())),
        ("R0053", Err(Error::Length)),
        ("000536", Err(Error::Structure)),
        ("§00536", Err(Error::Characters)),
    ];

    /// The `WORKED` table and the assertions in `worked_examples` agree.
    #[test]
    fn worked_table() {
        for (value, expected) in WORKED {
            assert_eq!(validate(value), *expected, "{value}");
        }
    }

    #[test]
    fn covers_worked_cases() {
        assert_eq!(validate("R0053"), Err(E::Length));
        assert_eq!(validate("000536"), Err(E::Structure));
    }
}
