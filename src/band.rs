use crate::types::GraphData;
use vertigo::{Computed, component, computed_tuple, dom};

/// Options for [`Band`].
#[derive(Clone)]
pub struct BandParams {
    /// Fill color. Default: `"steelblue"` (the default [`Line`](crate::Line) color).
    pub fill: String,
    /// How opaque the fill is, from 0 to 1. Default: `0.15`, for a wash behind a line.
    pub opacity: f64,
}

impl Default for BandParams {
    fn default() -> Self {
        Self {
            fill: "steelblue".to_string(),
            opacity: 0.15,
        }
    }
}

/// Renders the area between a low and a high value of each point, f. ex. between the minimum and
/// the maximum behind a [`Line`](crate::Line) of averages.
///
/// `band` has the points as `(x, low, high)`, in the coordinates of [`GraphData::points`]. A point
/// with `f64::NAN` for its `low` or `high` is a gap, and the area breaks there. A point between
/// two gaps is as wide as a line. Of `data` it takes the height only.
///
/// See [`BandParams`] for the options.
///
/// ```
/// use vertigo::{Computed, dom};
/// use vertigo_graphs::{Band, ChartContainer, GraphData, Line};
///
/// let average = GraphData {
///     label: Computed::from(|_| "Average with minimum and maximum".to_string()),
///     scale_x: Computed::from(|_| 200.0),
///     scale_y: Computed::from(|_| 100.0),
///     points: Computed::from(|_| vec![(0.0, 40.0), (100.0, 60.0), (200.0, 50.0)]),
/// };
/// let range = Computed::from(|_| vec![(0.0, 20.0, 70.0), (100.0, 50.0, 90.0), (200.0, 10.0, 60.0)]);
///
/// dom! {
///     <ChartContainer data={&average} params={}>
///         <Band data={&average} band={range} params={} />
///         <Line data={&average} params={} />
///     </ChartContainer>
/// };
/// ```
#[component]
pub fn Band(data: GraphData, band: Computed<Vec<(f64, f64, f64)>>, params: BandParams) {
    let BandParams { fill, opacity } = params;
    let d = computed_tuple!(band => &band, h => &data.scale_y)
        .map(|(band, h)| build_band_path(&band, h));
    dom! {
        <path d={d} fill={fill} fill-opacity={opacity} stroke="none" />
    }
}

fn build_band_path(band: &[(f64, f64, f64)], h: f64) -> String {
    let areas: Vec<String> = band
        .split(|(x, low, high)| !x.is_finite() || !low.is_finite() || !high.is_finite())
        .filter(|run| !run.is_empty())
        .map(|run| match *run {
            // As wide as the dot a line draws there
            [(x, low, high)] => build_area_path(&[(x - 1.0, low, high), (x + 1.0, low, high)], h),
            _ => build_area_path(run, h),
        })
        .collect();
    areas.join(" ")
}

/// The path along the high values and back along the low ones, of points with no gap between them.
fn build_area_path(run: &[(f64, f64, f64)], h: f64) -> String {
    let high = run.iter().map(|&(x, _, high)| (x, high));
    let low = run.iter().rev().map(|&(x, low, _)| (x, low));
    let mut s = String::new();
    for (i, (x, y)) in high.chain(low).enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        s.push_str(&format!("{command}{x},{} ", h - y));
    }
    s.push('Z');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    #[test]
    fn area_goes_along_the_high_values_and_back_along_the_low_ones() {
        let band = [(0.0, 1.0, 5.0), (10.0, 2.0, 8.0), (20.0, 0.0, 6.0)];
        assert_eq!(
            build_band_path(&band, 10.0),
            "M0,5 L10,2 L20,4 L20,10 L10,8 L0,9 Z"
        );
    }

    #[test]
    fn area_breaks_at_a_gap() {
        let band = [
            (0.0, 1.0, 5.0),
            (10.0, 2.0, 8.0),
            (20.0, f64::NAN, f64::NAN),
            (30.0, 3.0, 4.0),
            (40.0, 1.0, f64::NAN),
        ];
        assert_eq!(
            build_band_path(&band, 10.0),
            "M0,5 L10,2 L10,8 L0,9 Z M29,6 L31,6 L31,7 L29,7 Z"
        );
    }

    #[test]
    fn no_points_give_an_empty_path() {
        assert_eq!(build_band_path(&[], 10.0), "");
        assert_eq!(build_band_path(&[(0.0, f64::NAN, f64::NAN)], 10.0), "");
    }

    #[test]
    fn params_set_the_fill() {
        let data = GraphData {
            label: Computed::from(|_| String::new()),
            scale_x: Computed::from(|_| 10.0),
            scale_y: Computed::from(|_| 10.0),
            points: Computed::from(|_| vec![]),
        };
        let band = Computed::from(|_| vec![(0.0, 1.0, 5.0), (10.0, 2.0, 8.0)]);
        let params = BandParams {
            fill: "teal".to_string(),
            opacity: 0.5,
        };

        log_start();
        let _el = dom! { <Band {&data} {band} {params} /> };

        let html = DomDebugFragment::from_log().to_pseudo_html();
        assert!(html.contains("d='M0,5 L10,2 L10,8 L0,9 Z'"), "{html}");
        assert!(html.contains("fill='teal'"), "{html}");
        assert!(html.contains("fill-opacity='0.5'"), "{html}");
    }
}
