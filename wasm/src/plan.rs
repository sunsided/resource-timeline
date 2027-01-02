//! The class `Plan`.

use resource_timeline::greedy::{Request, schedule};
use resource_timeline::zone::{Conflict, Overlaps};
use resource_timeline::{ActivityId, Demand, Error, StateId, TimelineId};
use wasm_bindgen::prelude::*;

use crate::bridge::{crate_error, read, read_activity, read_int, read_options, write};
use crate::data::impact::DemandJson;
use crate::data::plan::{RequestJson, SearchOptions, ZoneJson, ZoneOptions};
use crate::data::violation::PlanViolationJson;
use crate::data::{Int, RangeJson, TargetJson};
use crate::state::StateTimeline;
use crate::timeline::Timeline;

/// A [`resource_timeline::Plan`]. JavaScript names its timelines by index.
#[wasm_bindgen]
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// The plan.
    inner: resource_timeline::Plan,
    /// The handle of each numeric timeline.
    timelines: Vec<TimelineId>,
    /// The handle of each state timeline.
    states: Vec<StateId>,
}

impl Plan {
    /// The handle of the numeric timeline that `index` names.
    fn timeline_id(&self, index: usize) -> Result<TimelineId, Error> {
        self.timelines
            .get(index)
            .copied()
            .ok_or(Error::UnknownResource)
    }

    /// The demands of the crate for those of JavaScript.
    fn demands(&self, demands: Vec<DemandJson>) -> Result<Vec<Demand>, Error> {
        demands
            .into_iter()
            .map(|demand| match demand {
                DemandJson::Level(index, impact) => Ok(Demand::Level {
                    timeline: self.timeline_id(index)?,
                    impact: impact.into(),
                }),
                DemandJson::State(index, impact) => Ok(Demand::State {
                    timeline: *self.states.get(index).ok_or(Error::UnknownResource)?,
                    impact: impact.into(),
                }),
            })
            .collect()
    }

    /// Reads a list of demands.
    fn read_demands(&self, value: &JsValue) -> Result<Vec<Demand>, JsValue> {
        self.demands(read("demands", value)?).map_err(crate_error)
    }
}

#[wasm_bindgen]
impl Plan {
    /// Creates a plan without timelines.
    #[must_use]
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// See [`resource_timeline::Plan::add_timeline`]. Adds a copy.
    ///
    /// # Errors
    ///
    /// Returns an error if there is not enough memory.
    #[wasm_bindgen(js_name = addTimeline)]
    pub fn add_timeline(&mut self, timeline: &Timeline) -> Result<usize, JsValue> {
        let id = self
            .inner
            .add_timeline(timeline.0.clone())
            .map_err(crate_error)?;
        self.timelines.push(id);

        Ok(id.index())
    }

    /// See [`resource_timeline::Plan::add_state`]. Adds a copy.
    ///
    /// # Errors
    ///
    /// Returns an error if there is not enough memory.
    #[wasm_bindgen(js_name = addState)]
    pub fn add_state(&mut self, timeline: &StateTimeline) -> Result<usize, JsValue> {
        let id = self
            .inner
            .add_state(timeline.0.clone())
            .map_err(crate_error)?;
        self.states.push(id);

        Ok(id.index())
    }

    /// See [`Overlaps::add_zones`].
    ///
    /// # Errors
    ///
    /// Returns an error for an edge from a task to itself or one that is there twice.
    #[wasm_bindgen(js_name = addZones)]
    pub fn add_zones(&mut self, overlaps: &JsValue, options: &JsValue) -> Result<JsValue, JsValue> {
        let edges: Vec<(ActivityId, ActivityId)> = read::<Vec<(u32, u32)>>("overlaps", overlaps)?
            .into_iter()
            .map(|(first, second)| (ActivityId(first), ActivityId(second)))
            .collect();
        let options: ZoneOptions = read_options(options)?;
        let zones = Overlaps::new(&edges)
            .and_then(|overlaps| {
                overlaps.add_zones(&mut self.inner, options.start.0, options.budget())
            })
            .map_err(crate_error)?;
        let ids = (0..edges.len()).filter_map(|index| zones.zone(index));
        self.timelines.extend(ids.clone());

        write(
            &ids.zip(&edges)
                .map(|(id, edge)| ZoneJson {
                    timeline: id.index(),
                    tasks: [edge.0.0, edge.1.0],
                })
                .collect::<Vec<_>>(),
        )
    }

    /// Copies of [`resource_timeline::Plan::timelines`].
    #[must_use]
    pub fn timelines(&self) -> Vec<Timeline> {
        self.inner
            .timelines()
            .iter()
            .cloned()
            .map(Timeline)
            .collect()
    }

    /// Copies of [`resource_timeline::Plan::states`].
    #[must_use]
    pub fn states(&self) -> Vec<StateTimeline> {
        self.inner
            .states()
            .iter()
            .cloned()
            .map(StateTimeline)
            .collect()
    }

