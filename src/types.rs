use vertigo::Computed;

/// Number of divisions used for axis ticks and grid lines.
pub const GRID_DIVISIONS: usize = 5;

/// Shared data driving all chart components.
///
/// - `label` — chart title shown above the SVG.
/// - `scale_x` / `scale_y` — total width and height of the data coordinate space.
/// - `points` — data series as `(x, y)` pairs in data coordinates (y=0 at bottom). A point whose
///   `y` is `f64::NAN` is a gap, f. ex. a time nothing was measured at: lines and areas break
///   there instead of joining the points around it.
#[derive(Clone)]
pub struct GraphData {
    pub label: Computed<String>,
    pub scale_x: Computed<f64>,
    pub scale_y: Computed<f64>,
    pub points: Computed<Vec<(f64, f64)>>,
}

/// Whether a place given by the application is on the plot, from 0 to `scale`.
pub(crate) fn is_within(position: f64, scale: f64) -> bool {
    // A hair of room, so that a place at an end is not lost to floating point error
    let hair = scale * 1e-9;
    (-hair..=scale + hair).contains(&position)
}
