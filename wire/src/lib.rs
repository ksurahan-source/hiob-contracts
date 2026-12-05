//! The Factory wire digest over JSON values. Its UTF-8 bytes match the SDK's
//! sorted, compact JSON with unescaped Unicode and CPython numeric spelling.
use serde_json::{Number, Value};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fmt::{self, Write},
};

/// A JSON exponent produced a non-finite binary64 value.
#[derive(Debug, Eq, PartialEq)]
pub struct NonFiniteNumber;

impl fmt::Display for NonFiniteNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("non-finite floating-point value in canonical JSON")
    }
}
impl Error for NonFiniteNumber {}

/// Serialize a parsed JSON value using the canonical Factory signing rules.
pub fn canonical_json(value: &Value) -> Result<String, NonFiniteNumber> {
    let mut output = String::new();
    append(value, &mut output)?;
    Ok(output)
}

/// Return the prefixed SHA-256 of the canonical UTF-8 JSON representation.
pub fn sha256_digest(value: &Value) -> Result<String, NonFiniteNumber> {
    Ok(format!(
        "sha256:{:x}",
        Sha256::digest(canonical_json(value)?.as_bytes())
    ))
}

fn append(value: &Value, output: &mut String) -> Result<(), NonFiniteNumber> {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(b) => output.push_str(if *b { "true" } else { "false" }),
        Value::String(s) => quoted(s, output),
        Value::Number(n) => number(n, output)?,
        Value::Array(items) => {
            output.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    output.push(',');
                }
                append(item, output)?;
            }
            output.push(']');
        }
        Value::Object(object) => {
            output.push('{');
            let mut entries = object.iter().collect::<Vec<_>>();
            entries.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
            for (i, (key, item)) in entries.into_iter().enumerate() {
                if i > 0 {
                    output.push(',');
                }
                quoted(key, output);
                output.push(':');
                append(item, output)?;
            }
            output.push('}');
        }
    }
    Ok(())
}

fn quoted(text: &str, output: &mut String) {
    // Serialization of a valid Rust string to a JSON string is infallible.
    output.push_str(&serde_json::to_string(text).expect("Rust strings are valid JSON strings"));
}

fn number(n: &Number, output: &mut String) -> Result<(), NonFiniteNumber> {
    let token = n.as_str();
    if !token.contains(['.', 'e', 'E']) {
        output.push_str(if token == "-0" { "0" } else { token });
        return Ok(());
    }
    let v = token.parse::<f64>().map_err(|_| NonFiniteNumber)?;
    if !v.is_finite() {
        return Err(NonFiniteNumber);
    }
    if v.is_sign_negative() {
        output.push('-');
    }
    if v == 0.0 {
        output.push_str("0.0");
        return Ok(());
    }
    let mut buf = ryu::Buffer::new();
    let shortest = buf.format_finite(v.abs());
    let (mantissa, exp) = shortest.split_once('e').map_or((shortest, 0), |(m, e)| {
        (m, e.parse::<i32>().expect("Ryu emits an integer exponent"))
    });
    let point = mantissa.find('.').unwrap_or(mantissa.len()) as i32;
    let raw = mantissa.replace('.', "");
    let significant = raw.trim_start_matches('0');
    let exponent = exp + point - (raw.len() - significant.len()) as i32 - 1;
    let digits = significant.trim_end_matches('0');
    if !(-4..16).contains(&exponent) {
        output.push_str(&digits[..1]);
        if digits.len() > 1 {
            output.push('.');
            output.push_str(&digits[1..]);
        }
        write!(output, "e{exponent:+03}").expect("writing to String is infallible");
    } else if exponent < 0 {
        output.push_str("0.");
        for _ in 0..(-exponent - 1) {
            output.push('0');
        }
        output.push_str(digits);
    } else {
        let split = exponent as usize + 1;
        if split < digits.len() {
            output.push_str(&digits[..split]);
            output.push('.');
            output.push_str(&digits[split..]);
        } else {
            output.push_str(digits);
            for _ in digits.len()..split {
                output.push('0');
            }
            output.push_str(".0");
        }
    }
    Ok(())
}
