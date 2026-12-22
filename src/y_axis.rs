use crate::ticks::Tick;
use crate::types::{GRID_DIVISIONS, GraphData, is_within};
use vertigo::{component, dom};

/// Options for [`YAxis`].
#[derive(Clone)]
pub struct YAxisParams {
    /// Line color, and the color of the labels unless `label_color` is set. Default: `"black"`.
    pub stroke: String,
    /// When `true`, prints numeric value labels to the left of each tick. Default: `false`.
    ///
    /// The labels stick out of the plot to the left, and the top and bottom ones above
    /// and below it, so give the chart room for them with
    /// [`ChartContainerParams`](crate::ChartContainerParams)'s `padding_x` and `padding_y`.
    pub values: bool,
    /// Number of decimal places to use when formatting `values` labels. Default: `0`.
    pub decimals: u32,
    /// If positive, overrides `data.scale_y` for label *values* only (tick positions
    /// still use `data.scale_y`). Lets callers scale the plot to SVG pixels while
    /// displaying labels in domain units. Default: `0.0`, which uses `data.scale_y`.
    pub value_scale: f64,
    /// When `true`, omits the axis line and tick marks and only renders the labels, those of
    /// `values` or of `ticks`. Default: `false`.
    pub labels_only: bool,
    /// How many steps the axis is divided into, with a tick and a label at each step's ends.
    /// 0 counts as 1. Default: [`GRID_DIVISIONS`]. [`nice_ticks`](crate::nice_ticks) picks it
    /// with `value_scale` and `decimals` for round labels, and [`GridParams`](crate::GridParams)'s
    /// `y_divisions` keeps the grid lines on the ticks.
    pub divisions: usize,
    /// Color of the labels. Default: empty, for the color of the line.
    pub label_color: String,
    /// Font size of the labels. Default: `11.0`.
    pub font_size: f64,
    /// Ticks at places of their own, with labels, f. ex. for numbers written as in the language of
    /// the application. Those outside of the plot are left out. Default: empty, for `divisions`
    /// even steps.
    ///
    /// They take the place of the even steps and their labels, so `values`, `decimals`,
    /// `value_scale` and `divisions` are ignored then. If they are evenly spaced,
    /// [`GridParams`](crate::GridParams)'s `y_divisions` keeps the grid lines on them.
    pub ticks: Vec<Tick>,
}

impl Default for YAxisParams {
    fn default() -> Self {
        Self {
            stroke: "black".to_string(),
            values: false,
            decimals: 0,
            value_scale: 0.0,
            labels_only: false,
            divisions: GRID_DIVISIONS,
            label_color: String::new(),
            font_size: 11.0,
            ticks: Vec::new(),
        }
    }
}

