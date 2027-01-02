//! WebAssembly bindings of [`resource_timeline`], published as the npm package
//! `@sunsided/resource-timeline`.
//!
//! Values cross the border as JSON. [`data`] defines their forms, [`bridge`] moves them between
//! JavaScript and Rust, and the other modules bind the classes. Arguments that would make the
//! crate panic or run out of memory are rejected, since a panic would leave the module in an
//! undefined state. The TypeScript declarations are written by hand in `index.d.ts`.

pub mod bridge;
pub mod data;
pub mod envelope;
pub mod plan;
pub mod profile;
pub mod share;
pub mod state;
pub mod timeline;
