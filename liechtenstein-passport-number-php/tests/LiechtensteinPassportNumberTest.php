<?php

declare(strict_types=1);

namespace PublicProjects\LiechtensteinPassportNumber\Tests;

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;
use PublicProjects\LiechtensteinPassportNumber\ErrorKind;
use PublicProjects\LiechtensteinPassportNumber\IdentifierException;
use PublicProjects\LiechtensteinPassportNumber\LiechtensteinPassportNumber;

final class LiechtensteinPassportNumberTest extends TestCase
{
    /**
     * Every worked example in spec/index.md, with its documented result (null when valid).
     *
     * @return list<array{string, ?ErrorKind}>
     */
    public static function worked(): array
    {
        return [
            ['R00536', null],
            ['R0053', ErrorKind::Length],
            ['000536', ErrorKind::Structure],
            ['§00536', ErrorKind::Characters],
        ];
    }

    /**
     * Asserts the result of validate for one value; a null expected kind means valid.
     */
    private function expect(string $value, ?ErrorKind $expected): void
    {
        self::assertSame($expected, LiechtensteinPassportNumber::validate($value), $value);
    }

    public function testExampleIsValidAndEveryConstructorAgrees(): void
    {
        $this->expect('R00536', null);
        self::assertTrue(LiechtensteinPassportNumber::isValid('R00536'));
        $id = LiechtensteinPassportNumber::parse('R00536');
        self::assertSame(LiechtensteinPassportNumber::compact('R00536'), $id->value());
        self::assertSame('R00536', $id->value());
        self::assertSame($id->value(), (string) $id);
        $again = LiechtensteinPassportNumber::tryParse('R00536');
        self::assertNotNull($again);
        self::assertTrue($id->equals($again));
        self::assertTrue($id->equals(LiechtensteinPassportNumber::parse(LiechtensteinPassportNumber::compact('R00536'))));
        self::assertFalse($id->equals($id->value()));
        self::assertSame('"R00536"', json_encode($id, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
    }

    #[DataProvider('worked')]
    public function testWorkedExamples(string $value, ?ErrorKind $expected): void
    {
        $this->expect($value, $expected);
        self::assertSame($expected === null, LiechtensteinPassportNumber::isValid($value));
        if ($expected === null) {
            self::assertSame(LiechtensteinPassportNumber::compact($value), LiechtensteinPassportNumber::parse($value)->value());
        } else {
            try {
                LiechtensteinPassportNumber::parse($value);
                self::fail('parse accepted an invalid value');
            } catch (IdentifierException $e) {
                self::assertSame($expected, $e->kind());
            }
            self::assertNull(LiechtensteinPassportNumber::tryParse($value));
        }
    }

    #[DataProvider('worked')]
    public function testCompactIsIdempotent(string $value, ?ErrorKind $expected): void
    {
        $once = LiechtensteinPassportNumber::compact($value);
        self::assertSame($once, LiechtensteinPassportNumber::compact($once));
        $this->expect($once, $expected);
    }

    public function testValidationIsTotal(): void
    {
        $chars = preg_split('//u', 'R00536', -1, PREG_SPLIT_NO_EMPTY);
        self::assertIsArray($chars);
        $n = count($chars);
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            foreach (['é', '€', '𝟘', "\0", 'a', 'Z', '-', ' '] as $replacement) {
                $copy = $chars;
                $copy[$i] = $replacement;
                $values[] = implode('', $copy);
            }
        }
        for ($i = 0; $i + 1 < $n; $i++) {
            foreach (['é', 'ß', 'Ñ', '𝟘'] as $replacement) {
                $values[] = implode('', array_slice($chars, 0, $i)) . $replacement . implode('', array_slice($chars, $i + 2));
            }
        }
        for ($k = 0; $k < 40; $k++) {
            foreach (['0', '9', 'A', 'é', '€', '§'] as $c) {
                $values[] = str_repeat($c, $k);
            }
        }
        // Invalid UTF-8 is a PHP string too.
        $values[] = "\xff\xfe";
        foreach ($values as $value) {
            $result = LiechtensteinPassportNumber::validate($value);
            self::assertSame($result === null, LiechtensteinPassportNumber::isValid($value));
            $once = LiechtensteinPassportNumber::compact($value);
            self::assertSame($once, LiechtensteinPassportNumber::compact($once));
            self::assertSame($result, LiechtensteinPassportNumber::validate($once));
        }
    }

    public function testErrorsNameTheRuleAndNeverEchoTheInput(): void
    {
        $this->expect('§00536', ErrorKind::Characters);
        try {
            LiechtensteinPassportNumber::parse('§00536');
            self::fail('parse accepted an invalid value');
        } catch (IdentifierException $e) {
            self::assertSame(ErrorKind::Characters, $e->kind());
            self::assertSame(ErrorKind::Characters->description(), $e->getMessage());
            self::assertStringNotContainsString('§', $e->getMessage());
        }
        self::assertSame('the check digit or check letter does not match', ErrorKind::Checksum->description());
        self::assertSame(
            [ErrorKind::Characters, ErrorKind::Length, ErrorKind::Checksum, ErrorKind::Date, ErrorKind::Structure],
            ErrorKind::cases(),
        );
        foreach (ErrorKind::cases() as $kind) {
            self::assertSame($kind->name, $kind->value);
        }
    }

    // Scheme-specific cases, ported from the Rust crate's tests.

    public function testCoversWorkedCases(): void
    {
        $this->expect('R0053', ErrorKind::Length);
        $this->expect('000536', ErrorKind::Structure);
    }
}
