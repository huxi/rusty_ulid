/*
 * The MIT License (MIT)
 * Copyright (c) 2018-2026 Joern Huxhorn
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the “Software”), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */

/*
 * Copyright 2018-2026 Joern Huxhorn
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     https://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#![deny(missing_docs)]
#[cfg(feature = "alloc")]
use alloc::string::String;
use core::error::Error;
use core::fmt;

const ENCODING_DIGITS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

const INVALID_DIGIT: u8 = u8::MAX;
static DECODING_DIGITS: [u8; 256] = {
    let mut table = [INVALID_DIGIT; 256];
    let mut i = 0;
    while i < ENCODING_DIGITS.len() {
        let c = ENCODING_DIGITS[i];
        table[c as usize] = i as u8;
        table[c.to_ascii_lowercase() as usize] = i as u8;
        i += 1;
    }
    table[b'o' as usize] = 0;
    table[b'O' as usize] = 0;
    table[b'l' as usize] = 1;
    table[b'L' as usize] = 1;
    table[b'i' as usize] = 1;
    table[b'I' as usize] = 1;
    table
};

// Called only for an existing byte after an ASCII-only prefix. The suffix is
// nonempty and starts at a character boundary. Since the input is a str, the
// first byte and its continuation bytes always form a valid Unicode scalar.
// Decode just that scalar here because str::chars is not const on Rust 1.89.
#[cold]
const fn invalid_char(input: &str, i: usize) -> DecodingError {
    let (_, suffix) = input.as_bytes().split_at(i);
    let (&first, mut rest) = suffix.split_first().unwrap();
    if first.is_ascii() {
        return DecodingError::InvalidChar(first as char);
    }
    let mut code = (first & (0x7f >> first.leading_ones())) as u32;
    while let Some((&byte, tail)) = rest.split_first() {
        if byte & 0xc0 != 0x80 {
            break;
        }
        code = (code << 6) | (byte & 0x3f) as u32;
        rest = tail;
    }
    DecodingError::InvalidChar(char::from_u32(code).unwrap())
}

/// Error that can occur while decoding a [crockford Base32][crockford] string.
///
/// [crockford]: https://www.crockford.com/base32.html
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodingError {
    /// The length of the parsed string or given slice of bytes does not conform to requirements.
    InvalidLength,

    /// The parsed string contains a character that is not allowed in a
    /// [crockford Base32][crockford] string.
    ///
    /// [crockford]: https://www.crockford.com/base32.html
    InvalidChar(char),

    /// Parsing the string overflowed the result value bits.
    DataTypeOverflow,
}

impl Error for DecodingError {}

impl fmt::Display for DecodingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        match *self {
            Self::InvalidLength => write!(f, "invalid length"),
            Self::InvalidChar(c) => write!(f, "invalid character '{c}'"),
            Self::DataTypeOverflow => write!(f, "data type overflow"),
        }
    }
}

const MASK_U64: u64 = 0b11111;

/// Encodes a 128-bit value as 26 canonical Crockford Base32 ASCII bytes.
#[must_use]
pub const fn encode_crockford_u128(value: u128) -> [u8; 26] {
    encode_crockford_u64_tuple(((value >> 64) as u64, value as u64))
}

/// Encodes the high and low halves of a ULID as 26 Crockford Base32 ASCII bytes.
#[must_use]
pub const fn encode_crockford_u64_tuple((high, low): (u64, u64)) -> [u8; 26] {
    [
        ENCODING_DIGITS[(high >> 61) as usize],
        ENCODING_DIGITS[((high >> 56) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 51) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 46) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 41) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 36) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 31) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 26) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 21) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 16) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 11) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 6) & MASK_U64) as usize],
        ENCODING_DIGITS[((high >> 1) & MASK_U64) as usize],
        // Digit 14 spans the low bit of high and the top four bits of low.
        ENCODING_DIGITS[(((high & 1) << 4) | (low >> 60)) as usize],
        ENCODING_DIGITS[((low >> 55) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 50) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 45) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 40) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 35) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 30) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 25) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 20) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 15) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 10) & MASK_U64) as usize],
        ENCODING_DIGITS[((low >> 5) & MASK_U64) as usize],
        ENCODING_DIGITS[(low & MASK_U64) as usize],
    ]
}

pub(crate) fn as_str(bytes: &[u8; 26]) -> &str {
    core::str::from_utf8(bytes).expect("Crockford Base32 digits are ASCII")
}

/// Appends the [crockford Base32][crockford] representation of the `u128` to `to_append_to`.
///
/// [crockford]: https://www.crockford.com/base32.html
///
/// # Examples
///
/// ```
/// # use rusty_ulid::crockford::*;
/// let mut a_string = String::new();
/// append_crockford_u128(1, &mut a_string);
/// assert_eq!(a_string, "00000000000000000000000001");
/// ```
///
/// ```
/// # use rusty_ulid::crockford::*;
/// let mut a_string = String::new();
/// append_crockford_u128(0xFF, &mut a_string);
/// assert_eq!(a_string, "0000000000000000000000007Z");
/// ```
///
/// ```
/// # use rusty_ulid::crockford::*;
/// let mut a_string = String::new();
/// append_crockford_u128(0xFFFF_FFFF_FFFF_FFFF, &mut a_string);
/// assert_eq!(a_string, "0000000000000FZZZZZZZZZZZZ");
/// ```
///
/// ```
/// # use rusty_ulid::crockford::*;
/// let mut a_string = String::new();
/// append_crockford_u128(0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF, &mut a_string);
/// assert_eq!(a_string, "7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
/// ```
#[cfg(feature = "alloc")]
pub fn append_crockford_u128(value: u128, to_append_to: &mut String) {
    to_append_to.push_str(as_str(&encode_crockford_u128(value)));
}

/// Parses the given [crockford Base32][crockford] string into a `u128`.
///
/// [crockford]: https://www.crockford.com/base32.html
///
/// # Examples
/// ```
/// # use rusty_ulid::crockford::*;
/// const PARSED: Result<u128, DecodingError> =
///     parse_crockford_u128("0000000000000000000000007Z");
///
/// assert_eq!(Ok(0xFF), PARSED);
/// ```
///
/// When decoding, upper and lower case letters are accepted,
/// `i` and `l` will be treated as `1` and `o` will be treated as `0`.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let parsed = parse_crockford_u128("00000000000000000x1iIlLoO0")?;
///
/// assert_eq!(encode_crockford_u128(parsed), *b"00000000000000000X11111000");
/// # Ok::<(), rusty_ulid::DecodingError>(())
/// ```
///
/// # Errors
/// Parsing a string with other than 26 bytes results in `InvalidLength`.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u128("1234567890123456789012345");
///
/// assert_eq!(Err(DecodingError::InvalidLength), nope);
/// ```
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u128("123456789012345678901234567");
///
/// assert_eq!(Err(DecodingError::InvalidLength), nope);
/// ```
///
/// Parsing 26 bytes results in `DataTypeOverflow` if the `u128` would overflow.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let yeah = parse_crockford_u128("7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
///
/// assert_eq!(Ok(0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF), yeah);
///
/// let nope = parse_crockford_u128("80000000000000000000000000");
///
/// assert_eq!(Err(DecodingError::DataTypeOverflow), nope);
/// ```
///
/// Parsing a string containing an invalid character results in `InvalidChar` containing
/// the character.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u128("0000000000000000000000000U");
///
/// assert_eq!(Err(DecodingError::InvalidChar('U')), nope);
/// ```
pub const fn parse_crockford_u128(input: &str) -> Result<u128, DecodingError> {
    match parse_crockford_u64_tuple(input) {
        Ok((high, low)) => Ok(((high as u128) << 64) | low as u128),
        Err(e) => Err(e),
    }
}

/// Appends the [crockford Base32][crockford] representation of the `(u64, u64)` to `to_append_to`.
///
/// [crockford]: https://www.crockford.com/base32.html
///
/// # Examples
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let mut a_string = String::new();
/// append_crockford_u64_tuple((0, 1), &mut a_string);
///
/// assert_eq!(a_string, "00000000000000000000000001");
/// ```
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let mut a_string = String::new();
/// append_crockford_u64_tuple((0, 0xFF), &mut a_string);
///
/// assert_eq!(a_string, "0000000000000000000000007Z");
/// ```
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let mut a_string = String::new();
/// append_crockford_u64_tuple((0, 0xFFFF_FFFF_FFFF_FFFF), &mut a_string);
///
/// assert_eq!(a_string, "0000000000000FZZZZZZZZZZZZ");
/// ```
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let mut a_string = String::new();
/// append_crockford_u64_tuple((0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF), &mut a_string);
///
/// assert_eq!(a_string, "7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
/// ```
#[cfg(feature = "alloc")]
pub fn append_crockford_u64_tuple(value: (u64, u64), to_append_to: &mut String) {
    to_append_to.push_str(as_str(&encode_crockford_u64_tuple(value)));
}

/// Parses the given [crockford Base32][crockford] string into a `(u64, u64)`.
///
/// [crockford]: https://www.crockford.com/base32.html
///
/// # Examples
/// ```
/// use rusty_ulid::crockford::*;
///
/// const PARSED: Result<(u64, u64), DecodingError> =
///     parse_crockford_u64_tuple("0000000000000000000000007Z");
///
/// assert_eq!(Ok((0, 0xFF)), PARSED);
/// ```
///
/// When decoding, upper and lower case letters are accepted,
/// `i` and `l` will be treated as `1` and `o` will be treated as `0`.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let parsed = parse_crockford_u64_tuple("00000000000000000x1iIlLoO0")?;
///
/// assert_eq!(encode_crockford_u64_tuple(parsed), *b"00000000000000000X11111000");
/// # Ok::<(), rusty_ulid::DecodingError>(())
/// ```
///
/// # Errors
/// Parsing a string with other than 26 bytes results in `InvalidLength`.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u64_tuple("1234567890123456789012345");
///
/// assert_eq!(Err(DecodingError::InvalidLength), nope);
/// ```
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u64_tuple("123456789012345678901234567");
///
/// assert_eq!(Err(DecodingError::InvalidLength), nope);
/// ```
///
/// Parsing 26 bytes results in `DataTypeOverflow` if the `(u64, u64)` would overflow.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let yeah = parse_crockford_u64_tuple("7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
///
/// assert_eq!(Ok((0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF)), yeah);
///
/// let nope = parse_crockford_u64_tuple("80000000000000000000000000");
///
/// assert_eq!(Err(DecodingError::DataTypeOverflow), nope);
/// ```
///
/// Parsing a string containing an invalid character results in `InvalidChar` containing
/// the character.
///
/// ```
/// use rusty_ulid::crockford::*;
///
/// let nope = parse_crockford_u64_tuple("0000000000000000000000000U");
///
/// assert_eq!(Err(DecodingError::InvalidChar('U')), nope);
/// ```
pub const fn parse_crockford_u64_tuple(input: &str) -> Result<(u64, u64), DecodingError> {
    let bytes = input.as_bytes();
    if bytes.len() != 26 {
        return Err(DecodingError::InvalidLength);
    }

    let first = DECODING_DIGITS[bytes[0] as usize];
    if first == INVALID_DIGIT {
        return Err(invalid_char(input, 0));
    }
    // Only three bits of the first digit fit into 128 bits.
    if first > 7 {
        return Err(DecodingError::DataTypeOverflow);
    }

    let mut high = first as u64;
    let mut i = 1;
    while i < 13 {
        let digit = DECODING_DIGITS[bytes[i] as usize];
        if digit == INVALID_DIGIT {
            return Err(invalid_char(input, i));
        }
        high = (high << 5) | digit as u64;
        i += 1;
    }

    // Digit 14 straddles the two halves. Its top bit completes high.
    let digit = DECODING_DIGITS[bytes[i] as usize];
    if digit == INVALID_DIGIT {
        return Err(invalid_char(input, i));
    }
    high = (high << 1) | ((digit >> 4) as u64);
    // The remaining 12 digits shift the top bit out of low.
    let mut low = digit as u64;
    i += 1;

    while i < 26 {
        let digit = DECODING_DIGITS[bytes[i] as usize];
        if digit == INVALID_DIGIT {
            return Err(invalid_char(input, i));
        }
        low = (low << 5) | digit as u64;
        i += 1;
    }
    Ok((high, low))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_parsers_accept_aliases_and_maximum() {
        const MAX: Result<u128, DecodingError> = parse_crockford_u128("7zzzzzzzzzzzzzzzzzzzzzzzzz");
        const ALIASES: Result<(u64, u64), DecodingError> =
            parse_crockford_u64_tuple("OOOOOOOOOOOOOOOOOOOOOOOOil");
        assert_eq!(MAX, Ok(u128::MAX));
        assert_eq!(ALIASES, Ok((0, 33)));
    }

    #[test]
    fn const_parsers_preserve_error_priority() {
        const SHORT: Result<u128, DecodingError> = parse_crockford_u128("8!");
        const OVERFLOW: Result<(u64, u64), DecodingError> =
            parse_crockford_u64_tuple("8UUUUUUUUUUUUUUUUUUUUUUUUU");
        const INVALID: Result<u128, DecodingError> =
            parse_crockford_u128("0000000000000€!000000000");

        assert_eq!(SHORT, Err(DecodingError::InvalidLength));
        assert_eq!(OVERFLOW, Err(DecodingError::DataTypeOverflow));
        assert_eq!(INVALID, Err(DecodingError::InvalidChar('€')));
    }

    #[test]
    fn invalid_char_preserves_unicode_at_every_byte_offset() {
        for c in ['!', 'é', '€', '🦀', char::MAX] {
            for i in 0..=26 - c.len_utf8() {
                let mut bytes = [b'0'; 26];
                let _ = c.encode_utf8(&mut bytes[i..]);
                let input = core::str::from_utf8(&bytes).unwrap();
                let error = DecodingError::InvalidChar(c);
                assert_eq!(parse_crockford_u64_tuple(input), Err(error));
                assert_eq!(parse_crockford_u128(input), Err(error));
            }
        }
    }

    #[test]
    fn append_crockford_u128_test_cases() {
        single_append_crockford_u128(0, "00000000000000000000000000");
        single_append_crockford_u128(1, "00000000000000000000000001");
        single_append_crockford_u128(2, "00000000000000000000000002");
        single_append_crockford_u128(3, "00000000000000000000000003");
        single_append_crockford_u128(4, "00000000000000000000000004");
        single_append_crockford_u128(5, "00000000000000000000000005");
        single_append_crockford_u128(6, "00000000000000000000000006");
        single_append_crockford_u128(7, "00000000000000000000000007");
        single_append_crockford_u128(8, "00000000000000000000000008");
        single_append_crockford_u128(9, "00000000000000000000000009");
        single_append_crockford_u128(10, "0000000000000000000000000A");
        single_append_crockford_u128(11, "0000000000000000000000000B");
        single_append_crockford_u128(12, "0000000000000000000000000C");
        single_append_crockford_u128(13, "0000000000000000000000000D");
        single_append_crockford_u128(14, "0000000000000000000000000E");
        single_append_crockford_u128(15, "0000000000000000000000000F");
        single_append_crockford_u128(16, "0000000000000000000000000G");
        single_append_crockford_u128(17, "0000000000000000000000000H");
        single_append_crockford_u128(18, "0000000000000000000000000J");
        single_append_crockford_u128(19, "0000000000000000000000000K");
        single_append_crockford_u128(20, "0000000000000000000000000M");
        single_append_crockford_u128(21, "0000000000000000000000000N");
        single_append_crockford_u128(22, "0000000000000000000000000P");
        single_append_crockford_u128(23, "0000000000000000000000000Q");
        single_append_crockford_u128(24, "0000000000000000000000000R");
        single_append_crockford_u128(25, "0000000000000000000000000S");
        single_append_crockford_u128(26, "0000000000000000000000000T");
        single_append_crockford_u128(27, "0000000000000000000000000V");
        single_append_crockford_u128(28, "0000000000000000000000000W");
        single_append_crockford_u128(29, "0000000000000000000000000X");
        single_append_crockford_u128(30, "0000000000000000000000000Y");
        single_append_crockford_u128(31, "0000000000000000000000000Z");
        single_append_crockford_u128(32, "00000000000000000000000010");
        single_append_crockford_u128(194, "00000000000000000000000062");
        single_append_crockford_u128(45_678, "00000000000000000000001CKE");
        single_append_crockford_u128(393_619, "0000000000000000000000C0CK");
        single_append_crockford_u128(398_373, "0000000000000000000000C515");
        single_append_crockford_u128(421_562, "0000000000000000000000CVNT");
        single_append_crockford_u128(456_789, "0000000000000000000000DY2N");
        single_append_crockford_u128(519_571, "0000000000000000000000FVCK");
        single_append_crockford_u128(3_838_385_658_376_483, "0000000000000003D2ZQ6TVC93");
        single_append_crockford_u128(0x1F, "0000000000000000000000000Z");
        single_append_crockford_u128(0x1F << 5, "000000000000000000000000Z0");
        single_append_crockford_u128(0x1F << 10, "00000000000000000000000Z00");
        single_append_crockford_u128(0x1F << 15, "0000000000000000000000Z000");
        single_append_crockford_u128(0x1F << 55, "00000000000000Z00000000000");
        single_append_crockford_u128(0x1F << 60, "0000000000000Z000000000000");
        single_append_crockford_u128(0x1F << 120, "0Z000000000000000000000000");
        single_append_crockford_u128(0x1F << 125, "70000000000000000000000000");
        single_append_crockford_u128(0xFFFF_FFFF_FFFF_FFFF, "0000000000000FZZZZZZZZZZZZ");
        single_append_crockford_u128(
            0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF,
            "7ZZZZZZZZZZZZZZZZZZZZZZZZZ",
        );
    }

    #[test]
    fn parse_crockford_u128_test_cases() {
        single_parse_crockford_u128("00000000000000000000000000", Ok(0));
        single_parse_crockford_u128("00000000000000000000000001", Ok(1));
        single_parse_crockford_u128("00000000000000000000000002", Ok(2));
        single_parse_crockford_u128("00000000000000000000000003", Ok(3));
        single_parse_crockford_u128("00000000000000000000000004", Ok(4));
        single_parse_crockford_u128("00000000000000000000000005", Ok(5));
        single_parse_crockford_u128("00000000000000000000000006", Ok(6));
        single_parse_crockford_u128("00000000000000000000000007", Ok(7));
        single_parse_crockford_u128("00000000000000000000000008", Ok(8));
        single_parse_crockford_u128("00000000000000000000000009", Ok(9));

        single_parse_crockford_u128("0000000000000000000000000A", Ok(10));
        single_parse_crockford_u128("0000000000000000000000000B", Ok(11));
        single_parse_crockford_u128("0000000000000000000000000C", Ok(12));
        single_parse_crockford_u128("0000000000000000000000000D", Ok(13));
        single_parse_crockford_u128("0000000000000000000000000E", Ok(14));
        single_parse_crockford_u128("0000000000000000000000000F", Ok(15));
        single_parse_crockford_u128("0000000000000000000000000G", Ok(16));
        single_parse_crockford_u128("0000000000000000000000000H", Ok(17));
        single_parse_crockford_u128("0000000000000000000000000J", Ok(18));
        single_parse_crockford_u128("0000000000000000000000000K", Ok(19));
        single_parse_crockford_u128("0000000000000000000000000M", Ok(20));
        single_parse_crockford_u128("0000000000000000000000000N", Ok(21));
        single_parse_crockford_u128("0000000000000000000000000P", Ok(22));
        single_parse_crockford_u128("0000000000000000000000000Q", Ok(23));
        single_parse_crockford_u128("0000000000000000000000000R", Ok(24));
        single_parse_crockford_u128("0000000000000000000000000S", Ok(25));
        single_parse_crockford_u128("0000000000000000000000000T", Ok(26));
        single_parse_crockford_u128("0000000000000000000000000V", Ok(27));
        single_parse_crockford_u128("0000000000000000000000000W", Ok(28));
        single_parse_crockford_u128("0000000000000000000000000X", Ok(29));
        single_parse_crockford_u128("0000000000000000000000000Y", Ok(30));
        single_parse_crockford_u128("0000000000000000000000000Z", Ok(31));

        single_parse_crockford_u128("0000000000000000000000000a", Ok(10));
        single_parse_crockford_u128("0000000000000000000000000b", Ok(11));
        single_parse_crockford_u128("0000000000000000000000000c", Ok(12));
        single_parse_crockford_u128("0000000000000000000000000d", Ok(13));
        single_parse_crockford_u128("0000000000000000000000000e", Ok(14));
        single_parse_crockford_u128("0000000000000000000000000f", Ok(15));
        single_parse_crockford_u128("0000000000000000000000000g", Ok(16));
        single_parse_crockford_u128("0000000000000000000000000h", Ok(17));
        single_parse_crockford_u128("0000000000000000000000000j", Ok(18));
        single_parse_crockford_u128("0000000000000000000000000k", Ok(19));
        single_parse_crockford_u128("0000000000000000000000000m", Ok(20));
        single_parse_crockford_u128("0000000000000000000000000n", Ok(21));
        single_parse_crockford_u128("0000000000000000000000000p", Ok(22));
        single_parse_crockford_u128("0000000000000000000000000q", Ok(23));
        single_parse_crockford_u128("0000000000000000000000000r", Ok(24));
        single_parse_crockford_u128("0000000000000000000000000s", Ok(25));
        single_parse_crockford_u128("0000000000000000000000000t", Ok(26));
        single_parse_crockford_u128("0000000000000000000000000v", Ok(27));
        single_parse_crockford_u128("0000000000000000000000000w", Ok(28));
        single_parse_crockford_u128("0000000000000000000000000x", Ok(29));
        single_parse_crockford_u128("0000000000000000000000000y", Ok(30));
        single_parse_crockford_u128("0000000000000000000000000z", Ok(31));

        single_parse_crockford_u128("00000000000000000000000010", Ok(32));

        // special characters
        single_parse_crockford_u128("0000000000000000000000000o", Ok(0));
        single_parse_crockford_u128("0000000000000000000000000O", Ok(0));
        single_parse_crockford_u128("0000000000000000000000000i", Ok(1));
        single_parse_crockford_u128("0000000000000000000000000I", Ok(1));
        single_parse_crockford_u128("0000000000000000000000000l", Ok(1));
        single_parse_crockford_u128("0000000000000000000000000L", Ok(1));

        single_parse_crockford_u128("00000000000000ZZZZZZZZZZZZ", Ok(0xFFF_FFFF_FFFF_FFFF));
        single_parse_crockford_u128("0000000000000FZZZZZZZZZZZZ", Ok(0xFFFF_FFFF_FFFF_FFFF));
        single_parse_crockford_u128("0000000000000G000000000000", Ok(0x1_0000_0000_0000_0000));

        single_parse_crockford_u128(
            "80000000000000000000000000",
            Err(DecodingError::DataTypeOverflow),
        );

        single_parse_crockford_u128(
            "0000000000000000000000000U",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "012345678🦀0123456789012",
            Err(DecodingError::InvalidChar('🦀')),
        );
        single_parse_crockford_u128(
            "1234567890123456789012345",
            Err(DecodingError::InvalidLength),
        );
        single_parse_crockford_u128(
            "123456789012345678901234567",
            Err(DecodingError::InvalidLength),
        );

        single_parse_crockford_u128(
            "7ZZZZZZZZZZZZZZZZZZZZZZZZZ",
            Ok(0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF),
        );
        single_parse_crockford_u128(
            "0H48SM8NB6EY49KANVSKEYXW0F",
            Ok(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F),
        );
        single_parse_crockford_u128(
            "7G1ZQDVK5VNACRGXV6AN2368GH",
            Ok(0xF00F_EEDD_CCBB_AA99_8877_6655_4433_2211),
        );
    }

    #[test]
    fn append_crockford_u64_tuple_test_cases() {
        single_append_crockford_u64_tuple(
            (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F),
            "0H48SM8NB6EY49KANVSKEYXW0F",
        );
        single_append_crockford_u64_tuple(
            (0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF),
            "7ZZZZZZZZZZZZZZZZZZZZZZZZZ",
        );

        single_append_crockford_u64_tuple((0, 0), "00000000000000000000000000");
    }

    #[test]
    fn parse_crockford_u64_tuple_test_cases() {
        single_parse_crockford_u64_tuple("00000000000000000000000000", Ok((0, 0)));
        single_parse_crockford_u64_tuple("00000000000000000000000001", Ok((0, 1)));
        single_parse_crockford_u64_tuple("00000000000000000000000002", Ok((0, 2)));
        single_parse_crockford_u64_tuple("00000000000000000000000003", Ok((0, 3)));
        single_parse_crockford_u64_tuple("00000000000000000000000004", Ok((0, 4)));
        single_parse_crockford_u64_tuple("00000000000000000000000005", Ok((0, 5)));
        single_parse_crockford_u64_tuple("00000000000000000000000006", Ok((0, 6)));
        single_parse_crockford_u64_tuple("00000000000000000000000007", Ok((0, 7)));
        single_parse_crockford_u64_tuple("00000000000000000000000008", Ok((0, 8)));
        single_parse_crockford_u64_tuple("00000000000000000000000009", Ok((0, 9)));

        single_parse_crockford_u64_tuple("0000000000000000000000000A", Ok((0, 10)));
        single_parse_crockford_u64_tuple("0000000000000000000000000B", Ok((0, 11)));
        single_parse_crockford_u64_tuple("0000000000000000000000000C", Ok((0, 12)));
        single_parse_crockford_u64_tuple("0000000000000000000000000D", Ok((0, 13)));
        single_parse_crockford_u64_tuple("0000000000000000000000000E", Ok((0, 14)));
        single_parse_crockford_u64_tuple("0000000000000000000000000F", Ok((0, 15)));
        single_parse_crockford_u64_tuple("0000000000000000000000000G", Ok((0, 16)));
        single_parse_crockford_u64_tuple("0000000000000000000000000H", Ok((0, 17)));
        single_parse_crockford_u64_tuple("0000000000000000000000000J", Ok((0, 18)));
        single_parse_crockford_u64_tuple("0000000000000000000000000K", Ok((0, 19)));
        single_parse_crockford_u64_tuple("0000000000000000000000000M", Ok((0, 20)));
        single_parse_crockford_u64_tuple("0000000000000000000000000N", Ok((0, 21)));
        single_parse_crockford_u64_tuple("0000000000000000000000000P", Ok((0, 22)));
        single_parse_crockford_u64_tuple("0000000000000000000000000Q", Ok((0, 23)));
        single_parse_crockford_u64_tuple("0000000000000000000000000R", Ok((0, 24)));
        single_parse_crockford_u64_tuple("0000000000000000000000000S", Ok((0, 25)));
        single_parse_crockford_u64_tuple("0000000000000000000000000T", Ok((0, 26)));
        single_parse_crockford_u64_tuple("0000000000000000000000000V", Ok((0, 27)));
        single_parse_crockford_u64_tuple("0000000000000000000000000W", Ok((0, 28)));
        single_parse_crockford_u64_tuple("0000000000000000000000000X", Ok((0, 29)));
        single_parse_crockford_u64_tuple("0000000000000000000000000Y", Ok((0, 30)));
        single_parse_crockford_u64_tuple("0000000000000000000000000Z", Ok((0, 31)));

        single_parse_crockford_u64_tuple("0000000000000000000000000a", Ok((0, 10)));
        single_parse_crockford_u64_tuple("0000000000000000000000000b", Ok((0, 11)));
        single_parse_crockford_u64_tuple("0000000000000000000000000c", Ok((0, 12)));
        single_parse_crockford_u64_tuple("0000000000000000000000000d", Ok((0, 13)));
        single_parse_crockford_u64_tuple("0000000000000000000000000e", Ok((0, 14)));
        single_parse_crockford_u64_tuple("0000000000000000000000000f", Ok((0, 15)));
        single_parse_crockford_u64_tuple("0000000000000000000000000g", Ok((0, 16)));
        single_parse_crockford_u64_tuple("0000000000000000000000000h", Ok((0, 17)));
        single_parse_crockford_u64_tuple("0000000000000000000000000j", Ok((0, 18)));
        single_parse_crockford_u64_tuple("0000000000000000000000000k", Ok((0, 19)));
        single_parse_crockford_u64_tuple("0000000000000000000000000m", Ok((0, 20)));
        single_parse_crockford_u64_tuple("0000000000000000000000000n", Ok((0, 21)));
        single_parse_crockford_u64_tuple("0000000000000000000000000p", Ok((0, 22)));
        single_parse_crockford_u64_tuple("0000000000000000000000000q", Ok((0, 23)));
        single_parse_crockford_u64_tuple("0000000000000000000000000r", Ok((0, 24)));
        single_parse_crockford_u64_tuple("0000000000000000000000000s", Ok((0, 25)));
        single_parse_crockford_u64_tuple("0000000000000000000000000t", Ok((0, 26)));
        single_parse_crockford_u64_tuple("0000000000000000000000000v", Ok((0, 27)));
        single_parse_crockford_u64_tuple("0000000000000000000000000w", Ok((0, 28)));
        single_parse_crockford_u64_tuple("0000000000000000000000000x", Ok((0, 29)));
        single_parse_crockford_u64_tuple("0000000000000000000000000y", Ok((0, 30)));
        single_parse_crockford_u64_tuple("0000000000000000000000000z", Ok((0, 31)));

        single_parse_crockford_u64_tuple("00000000000000000000000010", Ok((0, 32)));

        // special characters
        single_parse_crockford_u64_tuple("0000000000000000000000000o", Ok((0, 0)));
        single_parse_crockford_u64_tuple("0000000000000000000000000O", Ok((0, 0)));
        single_parse_crockford_u64_tuple("0000000000000000000000000i", Ok((0, 1)));
        single_parse_crockford_u64_tuple("0000000000000000000000000I", Ok((0, 1)));
        single_parse_crockford_u64_tuple("0000000000000000000000000l", Ok((0, 1)));
        single_parse_crockford_u64_tuple("0000000000000000000000000L", Ok((0, 1)));

        single_parse_crockford_u64_tuple(
            "00000000000000ZZZZZZZZZZZZ",
            Ok((0, 0xFFF_FFFF_FFFF_FFFF)),
        );
        single_parse_crockford_u64_tuple(
            "0000000000000FZZZZZZZZZZZZ",
            Ok((0, 0xFFFF_FFFF_FFFF_FFFF)),
        );
        single_parse_crockford_u64_tuple("0000000000000G000000000000", Ok((1, 0)));

        single_parse_crockford_u64_tuple(
            "80000000000000000000000000",
            Err(DecodingError::DataTypeOverflow),
        );

        single_parse_crockford_u64_tuple(
            "0000000000000000000000000U",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "012345678🦀0123456789012",
            Err(DecodingError::InvalidChar('🦀')),
        );

        single_parse_crockford_u64_tuple(
            "1234567890123456789012345",
            Err(DecodingError::InvalidLength),
        );
        single_parse_crockford_u64_tuple(
            "123456789012345678901234567",
            Err(DecodingError::InvalidLength),
        );
        single_parse_crockford_u64_tuple(
            "7ZZZZZZZZZZZZZZZZZZZZZZZZZ",
            Ok((0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF)),
        );
        single_parse_crockford_u64_tuple(
            "0H48SM8NB6EY49KANVSKEYXW0F",
            Ok((0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F)),
        );
        single_parse_crockford_u64_tuple(
            "7G1ZQDVK5VNACRGXV6AN2368GH",
            Ok((0xF00F_EEDD_CCBB_AA99, 0x8877_6655_4433_2211)),
        );
    }

    #[test]
    fn parse_crockford_u64_tuple_region_coverage() {
        single_parse_crockford_u64_tuple(
            "0000000000000000000000000U",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000000000000000000U0",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000000000000000000U00",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000000000000000000U000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000000000000000U0000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000000000000000U00000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000000000000000U000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000000000000U0000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000000000000U00000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000000000000U000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000000000U0000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000000000U00000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000000000U000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000000U0000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000000U00000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000000U000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000000U0000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000000U00000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000000U000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000000U0000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00000U00000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0000U000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "000U0000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "00U00000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "0U000000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u64_tuple(
            "U0000000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
    }

    #[test]
    fn parse_crockford_u128_region_coverage() {
        single_parse_crockford_u128(
            "0000000000000000000000000U",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000000000000000000U0",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000000000000000000U00",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000000000000000000U000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000000000000000U0000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000000000000000U00000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000000000000000U000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000000000000U0000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000000000000U00000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000000000000U000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000000000U0000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000000000U00000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000000000U000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000000U0000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000000U00000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000000U000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000000U0000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000000U00000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000000U000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000000U0000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00000U00000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0000U000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "000U0000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "00U00000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "0U000000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
        single_parse_crockford_u128(
            "U0000000000000000000000000",
            Err(DecodingError::InvalidChar('U')),
        );
    }

    #[test]
    fn reject_non_ascii_trailing_char_that_truncates_to_zero_digit() {
        let input = "0000000000000000000000\u{10030}";
        let error = DecodingError::InvalidChar('\u{10030}');
        assert_eq!(input.len(), 26);
        assert_eq!(parse_crockford_u128(input), Err(error));
        assert_eq!(parse_crockford_u64_tuple(input), Err(error));
    }

    #[test]
    fn reject_non_ascii_leading_char_that_truncates_to_eight_digit() {
        let input = "\u{10038}0000000000000000000000";
        let error = DecodingError::InvalidChar('\u{10038}');
        assert_eq!(input.len(), 26);
        assert_eq!(parse_crockford_u128(input), Err(error));
        assert_eq!(parse_crockford_u64_tuple(input), Err(error));
    }

    #[test]
    fn decoding_error_display_trait() {
        single_decoding_error_display_trait(DecodingError::InvalidLength, "invalid length");
        single_decoding_error_display_trait(
            DecodingError::InvalidChar('U'),
            "invalid character 'U'",
        );
        single_decoding_error_display_trait(DecodingError::DataTypeOverflow, "data type overflow");
    }

    #[test]
    fn decoding_error_sources() {
        assert!(DecodingError::InvalidLength.source().is_none());
        assert!(DecodingError::InvalidChar('a').source().is_none());
        assert!(DecodingError::DataTypeOverflow.source().is_none());
    }

    fn single_append_crockford_u128(value: u128, expected_result: &str) {
        assert_eq!(expected_result.as_bytes(), encode_crockford_u128(value));
        #[cfg(feature = "alloc")]
        {
            let mut text = String::from("id=");
            append_crockford_u128(value, &mut text);
            assert_eq!(text.strip_prefix("id="), Some(expected_result));
        }
    }

    fn single_parse_crockford_u128(value: &str, expected_result: Result<u128, DecodingError>) {
        let result = parse_crockford_u128(value);
        assert_eq!(result, expected_result);
    }

    fn single_append_crockford_u64_tuple(value: (u64, u64), expected_result: &str) {
        assert_eq!(
            expected_result.as_bytes(),
            encode_crockford_u64_tuple(value)
        );
        #[cfg(feature = "alloc")]
        {
            let mut text = String::from("id=");
            append_crockford_u64_tuple(value, &mut text);
            assert_eq!(text.strip_prefix("id="), Some(expected_result));
        }
    }

    fn single_parse_crockford_u64_tuple(
        value: &str,
        expected_result: Result<(u64, u64), DecodingError>,
    ) {
        let result = parse_crockford_u64_tuple(value);
        assert_eq!(result, expected_result);
    }

    fn single_decoding_error_display_trait(error: DecodingError, expected_result: &str) {
        let result = std::format!("{error}");
        assert_eq!(result, expected_result)
    }
}
