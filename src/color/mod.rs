pub(crate) mod black_frame;
pub mod gamut;
pub mod pipeline;
pub(crate) mod sampling;
pub mod zones;

pub use gamut::HueGamut;
pub use zones::{ActiveRect, ColorProcessor, RgbColor, ZoneSampler};
