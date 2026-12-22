use crate::types::GraphData;
use vertigo::{PointerEvent, Value, bind, component, computed_tuple, dom, transaction};

/// Options for [`Cursor`].
#[derive(Clone)]
pub struct CursorParams {
    /// Color of the vertical line. Default: `"gray"`.
    pub stroke: String,
    /// Color of the dot on the series. Default: `"steelblue"` (the default
    /// [`Line`](crate::Line) color).
    pub dot_color: String,
    /// Color of the ring that sets the dot apart from the line it's on: the chart's background.
    /// Default: `"white"`.
    pub surface_color: String,
}

impl Default for CursorParams {
    fn default() -> Self {
        Self {
            stroke: "gray".to_string(),
            dot_color: "steelblue".to_string(),
            surface_color: "white".to_string(),
        }
    }
}

/// Finds the point of the series nearest to the pointer, for a readout of its values.
///
/// `selected` gets the index of that point in [`GraphData::points`], whose `x` must not go down.
/// Gaps are passed over. It's `None` again once the mouse leaves the plot. The application shows
/// the values, wherever it likes, and `Cursor` draws a vertical line at the point, with a dot on
/// the series. Several charts with points at the same `x` can share one `selected`: each draws
/// its line, whichever of them the pointer is over.
///
/// It covers the plot to hear the pointer, so put it last in the
/// [`ChartContainer`](crate::ChartContainer), above the other layers. A finger moved sideways
/// selects points as the mouse does, and moved up or down it still scrolls the page.
///
/// See [`CursorParams`] for the options.
///
/// ```
/// use vertigo::{Computed, Value, dom};
/// use vertigo_graphs::{ChartContainer, Cursor, GraphData, Line};
///
/// let data = GraphData {
///     label: Computed::from(|_| "Temperature".to_string()),
///     scale_x: Computed::from(|_| 200.0),
///     scale_y: Computed::from(|_| 100.0),
///     points: Computed::from(|_| vec![(0.0, 40.0), (100.0, 60.0), (200.0, 50.0)]),
/// };
/// let selected = Value::new(None);
/// let points = data.points.clone();
/// let readout = Computed::from({
///     let selected = selected.clone();
///     move |ctx| match selected.get(ctx).and_then(|i| points.get(ctx).get(i).copied()) {
///         Some((_, y)) => format!("{} °C", y / 4.0),
///         None => "Point at the chart".to_string(),
///     }
/// });
///
/// dom! {
///     <ChartContainer data={&data} params={}>
///         <Line data={&data} params={} />
///         <Cursor data={&data} selected={&selected} params={} />
///     </ChartContainer>
///     <p>{readout}</p>
/// };
/// ```
#[component]
pub fn Cursor(data: GraphData, selected: Value<Option<usize>>, params: CursorParams) {
    let CursorParams {
        stroke,
        dot_color,
        surface_color,
    } = params;

    let point = {
        let (points, scale_x) = (data.points.clone(), data.scale_x.clone());
        bind!(selected, |event: PointerEvent| {
            if event.element_width > 0.0 {
                let nearest = transaction(|ctx| {
                    // In parts of the width as drawn, which differs from `scale_x` in a scaled SVG
                    let x = event.pointer_x / event.element_width * scale_x.get(ctx);
                    nearest_point(&points.get(ctx), x)
                });
                selected.set(nearest);
            }
        })
    };
    let leave = bind!(selected, || selected.set(None));
    // The browser took the finger over to scroll the page
    let cancel = bind!(selected, |_: PointerEvent| selected.set(None));

    let position = computed_tuple!(
        selected => &selected,
        points => &data.points,
        h => &data.scale_y
    )
    .map(|(selected, points, h)| {
        let &(x, y) = points.get(selected?)?;
        Some((x, y.is_finite().then_some(h - y)))
    });
    let hidden = |hidden: bool| hidden.then(|| "hidden".to_string());
    let line_visibility = position.map(move |position| hidden(position.is_none()));
    let transform = position.map(|position| {
        let x = position.map_or(0.0, |(x, _)| x);
        format!("translate({x} 0)")
    });
    let dot_y = position.map(|position| position.and_then(|(_, y)| y));
    let dot_visibility = dot_y.map(move |y| hidden(y.is_none()));
    let dot_y = dot_y.map(|y| y.unwrap_or(0.0));

    dom! {
        <g>
            <g transform={transform}>
                <line
                    x1="0"
                    x2="0"
                    y1="0"
                    y2={&data.scale_y}
                    {stroke}
                    stroke-width="1"
                    visibility={line_visibility}
                />
                // Half of the ring covers the edge of the dot, which leaves a radius of 4
                <circle
                    cx="0"
                    cy={dot_y}
                    r="5"
                    fill={dot_color}
                    stroke={surface_color}
                    stroke-width="2"
                    visibility={dot_visibility}
                />
            </g>
            // Chrome heeds `touch-action` only where `display` isn't `inline`, as by default
            <rect
                x="0"
                y="0"
                width={&data.scale_x}
                height={&data.scale_y}
                fill="transparent"
                style="display: block; touch-action: pan-y"
                on_pointer_down={point.clone()}
                on_pointer_move={point}
                on_pointer_cancel={cancel}
                on_mouse_leave={leave}
            />
        </g>
    }
}

