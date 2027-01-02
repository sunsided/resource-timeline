//! The class `Timeline`.

use resource_timeline::Kind;
use wasm_bindgen::prelude::*;

use crate::bridge::{
    budget, crate_error, range_error, read, read_activity, read_bytes, read_int, write,
    write_bytes, write_list,
};
use crate::data::impact::ImpactJson;
use crate::data::timeline::TimelineJson;
use crate::data::violation::ViolationJson;
use crate::data::{BreakpointJson, Int, Owned, SampleJson, TargetJson};
use crate::profile::LevelProfile;

/// The largest number of samples of one call. Their text must fit into the memory.
const MAX_SAMPLES: usize = 1_000_000;

/// Reads the number of samples.
///
/// # Errors
///
/// Returns an error for anything but a whole number from 0 to [`MAX_SAMPLES`].
pub fn read_count(value: &JsValue) -> Result<usize, JsValue> {
    usize::try_from(read_int("count", value)?)
        .ok()
        .filter(|&count| count <= MAX_SAMPLES)
        .ok_or_else(|| range_error(&format!("count must be from 0 to {MAX_SAMPLES}")))
}

/// A [`resource_timeline::Timeline`].
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct Timeline(pub(crate) resource_timeline::Timeline);

#[wasm_bindgen]
impl Timeline {
    /// Creates the timeline that `options` describe.
    ///
    /// # Errors
    ///
    /// Returns an error for wrong options.
    #[wasm_bindgen(constructor)]
    pub fn new(options: &JsValue) -> Result<Self, JsValue> {
        read::<TimelineJson>("options", options)?
            .build()
            .map(Self)
            .map_err(crate_error)
    }

    /// See [`resource_timeline::Timeline::kind`].
    #[must_use]
    #[wasm_bindgen(getter)]
    pub fn kind(&self) -> String {
        match self.0.kind() {
            Kind::Depletable => "depletable",
            Kind::Claimable => "claimable",
        }
        .to_owned()
    }