    /// A copy of the numeric timeline that `index` names.
    ///
    /// # Errors
    ///
    /// Returns an error if there is none.
    pub fn timeline(&self, index: &JsValue) -> Result<Timeline, JsValue> {
        self.inner
            .timelines()
            .get(read::<usize>("timeline", index)?)
            .cloned()
            .map(Timeline)
            .ok_or_else(|| crate_error(Error::UnknownResource))
    }

    /// A copy of the state timeline that `index` names.
    ///
    /// # Errors
    ///
    /// Returns an error if there is none.
    pub fn state(&self, index: &JsValue) -> Result<StateTimeline, JsValue> {
        self.inner
            .states()
            .get(read::<usize>("state", index)?)
            .cloned()
            .map(StateTimeline)
            .ok_or_else(|| crate_error(Error::UnknownResource))
    }

    /// See [`resource_timeline::Plan::add_target`].
    ///
    /// # Errors
    ///
    /// Returns an error for a wrong target or an unknown timeline.
    #[wasm_bindgen(js_name = addTarget)]
    pub fn add_target(&mut self, timeline: &JsValue, target: &JsValue) -> Result<(), JsValue> {
        let index = read("timeline", timeline)?;
        let target = read::<TargetJson>("target", target)?;

        self.timeline_id(index)
            .and_then(|id| self.inner.add_target(id, target.into()))
            .map_err(crate_error)
    }

    /// See [`resource_timeline::Plan::place`].
    ///
    /// # Errors
    ///
    /// Returns an error for demands that a timeline does not accept.
    pub fn place(
        &mut self,
        activity: &JsValue,
        start: &JsValue,
        demands: &JsValue,
    ) -> Result<(), JsValue> {
        let activity = read_activity(activity)?;
        let start = read_int("start", start)?;
        let demands = self.read_demands(demands)?;

        self.inner
            .place(activity, start, &demands)
            .map_err(crate_error)
    }

    /// See [`resource_timeline::Plan::remove`].
    ///
    /// # Errors
    ///
    /// Returns an error if `activity` is not an id.
    pub fn remove(&mut self, activity: &JsValue) -> Result<usize, JsValue> {
        Ok(self.inner.remove(read_activity(activity)?))
    }

    /// See [`resource_timeline::Plan::first_violation`] and [`Conflict::of`].
    ///
    /// # Errors
    ///
    /// Returns an error if a level does not fit.
    #[wasm_bindgen(js_name = firstViolation)]
    pub fn first_violation(&self) -> Result<JsValue, JsValue> {
        let violation = self.inner.first_violation().map_err(crate_error)?;

        write(&violation.map(|violation| {
            PlanViolationJson::new(&violation, Conflict::of(&self.inner, &violation))
        }))
    }

    /// See [`resource_timeline::Plan::fits`].
    ///
    /// # Errors
    ///
    /// Returns an error for demands that no start makes valid.
    pub fn fits(&self, demands: &JsValue, start: &JsValue) -> Result<bool, JsValue> {
        let demands = self.read_demands(demands)?;

        self.inner
            .fits(&demands, read_int("start", start)?)
            .map_err(crate_error)
    }

    /// See [`resource_timeline::Plan::earliest_start`].
    ///
    /// # Errors
    ///
    /// Returns an error for wrong arguments or if the search used up its checks.
    #[wasm_bindgen(js_name = earliestStart)]
    pub fn earliest_start(
        &self,
        demands: &JsValue,
        window: &JsValue,
        options: &JsValue,
    ) -> Result<JsValue, JsValue> {
        let demands = self.read_demands(demands)?;
        let window = read::<RangeJson>("window", window)?;
        let options: SearchOptions = read_options(options)?;
        let start = window
            .build()
            .and_then(|window| {
                self.inner
                    .earliest_start(&demands, window, options.max_checks())
            })
            .map_err(crate_error)?;

        write(&start.map(Int))
    }

    /// See [`schedule`].
    ///
    /// # Errors
    ///
    /// Returns an error for wrong arguments or if a search used up its checks.
    pub fn schedule(&mut self, requests: &JsValue, options: &JsValue) -> Result<JsValue, JsValue> {
        let options: SearchOptions = read_options(options)?;
        let requests = read::<Vec<RequestJson>>("requests", requests)?
            .into_iter()
            .map(|request| {
                let window = request.window.build()?;
                let demands = self.demands(request.demands)?;
                Ok((request.activity, request.priority, window, demands))
            })
            .collect::<Result<Vec<_>, Error>>()
            .map_err(crate_error)?;
        let requests: Vec<Request<'_>> = requests
            .iter()
            .map(|(activity, priority, window, demands)| Request {
                activity: ActivityId(*activity),
                priority: *priority,
                window: *window,
                demands,
            })
            .collect();
        let starts =
            schedule(&mut self.inner, &requests, options.max_checks()).map_err(crate_error)?;

        write(
            &starts
                .into_iter()
                .map(|start| start.map(Int))
                .collect::<Vec<_>>(),
        )
    }

    /// An independent copy.
    #[must_use]
    #[wasm_bindgen(js_name = clone)]
    pub fn copy(&self) -> Self {
        self.clone()
    }
}
