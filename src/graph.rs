use crate::line::{LineKind, build_line_path};
use crate::types::GraphData;
use vertigo::{component, computed_tuple, dom};

/// Simple all-in-one line chart (single straight-line series, no axis components).
///
/// For composable charts with axes, grid, and multiple layers use [`ChartContainer`](crate::ChartContainer) instead.
#[component]
pub fn Graph(data: GraphData) {
    let path = computed_tuple!(points => &data.points, scale_y => &data.scale_y)
        .map(|(points, height)| build_line_path(&points, height, &LineKind::Straight));
    dom! {
        <div>
            <p>{data.label}</p>
            <svg width={data.scale_x} height={data.scale_y} style="border: 1px solid #ccc">
                <path
                    d={path}
                    fill="none"
                    stroke="black"
                    stroke-width="2"
                    stroke-linejoin="round"
                    stroke-linecap="round"
                />
            </svg>
        </div>
    }
}
