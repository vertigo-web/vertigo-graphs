use crate::ticks::Tick;
use crate::types::{GRID_DIVISIONS, GraphData, is_within};
use vertigo::{component, computed_tuple, dom};

/// Options for [`XAxis`].
#[derive(Clone)]
pub struct XAxisParams {
    /// Line color. Default: `"black"`.
    pub stroke: String,
    /// Ticks at places of their own, with labels below them. Those outside of the plot are left
    /// out. Default: empty, for [`GRID_DIVISIONS`] even steps without labels.
    ///
    /// The labels stick out of the plot at the bottom, and those of the first and the last tick
    /// to the sides, so give the chart room for them with
    /// [`ChartContainerParams`](crate::ChartContainerParams)'s `padding_y` and `padding_x`.
    /// [`GridParams`](crate::GridParams)'s `x_positions` puts the grid lines on the ticks.
    pub ticks: Vec<Tick>,
    /// Color of the labels. Default: empty, for the color of the line.
    pub label_color: String,
    /// Font size of the labels. Default: `11.0`.
    pub font_size: f64,
}

impl Default for XAxisParams {
    fn default() -> Self {
        Self {
            stroke: "black".to_string(),
            ticks: Vec::new(),
            label_color: String::new(),
            font_size: 11.0,
        }
    }
}

/// Renders the horizontal X axis with tick marks, evenly spaced or at the places given in
/// [`XAxisParams::ticks`], with labels then.
///
/// See [`XAxisParams`] for the options.
#[component]
pub fn XAxis(data: GraphData, params: XAxisParams) {
    let XAxisParams {
        stroke,
        ticks,
        label_color,
        font_size,
    } = params;
    let fill = if label_color.is_empty() {
        stroke.clone()
    } else {
        label_color
    };
    let positions: Vec<f64> = ticks.iter().map(|tick| tick.position).collect();
    let size = computed_tuple!(w => &data.scale_x, h => &data.scale_y);
    let d = size.map(move |(w, h)| {
        let mut s = format!("M0,{h} L{w},{h} ");
        let mut tick = |x: f64| s.push_str(&format!("M{x},{h} L{x},{} ", h - 6.0));
        if positions.is_empty() {
            for i in 0..=GRID_DIVISIONS {
                tick(w * (i as f64 / GRID_DIVISIONS as f64));
            }
        } else {
            positions
                .iter()
                .filter(|&&x| is_within(x, w))
                .for_each(|&x| tick(x));
        }
        s
    });
    let axis = dom! {
        <path d={d} fill="none" {stroke} stroke-width="1" />
    };
    if ticks.iter().all(|tick| tick.label.is_empty()) {
        return axis;
    }

    let labels = size.render_value(move |(w, h)| {
        let y = h + font_size + 5.0;
        let labels = ticks
            .iter()
            .filter(|tick| is_within(tick.position, w) && !tick.label.is_empty())
            .map(|tick| {
                dom! {
                    <text
                        x={tick.position}
                        {y}
                        font-size={font_size}
                        text-anchor="middle"
                        fill={&fill}
                    >
                        {&tick.label}
                    </text>
                }
            });
        dom! { <g>{..labels}</g> }
    });
    dom! {
        <g>
            {axis}
            {labels}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertigo::Computed;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    fn render(params: XAxisParams) -> String {
        let data = GraphData {
            label: Computed::from(|_| "Chart".to_string()),
            scale_x: Computed::from(|_| 500.0),
            scale_y: Computed::from(|_| 200.0),
            points: Computed::from(|_| vec![]),
        };

        log_start();
        let _el = dom! { <XAxis {&data} {params} /> };
        DomDebugFragment::from_log().to_pseudo_html()
    }

    fn tick(position: f64, label: &str) -> Tick {
        Tick {
            position,
            label: label.to_string(),
        }
    }

    #[test]
    fn defaults_draw_even_ticks_without_labels() {
        let html = render(XAxisParams::default());
        // The axis line plus a tick at each division
        assert_eq!(html.matches('M').count(), GRID_DIVISIONS + 2, "{html}");
        assert!(html.contains("M100,200 L100,194"), "{html}");
        assert!(!html.contains("<text"), "{html}");
    }

    #[test]
    fn ticks_have_places_and_labels_of_their_own() {
        let html = render(XAxisParams {
            ticks: vec![tick(40.0, "12:00"), tick(340.0, "13:00")],
            ..Default::default()
        });
        assert_eq!(html.matches('M').count(), 3, "{html}");
        assert!(html.contains("M40,200 L40,194"), "{html}");
        assert!(html.contains("x='340'"), "{html}");
        assert!(html.contains("y='216'"), "{html}");
        assert!(html.contains("text-anchor='middle'"), "{html}");
        for label in ["12:00", "13:00"] {
            assert!(html.contains(&format!(">{label}</text>")), "{html}");
        }
    }

    #[test]
    fn ticks_outside_of_the_plot_are_left_out() {
        let html = render(XAxisParams {
            ticks: vec![
                tick(-1.0, "before"),
                tick(0.0, "first"),
                tick(500.0, "last"),
                tick(501.0, "after"),
                tick(f64::NAN, "nowhere"),
            ],
            ..Default::default()
        });
        assert_eq!(html.matches('M').count(), 3, "{html}");
        assert_eq!(html.matches("</text>").count(), 2, "{html}");
        assert!(html.contains(">first</text>"), "{html}");
        assert!(html.contains(">last</text>"), "{html}");
    }

    #[test]
    fn labels_take_the_color_of_the_line_or_their_own() {
        let params = XAxisParams {
            stroke: "silver".to_string(),
            ticks: vec![tick(0.0, "a")],
            ..Default::default()
        };
        let html = render(params.clone());
        assert!(html.contains("fill='silver'"), "{html}");
        assert!(html.contains("font-size='11'"), "{html}");

        let html = render(XAxisParams {
            label_color: "gray".to_string(),
            font_size: 13.0,
            ..params
        });
        assert!(html.contains("stroke='silver'"), "{html}");
        assert!(html.contains("fill='gray'"), "{html}");
        assert!(html.contains("font-size='13'"), "{html}");
        assert!(html.contains("y='218'"), "{html}");
    }
}