/// The index of the point nearest to `x`, of those that are not a gap. `points` go from left to
/// right.
fn nearest_point(points: &[(f64, f64)], x: f64) -> Option<usize> {
    let right = points.partition_point(|&(point_x, _)| point_x < x);
    let has_value = |&i: &usize| points[i].1.is_finite();
    let before = (0..right).rev().find(has_value);
    let after = (right..points.len()).find(has_value);
    match (before, after) {
        (Some(before), Some(after)) => {
            let is_before = x - points[before].0 <= points[after].0 - x;
            Some(if is_before { before } else { after })
        }
        (before, after) => before.or(after),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertigo::Computed;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    const GAP: f64 = f64::NAN;

    #[test]
    fn nearest_point_is_on_either_side() {
        let points = [(0.0, 1.0), (10.0, 2.0), (20.0, 3.0)];
        for (x, expected) in [
            (-50.0, 0),
            (0.0, 0),
            (4.9, 0),
            (5.1, 1),
            (10.0, 1),
            (14.0, 1),
            (16.0, 2),
            (99.0, 2),
        ] {
            assert_eq!(nearest_point(&points, x), Some(expected), "{x}");
        }
    }

    #[test]
    fn gaps_are_passed_over() {
        let points = [
            (0.0, GAP),
            (10.0, 2.0),
            (20.0, GAP),
            (30.0, GAP),
            (40.0, 5.0),
            (50.0, GAP),
        ];
        for (x, expected) in [
            (0.0, 1),
            (20.0, 1),
            (24.0, 1),
            (26.0, 4),
            (30.0, 4),
            (50.0, 4),
        ] {
            assert_eq!(nearest_point(&points, x), Some(expected), "{x}");
        }
        assert_eq!(nearest_point(&[(0.0, GAP), (1.0, GAP)], 0.5), None);
        assert_eq!(nearest_point(&[], 0.5), None);
    }

    fn render(selected: Option<usize>) -> String {
        let data = GraphData {
            label: Computed::from(|_| "Chart".to_string()),
            scale_x: Computed::from(|_| 200.0),
            scale_y: Computed::from(|_| 100.0),
            points: Computed::from(|_| vec![(0.0, 40.0), (100.0, 60.0), (200.0, GAP)]),
        };
        let selected = Value::new(selected);

        log_start();
        let _el = dom! { <Cursor {&data} {&selected} params={} /> };
        DomDebugFragment::from_log().to_pseudo_html()
    }

    #[test]
    fn nothing_shows_until_a_point_is_selected() {
        // The second is of a longer series than this one, in another chart
        for selected in [None, Some(7)] {
            let html = render(selected);
            assert_eq!(html.matches("visibility='hidden'").count(), 2, "{html}");
        }
    }

    #[test]
    fn line_and_dot_are_at_the_selected_point() {
        let html = render(Some(1));
        assert!(!html.contains("visibility="), "{html}");
        assert!(html.contains("transform='translate(100 0)'"), "{html}");
        assert!(html.contains("cy='40'"), "{html}");
    }

    #[test]
    fn gap_selected_in_another_chart_has_a_line_and_no_dot() {
        let html = render(Some(2));
        let circle = html.find("<circle").unwrap();
        assert!(!html[..circle].contains("visibility="), "{html}");
        assert!(html[circle..].contains("visibility='hidden'"), "{html}");
        assert!(html.contains("transform='translate(200 0)'"), "{html}");
    }
}
