//! Moving values between JavaScript and Rust, and errors.

use js_sys::{JSON, RangeError, Reflect, TypeError, Uint8Array};
use resource_timeline::{ActivityId, Error};
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::data::Int;
use crate::data::timeline::write_budget;

/// Turns a panic, which is a bug in the library, into a JavaScript exception with the
/// message instead of a bare `unreachable`.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|info| {
        wasm_bindgen::throw_str(&format!("bug in resource-timeline: {info}"))
    }));
}

/// The error for a value that has the right form but does not fit.
#[must_use]
pub fn range_error(message: &str) -> JsValue {
    RangeError::new(message).into()
}

/// The error for a value of the wrong form.
#[must_use]
pub fn type_error(message: &str) -> JsValue {
    TypeError::new(message).into()
}

/// The `code` of `error` in JavaScript: the name of the variant in camel case.
#[must_use]
pub fn code(error: Error) -> String {
    let debug = format!("{error:?}");
    let name = debug
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();

    name[..1].to_ascii_lowercase() + &name[1..]
}

/// A `RangeError` for an error of the crate, with its [`code`].
#[must_use]
pub fn crate_error(error: Error) -> JsValue {
    with_code(&error.to_string(), error)
}

/// A `RangeError` with `message` and the code of `error`.
fn with_code(message: &str, error: Error) -> JsValue {
    let value = range_error(message);
    // Setting a property of a new object cannot fail.
    let _ = Reflect::set(&value, &"code".into(), &code(error).into());

    value
}

/// Reads `value` as a `T`. `name` is the argument's name for the error message.
///
/// # Errors
///
/// Returns a `TypeError` if `value` is not what `T` expects.
pub fn read<T: DeserializeOwned>(name: &str, value: &JsValue) -> Result<T, JsValue> {
    // `undefined` and functions have no JSON form; `null` gives a fitting error message.
    let text = JSON::stringify(value)?.as_string();

    serde_json::from_str(text.as_deref().unwrap_or("null"))
        .map_err(|error| type_error(&format!("invalid {name}: {error}")))
}

/// Reads an options object; `undefined` means the defaults.
///
/// # Errors
///
/// Returns a `TypeError` if `value` is not what `T` expects.
pub fn read_options<T: DeserializeOwned + Default>(value: &JsValue) -> Result<T, JsValue> {
    if value.is_undefined() {
        Ok(T::default())
    } else {
        read("options", value)
    }
}

/// Reads a whole number.
///
/// # Errors
///
/// Returns a `TypeError` if `value` is not a safe integer.
pub fn read_int(name: &str, value: &JsValue) -> Result<i64, JsValue> {
    read::<Int>(name, value).map(|int| int.0)
}

/// Reads the id of an activity.
///
/// # Errors
///
/// Returns a `TypeError` if `value` is not a whole number that fits `u32`.
pub fn read_activity(value: &JsValue) -> Result<ActivityId, JsValue> {
    read("activity", value).map(ActivityId)
}

/// Reads a `Uint8Array`.
///
/// # Errors
///
/// Returns a `TypeError` for anything else.
pub fn read_bytes(value: &JsValue) -> Result<Vec<u8>, JsValue> {
    value
        .dyn_ref::<Uint8Array>()
        .map(Uint8Array::to_vec)
        .ok_or_else(|| type_error("bytes must be a Uint8Array"))
}

/// Writes `value` as a plain JavaScript value.
///
/// # Errors
///
/// Returns an error with the code `overflow` if `value` has a number that JavaScript cannot
/// represent exactly.
pub fn write(value: &impl Serialize) -> Result<JsValue, JsValue> {
    let text = serde_json::to_string(value)
        .map_err(|error| with_code(&error.to_string(), Error::Overflow))?;

    JSON::parse(&text)
}

/// Writes a list, each item converted to its form `J`.
///
/// # Errors
///
/// As for [`write`].
pub fn write_list<T, J: From<T> + Serialize>(
    items: impl IntoIterator<Item = T>,
) -> Result<JsValue, JsValue> {
    write(&items.into_iter().map(J::from).collect::<Vec<_>>())
}

/// Writes a byte encoding that needs `len` bytes.
///
/// # Errors
///
/// Returns the error of `encode`.
pub fn write_bytes(
    len: usize,
    encode: impl FnOnce(&mut [u8]) -> Result<usize, Error>,
) -> Result<Vec<u8>, JsValue> {
    let mut bytes = vec![0; len];
    encode(&mut bytes).map_err(crate_error)?;

    Ok(bytes)
}

/// The impact budget of a timeline for JavaScript: `Infinity` if there is none.
#[must_use]
pub fn budget(limit: usize) -> f64 {
    write_budget(limit).map_or(f64::INFINITY, f64::from)
}
