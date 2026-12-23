use crate::types::GraphData;
use vertigo::{component, dom};

/// Renders a simple stats overlay inside the SVG (bottom-left corner).
///
/// Currently displays point count and maximum Y value.
#[component]
pub fn Tooltip(data: GraphData) {
    let text = data.points.map(|pts| {
        let values: Vec<f64> = pts
            .iter()
            .map(|&(_, y)| y)
            .filter(|y| y.is_finite())
            .collect();
        if values.is_empty() {
            return "No data".to_string();
        }
        let max_y = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        format!("n={} max_y={:.0}", values.len(), max_y)
    });
    let y = data.scale_y.map(|h| h - 10.0);
    dom! {
        <text x="10" y={y} font-size="11" fill="#555">{text}</text>
    }
}
