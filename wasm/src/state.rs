//! The class `StateTimeline`.

use wasm_bindgen::prelude::*;

use crate::bridge::{
    budget, crate_error, read, read_activity, read_bytes, read_int, read_options, write,
    write_bytes, write_list,
};
use crate::data::impact::StateImpactJson;
use crate::data::timeline::StateTimelineJson;
use crate::data::violation::StateViolationJson;
use crate::data::{Int, Owned, StateSampleJson};

/// A [`resource_timeline::StateTimeline`].
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct StateTimeline(pub(crate) resource_timeline::StateTimeline);

#[wasm_bindgen]
impl StateTimeline {
    /// Creates the timeline that `options` describe.
    ///
    /// # Errors
    ///
    /// Returns an error for wrong options.
    #[wasm_bindgen(constructor)]
    pub fn new(options: &JsValue) -> Result<Self, JsValue> {
        read_options::<StateTimelineJson>(options)?
            .build()
            .map(Self)
            .map_err(crate_error)
    }

    /// See [`resource_timeline::StateTimeline::start`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn start(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.start()))
    }

    /// See [`resource_timeline::StateTimeline::initial`].
    #[must_use]
    #[wasm_bindgen(getter)]
    pub fn initial(&self) -> u32 {
        self.0.initial()
    }

    /// See [`resource_timeline::StateTimeline::budget`].
    #[must_use]
    #[wasm_bindgen(getter)]
    pub fn budget(&self) -> f64 {
        budget(self.0.budget())
    }

    /// See [`resource_timeline::StateTimeline::impacts`].
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    pub fn impacts(&self) -> Result<JsValue, JsValue> {
        write_list::<_, Owned<StateImpactJson>>(self.0.impacts().iter().copied())
    }

    /// See [`resource_timeline::StateTimeline::add`].
    ///
    /// # Errors
    ///
    /// Returns an error for an impact that the timeline does not accept.
    pub fn add(&mut self, activity: &JsValue, impact: &JsValue) -> Result<(), JsValue> {
        let activity = read_activity(activity)?;
        let impact = read::<StateImpactJson>("impact", impact)?;

        self.0.add(activity, impact.into()).map_err(crate_error)
    }

    /// See [`resource_timeline::StateTimeline::remove`].
    ///
    /// # Errors
    ///
    /// Returns an error if `activity` is not an id.
    pub fn remove(&mut self, activity: &JsValue) -> Result<usize, JsValue> {
        Ok(self.0.remove(read_activity(activity)?))
    }

    /// See [`resource_timeline::StateTimeline::value_at`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = valueAt)]
    pub fn value_at(&self, at: &JsValue) -> Result<JsValue, JsValue> {
        let value = self.0.value_at(read_int("at", at)?).map_err(crate_error)?;

        write(&value)
    }

    /// See [`resource_timeline::StateTimeline::values`].
    ///
    /// # Errors
    ///
    /// Returns an error if a tick is not a safe integer.
    pub fn values(&self) -> Result<JsValue, JsValue> {
        write_list::<_, StateSampleJson>(self.0.values())
    }

    /// See [`resource_timeline::StateTimeline::first_violation`].
    ///
    /// # Errors
    ///
    /// Returns an error if there is not enough memory.
    #[wasm_bindgen(js_name = firstViolation)]
    pub fn first_violation(&self) -> Result<JsValue, JsValue> {
        let violation = self.0.first_violation().map_err(crate_error)?;

        write(&violation.as_ref().map(StateViolationJson::from))
    }

    /// See [`resource_timeline::StateTimeline::encode`].
    ///
    /// # Errors
    ///
    /// Returns an error if there are too many impacts.
    pub fn encode(&self) -> Result<Vec<u8>, JsValue> {
        write_bytes(self.0.encoded_len(), |bytes| self.0.encode(bytes))
    }

    /// See [`resource_timeline::StateTimeline::decode`].
    ///
    /// # Errors
    ///
    /// Returns an error if `bytes` is not an encoded state timeline.
    pub fn decode(bytes: &JsValue) -> Result<Self, JsValue> {
        resource_timeline::StateTimeline::decode(&read_bytes(bytes)?)
            .map(Self)
            .map_err(crate_error)
    }

    /// An independent copy.
    #[must_use]
    #[wasm_bindgen(js_name = clone)]
    pub fn copy(&self) -> Self {
        self.clone()
    }

    /// The options that create an equal timeline.
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    #[wasm_bindgen(js_name = toJSON)]
    pub fn to_json(&self) -> Result<JsValue, JsValue> {
        write(&StateTimelineJson::from(&self.0))
    }
}
