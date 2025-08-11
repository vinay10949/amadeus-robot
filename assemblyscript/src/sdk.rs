use std::str;
use std::string::String;
use std::vec::Vec;

/// Converts a byte slice into an uppercase hexadecimal string.
pub fn to_hex_string(bytes: &[u8]) -> String {
    const HEX_CHARS: &[u8] = b"0123456789ABCDEF";
    let mut hex = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        hex.push(HEX_CHARS[(byte >> 4) as usize] as char);
        hex.push(HEX_CHARS[(byte & 0xF) as usize] as char);
    }
    hex
}

// Base58 encoding/decoding
const MAP: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn b58<T: AsRef<[u8]>>(term: T) -> String {
    to_b58(term.as_ref())
}

/// Encodes a byte slice into a Base58 string.
fn to_b58(input: &[u8]) -> String {
    let mut digits = Vec::new();
    let mut s = String::new();

    for &byte in input {
        let mut carry = byte as u32;
        let mut j = 0;

        if byte == 0 && s.is_empty() && !digits.is_empty() {
            s.push('1');
        }

        while j < digits.len() || carry != 0 {
            let n = if j < digits.len() {
                digits[j] * 256 + carry
            } else {
                carry
            };
            carry = n / 58;
            if j < digits.len() {
                digits[j] = n % 58;
            } else {
                digits.push(n % 58);
            }
            j += 1;
        }
    }

    for &digit in digits.iter().rev() {
        s.push(MAP.chars().nth(digit as usize).unwrap());
    }

    s
}

pub fn b58_dec(term: &str) -> Option<Vec<u8>> {
    from_b58(term)
}

fn from_b58(input: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut digits = Vec::new();

    for c in input.chars() {
        let val = match MAP.find(c) {
            Some(idx) => idx as u32,
            None => return None,
        };

        if val == 0 && bytes.is_empty() && !digits.is_empty() {
            bytes.push(0);
        }

        let mut carry = val;
        let mut j = 0;

        while j < digits.len() || carry != 0 {
            let n = if j < digits.len() {
                digits[j] * 58 + carry
            } else {
                carry
            };
            carry = n >> 8;
            if j < digits.len() {
                digits[j] = n & 0xFF;
            } else {
                digits.push(n & 0xFF);
            }
            j += 1;
        }
    }

    for &digit in digits.iter().rev() {
        bytes.push(digit as u8);
    }

    Some(bytes)
}

// Utility functions
pub fn b(input: &str) -> Vec<u8> {
    input.as_bytes().to_vec()
}

pub fn concat(chunks: &[&[u8]]) -> Vec<u8> {
    let total_len: usize = chunks.iter().map(|c| c.len()).sum();
    let mut result = Vec::with_capacity(total_len);
    for chunk in chunks {
        result.extend_from_slice(chunk);
    }
    result
}

pub(crate) unsafe fn memory_read_bytes(ptr: *const u8) -> Vec<u8> {
    unsafe {
        let len_ptr = ptr as *const u32;
        let len = *len_ptr as usize;
        let data_ptr = ptr.add(4);
        std::slice::from_raw_parts(data_ptr, len).to_vec()
    }
}

pub(crate) unsafe fn memory_read_string(ptr: *const u8) -> String {
    unsafe {
        let len_ptr = ptr as *const u32;
        let len = *len_ptr as usize;
        let data_ptr = ptr.add(4);
        let bytes = std::slice::from_raw_parts(data_ptr, len);
        String::from_utf8_unchecked(bytes.to_vec())
    }
}

// Assuming these are provided by the host environment
unsafe extern "C" {
    fn import_kv_get(ptr: *const u8, len: usize) -> *mut u8;
}

pub unsafe fn __kv_get<T>(ptr: *const u8, len: usize) -> T
where
    T: FromKvValue,
{
    unsafe {
        let term_ptr = import_kv_get(ptr, len);

        // Read the size (first 4 bytes)
        let size = {
            let size_slice = std::slice::from_raw_parts(term_ptr, 4);
            i32::from_le_bytes([size_slice[0], size_slice[1], size_slice[2], size_slice[3]])
                as usize
        };

        let data_ptr = term_ptr.add(4);

        T::from_kv_value(data_ptr, size)
    }
}

pub fn kv_get<T>(key: &str) -> T
where
    T: FromKvValue,
{
    unsafe { __kv_get(key.as_ptr(), key.len()) }
}

pub fn kv_get_bytes<T>(key: &[u8]) -> T
where
    T: FromKvValue,
{
    println!("{}", key.as_ptr() as usize);
    unsafe { __kv_get(key.as_ptr(), key.len()) }
}

// Trait to handle different return types
pub trait FromKvValue {
    fn from_kv_value(ptr: *const u8, size: usize) -> Self;
}

impl FromKvValue for i32 {
    fn from_kv_value(ptr: *const u8, size: usize) -> Self {
        let slice = unsafe { std::slice::from_raw_parts(ptr, size) };
        let s = str::from_utf8(slice).expect("Invalid UTF-8");
        s.parse().expect("Failed to parse i32")
    }
}

impl FromKvValue for i64 {
    fn from_kv_value(ptr: *const u8, size: usize) -> Self {
        let slice = unsafe { std::slice::from_raw_parts(ptr, size) };
        let s = str::from_utf8(slice).expect("Invalid UTF-8");
        s.parse().expect("Failed to parse i64")
    }
}

impl FromKvValue for String {
    fn from_kv_value(ptr: *const u8, size: usize) -> Self {
        let slice = unsafe { std::slice::from_raw_parts(ptr, size) };
        String::from_utf8(slice.to_vec()).expect("Invalid UTF-8")
    }
}

impl FromKvValue for Vec<u8> {
    fn from_kv_value(ptr: *const u8, size: usize) -> Self {
        let slice = unsafe { std::slice::from_raw_parts(ptr, size) };
        slice.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex::decode;

    #[test]
    fn test_bytes_hex_encoding() {
        let data = decode("2B105E8D64A6207975573668A88D8352").unwrap();
        let hex = to_hex_string(&data);
        assert_eq!(hex, "2B105E8D64A6207975573668A88D8352");
    }

    #[test]
    fn test_base58_encoding() {
        let data = b"hello";
        let encoded = b58(data);
        assert_eq!(encoded, "Cn8eVZg");
    }

    #[test]
    fn test_base58_decoding() {
        let encoded = "Cn8eVZg";
        let decoded = b58_dec(encoded).unwrap();
        assert_eq!(decoded, b"hello");
    }

    #[test]
    fn test_base58_roundtrip() {
        let original = b"test data 123";
        let encoded = b58(original);
        let decoded = b58_dec(&encoded).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_invalid_base58() {
        let invalid = "0OIl";
        let result = b58_dec(invalid);
        assert!(result.is_none());
    }
}
