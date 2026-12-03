import Foundation
import XCTest
import PublicProjectsLiechtensteinPassportNumber

final class LiechtensteinPassportNumberTests: XCTestCase {
    /// Every worked example in spec/index.md, with its documented result (nil when valid).
    let worked: [(String, ErrorKind?)] = [
        ("R00536", nil),
        ("R0053", .length),
        ("000536", .structure),
        ("§00536", .characters),
    ]

    /// Asserts the result of `validate` for one value; nil means valid.
    func expect(_ value: String, _ want: ErrorKind?, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(LiechtensteinPassportNumber.validate(value), want, "validate(\(value.debugDescription))", file: file, line: line)
    }

    /// Asserts that two strings have the same UTF-8 bytes (String == would allow canonical
    /// equivalents).
    func sameBytes(_ a: String, _ b: String, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(Array(a.utf8), Array(b.utf8), "\(a.debugDescription) != \(b.debugDescription)", file: file, line: line)
    }

    func testExampleIsValidAndEveryConstructorAgrees() throws {
        expect("R00536", nil)
        XCTAssertTrue(LiechtensteinPassportNumber.isValid("R00536"))
        let id = try LiechtensteinPassportNumber.parse("R00536")
        sameBytes(id.value, LiechtensteinPassportNumber.compact("R00536"))
        sameBytes(id.value, "R00536")
        sameBytes(id.description, id.value)
        XCTAssertEqual(LiechtensteinPassportNumber("R00536"), id)
        XCTAssertEqual(LiechtensteinPassportNumber(id.description), id)
        XCTAssertEqual(try LiechtensteinPassportNumber.parse(LiechtensteinPassportNumber.compact("R00536")), id, "two spellings of one identifier differ")
        XCTAssertEqual(Set([id, try LiechtensteinPassportNumber.parse(LiechtensteinPassportNumber.compact("R00536"))]).count, 1)
        XCTAssertFalse(id < id)
        let data = try JSONEncoder().encode([id])
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        XCTAssertEqual(String(decoding: try encoder.encode([id]), as: UTF8.self), "[\"R00536\"]")
        XCTAssertEqual(try JSONDecoder().decode([LiechtensteinPassportNumber].self, from: data), [id])
        XCTAssertThrowsError(try JSONDecoder().decode([LiechtensteinPassportNumber].self, from: Data("[\"§00536\"]".utf8)))
    }

    func testWorkedExamples() {
        for (value, want) in worked {
            expect(value, want)
            XCTAssertEqual(LiechtensteinPassportNumber.isValid(value), want == nil, "isValid(\(value.debugDescription)) disagrees with validate")
            XCTAssertEqual(LiechtensteinPassportNumber(value) == nil, want != nil)
            do {
                let id = try LiechtensteinPassportNumber.parse(value)
                XCTAssertNil(want, "parse(\(value.debugDescription)) accepted")
                sameBytes(id.value, LiechtensteinPassportNumber.compact(value))
            } catch {
                XCTAssertEqual(error as? ErrorKind, want, "parse(\(value.debugDescription)) threw \(error)")
            }
        }
    }

    func testCompactIsIdempotent() {
        for (value, want) in worked {
            let once = LiechtensteinPassportNumber.compact(value)
            sameBytes(LiechtensteinPassportNumber.compact(once), once)
            expect(once, want)
        }
    }

    func testValidationIsTotal() {
        let scalars = Array("R00536".unicodeScalars)
        let replacements: [Unicode.Scalar] = ["é", "€", "𝟘", "\u{0}", "a", "Z", "-", " ", "\u{301}"]
        for i in scalars.indices {
            for r in replacements {
                var copied = scalars
                copied[i] = r
                let value = String(String.UnicodeScalarView(copied))
                _ = LiechtensteinPassportNumber.validate(value)
                _ = LiechtensteinPassportNumber.compact(value)
                _ = LiechtensteinPassportNumber(value)
            }
        }
        for i in 0..<max(scalars.count - 1, 0) {
            for r in ["é", "ß", "Ñ", "𝟘", "e\u{301}", "🇬🇧"] {
                let value = String(String.UnicodeScalarView(scalars[..<i])) + r + String(String.UnicodeScalarView(scalars[(i + 2)...]))
                _ = LiechtensteinPassportNumber.validate(value)
            }
        }
        for n in 0..<40 {
            for c in ["0", "9", "A", "é", "€", "§"] {
                _ = LiechtensteinPassportNumber.validate(String(repeating: c, count: n))
            }
        }
        // Swift strings are always valid Unicode; decoding invalid UTF-8 gives U+FFFD.
        _ = LiechtensteinPassportNumber.validate(String(decoding: [0xFF, 0xFE], as: UTF8.self))
    }

    func testErrorsNameTheRuleAndNeverEchoTheInput() {
        let error = LiechtensteinPassportNumber.validate("§00536")
        XCTAssertEqual(error, .characters)
        XCTAssertEqual(error?.description, "characters that cannot appear in this identifier")
        XCTAssertFalse(String(describing: error).contains("§"))
        XCTAssertEqual(ErrorKind.checksum.description, "the check digit or check letter does not match")
        XCTAssertEqual(ErrorKind.allCases.map(\.rawValue), ["Characters", "Length", "Checksum", "Date", "Structure"])
    }

    // Scheme-specific cases, ported from the Rust crate's tests.

    func testCoversWorkedCases() {
        expect("R0053", .length)
        expect("000536", .structure)
    }
}
