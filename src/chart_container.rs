use crate::types::GraphData;
use vertigo::{DomNode, component, computed_tuple, dom};

/// Options for [`ChartContainer`].
#[derive(Clone)]
pub struct ChartContainerParams {
    /// Extra horizontal space added on each side of the SVG viewBox so edge elements
    /// (e.g. wide bars, Y axis labels) are not clipped. The SVG element widens by the
    /// same amount, so the chart keeps its 1:1 scale. Default: `0.0`.
    pub padding_x: f64,
    /// Extra vertical space added above and below the SVG viewBox so edge elements
    /// (e.g. top and bottom Y axis labels) are not clipped. The SVG element grows by the
    /// same amount. Default: `0.0`.
    pub padding_y: f64,
    /// CSS background value. Default: empty, for no background.
    pub background: String,
    /// CSS border value, f. ex. `none`. Default: empty, for `1px solid #ccc`.
    pub border: String,
}

impl ChartContainerParams {
    /// The defaults as a constant, so [`ChartContainer`] can declare them for `{..}`.
    pub const DEFAULT: Self = Self {
        padding_x: 0.0,
        padding_y: 0.0,
        background: String::new(),
        border: String::new(),
    };
}

impl Default for ChartContainerParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Root wrapper that renders the chart title, unless it's empty, and SVG viewport.
///
/// `children` are the chart layer components (Grid, Axes, Line, Bar, …).
/// See [`ChartContainerParams`] for the options. `params={}` gives the defaults; where
/// vertigo supports default props (nightly, `#![feature(default_field_values)]` in the crate
/// using it), `params` can also be left out with `{..}`.
#[component]
pub fn ChartContainer(
    data: GraphData,
    children: Vec<DomNode>,
    #[default = ChartContainerParams::DEFAULT] params: ChartContainerParams,
) {
    let ChartContainerParams {
        padding_x,
        padding_y,
        background,
        border,
    } = params;
    let width = data.scale_x.map(move |w| w + 2.0 * padding_x);
    let height = data.scale_y.map(move |h| h + 2.0 * padding_y);
    let view_box = computed_tuple!(w => &data.scale_x, h => &data.scale_y).map(move |(w, h)| {
        format!(
            "{} {} {} {}",
            -padding_x,
            -padding_y,
            w + 2.0 * padding_x,
            h + 2.0 * padding_y
        )
    });
    let border = if border.is_empty() {
        "1px solid #ccc"
    } else {
        &border
    };
    let style = if background.is_empty() {
        format!("border: {border}")
    } else {
        format!("border: {border}; background: {background}")
    };
    let title = data
        .label
        .render_value_option(|label| (!label.is_empty()).then(|| dom! { <p>{label}</p> }));
    dom! {
        <div>
            {title}
            <svg width={width} height={height} viewBox={view_box} style={style}>
                {..children}
            </svg>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertigo::Computed;
    use vertigo::dev::inspect::{DomDebugFragment, log_start};

    fn render(label: &'static str, params: ChartContainerParams) -> String {
        let data = GraphData {
            label: Computed::from(move |_| label.to_string()),
            scale_x: Computed::from(|_| 500.0),
            scale_y: Computed::from(|_| 400.0),
            points: Computed::from(|_| vec![]),
        };

        log_start();
        let _el = dom! {
            <ChartContainer {&data} {params}>
                <g />
            </ChartContainer>
        };
        DomDebugFragment::from_log().to_pseudo_html()
    }

    #[test]
    fn padding_grows_svg_to_match_view_box() {
        let params = ChartContainerParams {
            padding_x: 50.0,
            padding_y: 10.0,
            ..Default::default()
        };
        let html = render("Chart", params);
        assert!(html.contains("viewBox='-50 -10 600 420'"), "{html}");
        assert!(html.contains("width='600'"), "{html}");
        assert!(html.contains("height='420'"), "{html}");
    }

    #[test]
    fn border_and_background_are_in_the_style() {
        let html = render("Chart", ChartContainerParams::default());
        assert!(html.contains("style='border: 1px solid #ccc'"), "{html}");

        let params = ChartContainerParams {
            background: "white".to_string(),
            border: "none".to_string(),
            ..Default::default()
        };
        let html = render("Chart", params);
        assert!(
            html.contains("style='border: none; background: white'"),
            "{html}"
        );
    }

    #[test]
    fn empty_label_has_no_paragraph() {
        let html = render("Chart", ChartContainerParams::default());
        assert!(html.contains("<p>Chart</p>"), "{html}");
        let html = render("", ChartContainerParams::default());
        assert!(!html.contains("<p"), "{html}");
    }
}
