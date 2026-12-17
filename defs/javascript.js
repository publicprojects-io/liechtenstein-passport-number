// ==== liechtenstein-passport-number
function validateCompact(s) {
    // Format only: one letter then five digits. No check digit is applied because none is
    // published.
    return lettersThenDigits(s, 1, 5);
}
/**
 * Checks that `s` is exactly `letters` upper-case letters followed by `digits` digits:
 * a non-alphanumeric or lower-case character is `Characters`, the wrong total length is
 * `Length`, and letters and digits in the wrong places are `Structure`.
 *
 * @param {string} s
 * @param {number} letters
 * @param {number} digits
 * @returns {ErrorKind | null}
 */
function lettersThenDigits(s, letters, digits) {
    // Reject anything outside digits and upper-case letters first.
    if (!isUpperAlnum(s)) return "Characters";
    // The total length is fixed by the layout.
    if (s.length !== letters + digits) return "Length";
    // The prefix must be all letters and the rest all digits.
    return isUpper(s.slice(0, letters)) && isDigits(s.slice(letters)) ? null : "Structure";
}
// TESTS
test("covers worked cases", () => {
    assert.deepEqual(validate("R0053"), { valid: false, error: "Length" });
    assert.deepEqual(validate("000536"), { valid: false, error: "Structure" });
});
