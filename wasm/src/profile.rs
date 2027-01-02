//! The class `LevelProfile`.

use resource_timeline::Breakpoint;
use wasm_bindgen::prelude::*;

use crate::bridge::{
    crate_error, range_error, read, read_bytes, read_int, write, write_bytes, write_list,
};
use crate::data::{BreakpointJson, Int};

/// A [`resource_timeline::LevelProfile`].
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct LevelProfile(pub(crate) resource_timeline::LevelProfile);

#[wasm_bindgen]
impl LevelProfile {
    /// Creates the profile with these breakpoints.
    ///
    /// # Errors
    ///
    /// Returns an error if there is none or if their ticks do not increase.
    #[wasm_bindgen(constructor)]
    pub fn new(breakpoints: &JsValue) -> Result<Self, JsValue> {
        let points: Vec<Breakpoint> = read::<Vec<BreakpointJson>>("breakpoints", breakpoints)?
            .into_iter()
            .map(Into::into)
            .collect();

        // Its `Deserialize` is the constructor of the crate that checks breakpoints.
        serde_json::to_value(points)
            .and_then(serde_json::from_value)
            .map(Self)
            .map_err(|error| range_error(&error.to_string()))
    }

    /// See [`resource_timeline::LevelProfile::start`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn start(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.start()))
    }

    /// See [`resource_timeline::LevelProfile::breakpoints`].
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    pub fn breakpoints(&self) -> Result<JsValue, JsValue> {
        write_list::<_, BreakpointJson>(self.0.breakpoints())
    }

    /// See [`resource_timeline::LevelProfile::level_at`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = levelAt)]
    pub fn level_at(&self, at: &JsValue) -> Result<JsValue, JsValue> {
        let level = self.0.level_at(read_int("at", at)?).map_err(crate_error)?;

        write(&Int(level))
    }

    /// See [`resource_timeline::LevelProfile::encode`].
    ///
    /// # Errors
    ///
    /// Returns an error if there are too many breakpoints.
    pub fn encode(&self) -> Result<Vec<u8>, JsValue> {
        write_bytes(self.0.encoded_len(), |bytes| self.0.encode(bytes))
    }

    /// See [`resource_timeline::LevelProfile::decode`].
    ///
    /// # Errors
    ///
    /// Returns an error if `bytes` is not an encoded profile.
    pub fn decode(bytes: &JsValue) -> Result<Self, JsValue> {
        resource_timeline::LevelProfile::decode(&read_bytes(bytes)?)
            .map(Self)
            .map_err(crate_error)
    }

    /// The breakpoints, which create an equal profile.
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    #[wasm_bindgen(js_name = toJSON)]
    pub fn to_json(&self) -> Result<JsValue, JsValue> {
        self.breakpoints()
    }
}
