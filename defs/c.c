// ==== liechtenstein-passport-number
/* Checks that s is exactly letters upper-case letters followed by digits digits:
 * a non-alphanumeric or lower-case character is Characters, the wrong total length is
 * Length, and letters and digits in the wrong places are Structure. */
static E letters_then_digits(const char *s, size_t n, size_t letters, size_t digits) {
    // Reject anything outside digits and upper-case letters first.
    if (!is_upper_alnum(s, n)) {
        return E_CHARACTERS;
    }
    // The total length is fixed by the layout.
    if (n != letters + digits) {
        return E_LENGTH;
    }
    // The prefix must be all letters and the rest all digits.
    if (is_upper(s, letters) && is_digits(s + letters, n - letters)) {
        return E_OK;
    }
    return E_STRUCTURE;
}
static E validate_compact(const char *s, size_t n) {
    // Format only: one letter then five digits. No check digit is applied because none is
    // published.
    return letters_then_digits(s, n, 1, 5);
}
// TESTS
static void test_covers_worked_cases(void) {
    expect("R0053", E_LENGTH);
    expect("000536", E_STRUCTURE);
}
