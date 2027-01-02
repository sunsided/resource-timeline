//! The classes `Envelope` and `StateEnvelope`.

use resource_timeline::envelope::{Contingent, Flexible, FlexibleState, Precedence, Uncertain};
use resource_timeline::{ActivityId, Error, Impact, StateImpact, Window};
use wasm_bindgen::prelude::*;

use crate::bridge::{crate_error, range_error, read, read_activity, read_int, write, write_list};
use crate::data::envelope::{ActivityJson, EnvelopeOptions, StateActivityJson, UncertainJson};
use crate::data::violation::VerdictJson;
use crate::data::{EnvelopeSampleJson, Int, RangeJson};
use crate::state::StateTimeline;
use crate::timeline::{Timeline, read_count};

/// The largest number of activities with precedences. The crate compares all triples.
const MAX_COUPLED: usize = 1000;

/// The default of the node budget, as in the crate.
const DEFAULT_CUT_BUDGET: u32 = 4096;

/// The largest node budget. The crate recurses up to once per node, and 12,000 nodes exhaust the
/// stack of Node. This leaves half of it to the caller.
const MAX_CUT_BUDGET: u32 = 4096;

/// The largest number of impacts in a state envelope, fixed ones included. The crate collects
/// the distances between all pairs.
const MAX_STATE_IMPACTS: usize = 1000;

/// An activity with a start window and its impacts.
type Activity<I> = (ActivityId, Window, Vec<I>);

/// The data of a [`resource_timeline::envelope::Envelope`], which borrows all of it and so
/// cannot be kept. Each call builds it again.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Envelope {
    /// The fixed impacts, the bounds and the targets.
    timeline: resource_timeline::Timeline,
    /// The activities without a duration.
    flexible: Vec<Activity<Impact>>,
    /// The activities with an uncertain duration.
    contingent: Vec<(Window, Activity<Uncertain>)>,
    /// The precedences.
    precedences: Vec<Precedence>,
    /// The node budget of the exact cut.
    cut_budget: usize,
}

/// The impacts of an activity without a duration.
fn fixed_impacts(activity: u32, impacts: &[UncertainJson]) -> Result<Vec<Impact>, JsValue> {
    impacts
        .iter()
        .map(|impact| impact.fixed())
        .collect::<Option<_>>()
        .ok_or_else(|| {
            range_error(&format!(
                "activity {activity} counts from its end, but has no duration"
            ))
        })
}

impl Envelope {
    /// Adds `activity`.
    fn push(&mut self, activity: ActivityJson) -> Result<(), JsValue> {
        let id = ActivityId(activity.activity);
        let window = activity.window.build().map_err(crate_error)?;
        if let Some(duration) = activity.duration {
            let duration = duration.build().map_err(crate_error)?;
            let impacts = activity.impacts.into_iter().map(Into::into).collect();
            self.contingent.push((duration, (id, window, impacts)));
        } else {
            let impacts = fixed_impacts(activity.activity, &activity.impacts)?;
            self.flexible.push((id, window, impacts));
        }

        Ok(())
    }

    /// Calls `f` with the envelope.
    fn with<T>(
        &self,
        f: impl FnOnce(&resource_timeline::envelope::Envelope<'_>) -> Result<T, Error>,
    ) -> Result<T, JsValue> {
        let flexible: Vec<Flexible<'_>> = self
            .flexible
            .iter()
            .map(|(activity, window, impacts)| Flexible {
                activity: *activity,
                window: *window,
                impacts,
            })
            .collect();
        let contingent: Vec<Contingent<'_>> = self
            .contingent
            .iter()
            .map(|(duration, (activity, window, impacts))| Contingent {
                activity: *activity,
                window: *window,
                duration: *duration,
                impacts,
            })
            .collect();

        resource_timeline::envelope::Envelope::new(&self.timeline, &flexible)
            .and_then(|envelope| envelope.with_contingent(&contingent))
            .and_then(|envelope| envelope.with_cut_budget(self.cut_budget))
            .and_then(|envelope| envelope.with_precedences(&self.precedences))
            .and_then(|envelope| f(&envelope))
            .map_err(crate_error)
    }
}

/// The ticks `from`, `from + step` and so on.
fn grid(from: i64, step: i64, count: usize) -> Result<impl Iterator<Item = i64>, Error> {
    if step <= 0 {
        return Err(Error::InvalidStep { step });
    }

    let next = move |tick: &i64| tick.checked_add(step);
    Ok(std::iter::successors(Some(from), next).take(count))
}

#[wasm_bindgen]
impl Envelope {
    /// Creates the envelope of `timeline` with the activities in `options`.
    ///
    /// # Errors
    ///
    /// Returns an error for wrong options or if no schedule satisfies the precedences.
    #[wasm_bindgen(constructor)]
    pub fn new(timeline: &Timeline, options: &JsValue) -> Result<Self, JsValue> {
        let options: EnvelopeOptions = read("options", options)?;
        let cut_budget = options.cut_budget.unwrap_or(DEFAULT_CUT_BUDGET);
        if cut_budget > MAX_CUT_BUDGET {
            return Err(range_error(&format!(
                "cutBudget must be at most {MAX_CUT_BUDGET}"
            )));
        }

        if !options.precedences.is_empty() && options.activities.len() > MAX_COUPLED {
            return Err(range_error(&format!(
                "with precedences, there can be at most {MAX_COUPLED} activities"
            )));
        }

        let mut envelope = Self {
            timeline: timeline.0.clone(),
            flexible: Vec::new(),
            contingent: Vec::new(),
            precedences: options.precedences.into_iter().map(Into::into).collect(),
            cut_budget: usize::try_from(cut_budget).unwrap_or(usize::MAX),
        };
        for activity in options.activities {
            envelope.push(activity)?;
        }

        envelope.with(|_| Ok(()))?;
        Ok(envelope)
    }