/// Renders the vertical Y axis with tick marks, evenly spaced or at the places given in
/// [`YAxisParams::ticks`], and optional labels.
///
/// See [`YAxisParams`] for the options.
#[component]
pub fn YAxis(data: GraphData, params: YAxisParams) {
    let YAxisParams {
        stroke,
        values,
        decimals,
        value_scale,
        labels_only,
        divisions,
        label_color,
        font_size,
        ticks,
    } = params;
    let fill = if label_color.is_empty() {
        stroke.clone()
    } else {
        label_color
    };
    let has_labels = if ticks.is_empty() {
        values
    } else {
        ticks.iter().any(|tick| !tick.label.is_empty())
    };

    // How far from the top each tick is, with its label
    let divisions = divisions.max(1);
    let precision = decimals as usize;
    let marks = move |h: f64| -> Vec<(f64, String)> {
        if ticks.is_empty() {
            let label_scale = if value_scale > 0.0 { value_scale } else { h };
            (0..=divisions)
                .map(|i| {
                    let value = label_scale * ((divisions - i) as f64 / divisions as f64);
                    let label = format!("{value:.precision$}");
                    (h * (i as f64 / divisions as f64), label)
                })
                .collect()
        } else {
            ticks
                .iter()
                .filter(|tick| is_within(tick.position, h))
                .map(|tick| (h - tick.position, tick.label.clone()))
                .collect()
        }
    };
    let marks = data.scale_y.map(move |h| (h, marks(h)));

    let axis = (!labels_only).then(|| {
        let d = marks.map(|(h, marks)| {
            let mut s = format!("M0,0 L0,{h} ");
            for (y, _) in marks {
                s.push_str(&format!("M0,{y} L6,{y} "));
            }
            s
        });
        dom! { <path d={d} fill="none" stroke-width="1" {stroke} /> }
    });
    let labels = has_labels.then(|| {
        marks.render_value(move |(_, marks)| {
            let nodes = marks
                .into_iter()
                .filter(|(_, label)| !label.is_empty())
                .map(|(y, label)| {
                    // The baseline goes below the tick, so that the digits are centered on it
                    let y = y + font_size * 4.0 / 11.0;
                    dom! {
                        <text x="-8" {y} font-size={font_size} text-anchor="end" fill={&fill}>
                            {label}
                        </text>
                    }
                });
            dom! { <g>{..nodes}</g> }
        })
    });
    dom! {
        <g>
            {..axis}
            {..labels}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ticks::{Ticks, nice_ticks};
    use vertigo::Computed;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    fn render(params: YAxisParams) -> String {
        let data = GraphData {
            label: Computed::from(|_| "Chart".to_string()),
            scale_x: Computed::from(|_| 500.0),
            scale_y: Computed::from(|_| 500.0),
            points: Computed::from(|_| vec![]),
        };

        log_start();
        let _el = dom! { <YAxis {&data} {params} /> };
        DomDebugFragment::from_log().to_pseudo_html()
    }

    #[test]
    fn defaults_draw_black_axis_without_labels() {
        let html = render(YAxisParams::default());
        assert!(html.contains("<path"), "{html}");
        assert!(html.contains("stroke='black'"), "{html}");
        assert!(!html.contains("<text"), "{html}");
    }

    #[test]
    fn labels_use_decimals_and_value_scale() {
        let html = render(YAxisParams {
            values: true,
            decimals: 1,
            value_scale: 10.0,
            ..Default::default()
        });
        assert!(html.contains("<path"), "{html}");
        for label in ["10.0", "8.0", "2.0", "0.0"] {
            assert!(
                html.contains(&format!(">{label}</text>")),
                "{label}: {html}"
            );
        }
    }

    #[test]
    fn divisions_set_the_labels() {
        let html = render(YAxisParams {
            values: true,
            value_scale: 60.0,
            divisions: 6,
            ..Default::default()
        });
        let labels = html.matches("<text").count();
        assert_eq!(labels, 7, "{html}");
        for label in ["60", "50", "10", "0"] {
            assert!(
                html.contains(&format!(">{label}</text>")),
                "{label}: {html}"
            );
        }
        // The axis line plus a tick at each label
        assert_eq!(html.matches(" L6,").count(), 7, "{html}");
    }

    #[test]
    fn labels_take_the_color_of_the_line_or_their_own() {
        let params = YAxisParams {
            stroke: "silver".to_string(),
            values: true,
            ..Default::default()
        };
        let html = render(params.clone());
        assert!(html.contains("fill='silver'"), "{html}");
        assert!(html.contains("font-size='11'"), "{html}");
        assert!(html.contains("y='4'"), "{html}");

        let html = render(YAxisParams {
            label_color: "gray".to_string(),
            font_size: 22.0,
            ..params
        });
        assert!(html.contains("stroke='silver'"), "{html}");
        assert!(html.contains("fill='gray'"), "{html}");
        assert!(html.contains("font-size='22'"), "{html}");
        assert!(html.contains("y='8'"), "{html}");
    }

    #[test]
    fn labels_only_drops_axis_line() {
        let html = render(YAxisParams {
            values: true,
            labels_only: true,
            ..Default::default()
        });
        assert!(!html.contains("<path"), "{html}");
        assert!(html.contains(">500</text>"), "{html}");
    }

    #[test]
    fn ticks_have_places_and_labels_of_their_own() {
        let tick = |position: f64, label: &str| Tick {
            position,
            label: label.to_string(),
        };
        let html = render(YAxisParams {
            ticks: vec![tick(0.0, "0"), tick(250.0, "2,5"), tick(501.0, "above")],
            ..Default::default()
        });
        assert_eq!(html.matches("<text").count(), 2, "{html}");
        // Measured from the bottom, as the points are
        assert!(html.contains("M0,500 L6,500 M0,250 L6,250 "), "{html}");
        assert!(html.contains(">2,5</text>"), "{html}");
        assert!(html.contains("y='254'"), "{html}");
    }

    #[test]
    fn top_tick_is_not_lost_to_floating_point_error() {
        let Ticks {
            max,
            step,
            divisions,
            ..
        } = nice_ticks(0.6, 5);
        let ticks: Vec<Tick> = (0..=divisions)
            .map(|i| {
                let value = i as f64 * step;
                Tick {
                    position: value / max * 500.0,
                    label: format!("{value:.1}"),
                }
            })
            .collect();
        assert!(ticks[divisions].position > 500.0, "{ticks:?}");

        let html = render(YAxisParams {
            ticks,
            ..Default::default()
        });
        assert_eq!(html.matches("<text").count(), divisions + 1, "{html}");
        assert!(html.contains(">0.6</text>"), "{html}");
    }
}
