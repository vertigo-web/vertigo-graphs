use crate::types::{GraphData, is_within};
use vertigo::{Computed, component, computed_tuple, dom};

/// Options for [`ReferenceLine`].
#[derive(Clone)]
pub struct ReferenceLineParams {
    /// Line color. Default: `"gray"`.
    pub stroke: String,
    /// Name and value of the line, at its right end: above it, or below when it's too close to
    /// the top of the plot. Default: empty, for none.
    pub label: String,
    /// Color of the label. Default: empty, for the color of the line.
    pub label_color: String,
    /// Font size of the label. Default: `11.0`.
    pub font_size: f64,
}

impl Default for ReferenceLineParams {
    fn default() -> Self {
        Self {
            stroke: "gray".to_string(),
            label: String::new(),
            label_color: String::new(),
            font_size: 11.0,
        }
    }
}

/// Renders a dashed line across the plot at a given value, f. ex. a limit or a target.
///
/// `y` is in the coordinates of [`GraphData::points`]. A value off the scale, above it or below 0,
/// has no line, and neither has `f64::NAN`.
///
/// See [`ReferenceLineParams`] for the options.
#[component]
pub fn ReferenceLine(data: GraphData, y: Computed<f64>, params: ReferenceLineParams) {
    let ReferenceLineParams {
        stroke,
        label,
        label_color,
        font_size,
    } = params;
    let fill = if label_color.is_empty() {
        stroke.clone()
    } else {
        label_color
    };
    computed_tuple!(y => &y, w => &data.scale_x, h => &data.scale_y).render_value_option(
        move |(y, w, h)| {
            if !is_within(y, h) {
                return None;
            }
            let line_y = h - y;
            let line = dom! {
                <path
                    d={format!("M0,{line_y} L{w},{line_y}")}
                    fill="none"
                    stroke={&stroke}
                    stroke-width="1.5"
                    stroke-dasharray="6 4"
                />
            };
            if label.is_empty() {
                return Some(line);
            }
            let above = line_y - 4.0;
            let label_y = if above >= font_size {
                above
            } else {
                line_y + font_size + 2.0
            };
            Some(dom! {
                <g>
                    {line}
                    <text x={w} y={label_y} font-size={font_size} text-anchor="end" fill={&fill}>
                        {&label}
                    </text>
                </g>
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    fn render(y: f64, params: ReferenceLineParams) -> String {
        let data = GraphData {
            label: Computed::from(|_| "Chart".to_string()),
            scale_x: Computed::from(|_| 500.0),
            scale_y: Computed::from(|_| 200.0),
            points: Computed::from(|_| vec![]),
        };
        let y = Computed::from(move |_| y);

        log_start();
        let _el = dom! { <g><ReferenceLine {&data} {y} {params} /></g> };
        DomDebugFragment::from_log().to_pseudo_html()
    }

    fn labelled() -> ReferenceLineParams {
        ReferenceLineParams {
            label: "limit 50".to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn line_goes_across_the_plot() {
        let html = render(50.0, ReferenceLineParams::default());
        assert!(html.contains("d='M0,150 L500,150'"), "{html}");
        assert!(html.contains("stroke-dasharray='6 4'"), "{html}");
        assert!(!html.contains("<text"), "{html}");
    }

    #[test]
    fn label_is_above_the_line_unless_there_is_no_room() {
        let html = render(50.0, labelled());
        assert!(html.contains(">limit 50</text>"), "{html}");
        assert!(html.contains("x='500'"), "{html}");
        assert!(html.contains("y='146'"), "{html}");

        let html = render(190.0, labelled());
        assert!(html.contains("d='M0,10 L500,10'"), "{html}");
        assert!(html.contains("y='23'"), "{html}");
    }

    #[test]
    fn values_off_the_scale_have_no_line() {
        for y in [200.1, -1.0, f64::NAN, f64::INFINITY] {
            let html = render(y, labelled());
            assert!(!html.contains("<path"), "{y}: {html}");
            assert!(!html.contains("<text"), "{y}: {html}");
        }
        assert!(render(200.0, labelled()).contains("<path"));
        assert!(render(0.0, labelled()).contains("<path"));
    }

    #[test]
    fn label_takes_the_color_of_the_line_or_its_own() {
        let params = ReferenceLineParams {
            stroke: "silver".to_string(),
            ..labelled()
        };
        let html = render(50.0, params.clone());
        assert!(html.contains("fill='silver'"), "{html}");

        let html = render(
            50.0,
            ReferenceLineParams {
                label_color: "black".to_string(),
                font_size: 13.0,
                ..params
            },
        );
        assert!(html.contains("stroke='silver'"), "{html}");
        assert!(html.contains("fill='black'"), "{html}");
        assert!(html.contains("font-size='13'"), "{html}");
    }
}