    /// See [`resource_timeline::envelope::Envelope::window`].
    ///
    /// # Errors
    ///
    /// Returns an error if `activity` is not an id.
    pub fn window(&self, activity: &JsValue) -> Result<JsValue, JsValue> {
        let activity = read_activity(activity)?;

        write(&self.with(|envelope| Ok(envelope.window(activity).map(RangeJson::from)))?)
    }

    /// See [`resource_timeline::envelope::Envelope::duration`].
    ///
    /// # Errors
    ///
    /// Returns an error if `activity` is not an id.
    pub fn duration(&self, activity: &JsValue) -> Result<JsValue, JsValue> {
        let activity = read_activity(activity)?;

        write(&self.with(|envelope| Ok(envelope.duration(activity).map(RangeJson::from)))?)
    }

    /// See [`resource_timeline::envelope::Envelope::lower_at`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = lowerAt)]
    pub fn lower_at(&self, at: &JsValue) -> Result<JsValue, JsValue> {
        let at = read_int("at", at)?;

        write(&Int(self.with(|envelope| envelope.lower_at(at))?))
    }

    /// See [`resource_timeline::envelope::Envelope::upper_at`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = upperAt)]
    pub fn upper_at(&self, at: &JsValue) -> Result<JsValue, JsValue> {
        let at = read_int("at", at)?;

        write(&Int(self.with(|envelope| envelope.upper_at(at))?))
    }

    /// See [`resource_timeline::envelope::Envelope::lowest_from`].
    ///
    /// # Errors
    ///
    /// Returns an error for a tick before the start.
    #[wasm_bindgen(js_name = lowestFrom)]
    pub fn lowest_from(&self, from: &JsValue) -> Result<JsValue, JsValue> {
        let from = read_int("from", from)?;

        write(&Int(self.with(|envelope| envelope.lowest_from(from))?))
    }

    /// Both levels at regular ticks, for a chart, without building the envelope for each.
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
        let count = read_count(count)?;
        let samples = self.with(|envelope| {
            grid(from, step, count)?
                .map(|at| Ok((at, envelope.lower_at(at)?, envelope.upper_at(at)?)))
                .collect::<Result<Vec<_>, Error>>()
        })?;

        write_list::<_, EnvelopeSampleJson>(samples)
    }

    /// See [`resource_timeline::envelope::Envelope::check`].
    ///
    /// # Errors
    ///
    /// Returns an error if a level does not fit.
    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "the method path does not compile, its lifetime is not general enough"
    )]
    pub fn check(&self) -> Result<JsValue, JsValue> {
        let verdict = self.with(|envelope| envelope.check())?;

        write(&VerdictJson::from(&verdict))
    }
}

/// The data of a [`resource_timeline::envelope::StateEnvelope`], see [`Envelope`].
#[wasm_bindgen]
#[derive(Debug)]
pub struct StateEnvelope {
    /// The fixed impacts.
    timeline: resource_timeline::StateTimeline,
    /// The activities.
    flexible: Vec<Activity<StateImpact>>,
}

impl StateEnvelope {
    /// Calls `f` with the envelope.
    fn with<T>(
        &self,
        f: impl FnOnce(&resource_timeline::envelope::StateEnvelope<'_>) -> Result<T, Error>,
    ) -> Result<T, JsValue> {
        let flexible: Vec<FlexibleState<'_>> = self
            .flexible
            .iter()
            .map(|(activity, window, impacts)| FlexibleState {
                activity: *activity,
                window: *window,
                impacts,
            })
            .collect();

        resource_timeline::envelope::StateEnvelope::new(&self.timeline, &flexible)
            .and_then(|envelope| f(&envelope))
            .map_err(crate_error)
    }
}

#[wasm_bindgen]
impl StateEnvelope {
    /// Creates the envelope of `timeline` with `activities`.
    ///
    /// # Errors
    ///
    /// Returns an error for wrong activities.
    #[wasm_bindgen(constructor)]
    pub fn new(timeline: &StateTimeline, activities: &JsValue) -> Result<Self, JsValue> {
        let flexible = read::<Vec<StateActivityJson>>("activities", activities)?
            .into_iter()
            .map(|activity| {
                let impacts = activity.impacts.into_iter().map(Into::into).collect();
                Ok((
                    ActivityId(activity.activity),
                    activity.window.build()?,
                    impacts,
                ))
            })
            .collect::<Result<Vec<Activity<StateImpact>>, Error>>()
            .map_err(crate_error)?;
        let impacts: usize = flexible.iter().map(|(_, _, impacts)| impacts.len()).sum();
        if timeline.0.impacts().len() + impacts > MAX_STATE_IMPACTS {
            return Err(range_error(&format!(
                "a state envelope can have at most {MAX_STATE_IMPACTS} impacts"
            )));
        }

        let envelope = Self {
            timeline: timeline.0.clone(),
            flexible,
        };
        envelope.with(|_| Ok(()))?;

        Ok(envelope)
    }

    /// See [`resource_timeline::envelope::StateEnvelope::check`].
    ///
    /// # Errors
    ///
    /// Returns an error if there is not enough memory.
    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "the method path does not compile, its lifetime is not general enough"
    )]
    pub fn check(&self) -> Result<JsValue, JsValue> {
        let verdict = self.with(|envelope| envelope.check())?;

        write(&VerdictJson::from(&verdict))
    }
}
