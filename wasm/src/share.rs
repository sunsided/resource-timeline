//! The functions `splitShares` and `crc32`.

use wasm_bindgen::prelude::*;

use crate::bridge::{crate_error, read, read_bytes, read_int, write_list};
use crate::data::Int;

/// See [`resource_timeline::share::split`].
///
/// # Errors
///
/// Returns an error for a negative amount or if the needs exceed the pool.
#[wasm_bindgen(js_name = splitShares)]
pub fn split_shares(pool: &JsValue, needs: &JsValue, margin: &JsValue) -> Result<JsValue, JsValue> {
    let margin = if margin.is_undefined() {
        0
    } else {
        read_int("margin", margin)?
    };
    let needs: Vec<i64> = read::<Vec<Int>>("needs", needs)?
        .into_iter()
        .map(|need| need.0)
        .collect();
    let shares = resource_timeline::share::split(read_int("pool", pool)?, margin, &needs)
        .map_err(crate_error)?;

    write_list::<_, Int>(shares.map(Int))
}

/// See [`resource_timeline::codec::crc32`].
///
/// # Errors
///
/// Returns an error if `bytes` is not a `Uint8Array`.
#[wasm_bindgen]
pub fn crc32(bytes: &JsValue) -> Result<u32, JsValue> {
    Ok(resource_timeline::codec::crc32(&read_bytes(bytes)?))
}