    /// See [`resource_timeline::Timeline::start`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn start(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.start()))
    }

    /// See [`resource_timeline::Timeline::initial`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn initial(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.initial()))
    }

    /// See [`resource_timeline::Bounds::min`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn min(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.bounds().min()))
    }

    /// See [`resource_timeline::Bounds::max`].
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a safe integer.
    #[wasm_bindgen(getter)]
    pub fn max(&self) -> Result<JsValue, JsValue> {
        write(&Int(self.0.bounds().max()))
    }

    /// See [`resource_timeline::Timeline::budget`].
    #[must_use]
    #[wasm_bindgen(getter)]
    pub fn budget(&self) -> f64 {
        budget(self.0.budget())
    }

    /// See [`resource_timeline::Timeline::impacts`].
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    pub fn impacts(&self) -> Result<JsValue, JsValue> {
        write_list::<_, Owned<ImpactJson>>(self.0.impacts().iter().copied())
    }

    /// See [`resource_timeline::Timeline::targets`].
    ///
    /// # Errors
    ///
    /// Returns an error if a value is not a safe integer.
    pub fn targets(&self) -> Result<JsValue, JsValue> {
        write_list::<_, TargetJson>(self.0.targets().iter().copied())
    }

    /// See [`resource_timeline::Timeline::add`].
    ///
    /// # Errors
    ///
    /// Returns an error for an impact that the timeline does not accept.
    pub fn add(&mut self, activity: &JsValue, impact: &JsValue) -> Result<(), JsValue> {
        let activity = read_activity(activity)?;
        let impact = read::<ImpactJson>("impact", impact)?;

        self.0.add(activity, impact.into()).map_err(crate_error)
    }

    /// See [`resource_timeline::Timeline::remove`].
    ///
    /// # Errors
    ///
    /// Returns an error if `activity` is not an id.
    pub fn remove(&mut self, activity: &JsValue) -> Result<usize, JsValue> {
        Ok(self.0.remove(read_activity(activity)?))
    }

    /// See [`resource_timeline::Timeline::add_target`].
    ///
    /// # Errors
    ///
    /// Returns an error for a wrong target.
    #[wasm_bindgen(js_name = addTarget)]
    pub fn add_target(&mut self, target: &JsValue) -> Result<(), JsValue> {
        let target = read::<TargetJson>("target", target)?;

        self.0.add_target(target.into()).map_err(crate_error)
    }

    /// See [`resource_timeline::Timeline::remove_targets_at`].
    ///
    /// # Errors
    ///
    /// Returns an error if `at` is not a tick.
    #[wasm_bindgen(js_name = removeTargetsAt)]
    pub fn remove_targets_at(&mut self, at: &JsValue) -> Result<usize, JsValue> {
        Ok(self.0.remove_targets_at(read_int("at", at)?))
    }

    /// See [`resource_timeline::Timeline::level_at`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = levelAt)]
    pub fn level_at(&self, at: &JsValue) -> Result<JsValue, JsValue> {
        let level = self.0.level_at(read_int("at", at)?).map_err(crate_error)?;

        write(&Int(level))
    }

    /// See [`resource_timeline::Timeline::lowest_from`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = lowestFrom)]
    pub fn lowest_from(&self, from: &JsValue) -> Result<JsValue, JsValue> {
        let from = read_int("from", from)?;

        write(&Int(self.0.lowest_from(from).map_err(crate_error)?))
    }

    /// See [`resource_timeline::Timeline::has_rates`].
    #[must_use]
    #[wasm_bindgen(js_name = hasRates)]
    pub fn has_rates(&self) -> bool {
        self.0.has_rates()
    }

    /// See [`resource_timeline::Timeline::first_violation`].
    ///
    /// # Errors
    ///
    /// Returns an error if a level does not fit.
    #[wasm_bindgen(js_name = firstViolation)]
    pub fn first_violation(&self) -> Result<JsValue, JsValue> {
        let violation = self.0.first_violation().map_err(crate_error)?;

        write(&violation.as_ref().map(ViolationJson::from))
    }

    /// See [`resource_timeline::Timeline::breakpoints`].
    ///
    /// # Errors
    ///
    /// Returns an error if a level does not fit.
    pub fn breakpoints(&self) -> Result<JsValue, JsValue> {
        let points: Vec<_> = self
            .0
            .breakpoints()
            .collect::<Result<_, _>>()
            .map_err(crate_error)?;

        write_list::<_, BreakpointJson>(points)
    }

    /// See [`resource_timeline::Timeline::samples`].
    ///
    /// # Errors
    ///
    /// Returns an error for a wrong argument or if a level does not fit.
    pub fn samples(
        &self,
        from: &JsValue,
        step: &JsValue,
        count: &JsValue,
    ) -> Result<JsValue, JsValue> {
        let (from, step) = (read_int("from", from)?, read_int("step", step)?);
        let samples: Vec<_> = self
            .0
            .samples(from, step, read_count(count)?)
            .and_then(Iterator::collect)
            .map_err(crate_error)?;

        write_list::<_, SampleJson>(samples)
    }

    /// See [`resource_timeline::Timeline::export`].
    ///
    /// # Errors
    ///
    /// Returns an error if a level does not fit.
    pub fn profile(&self) -> Result<LevelProfile, JsValue> {
        self.0.export().map(LevelProfile).map_err(crate_error)
    }

    /// See [`resource_timeline::Timeline::encode`].
    ///
    /// # Errors
    ///
    /// Returns an error if there are too many impacts.
    pub fn encode(&self) -> Result<Vec<u8>, JsValue> {
        write_bytes(self.0.encoded_len(), |bytes| self.0.encode(bytes))
    }

    /// See [`resource_timeline::Timeline::decode`].
    ///
    /// # Errors
    ///
    /// Returns an error if `bytes` is not an encoded timeline.
    pub fn decode(bytes: &JsValue) -> Result<Self, JsValue> {
        resource_timeline::Timeline::decode(&read_bytes(bytes)?)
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
        write(&TimelineJson::from(&self.0))
    }
}
