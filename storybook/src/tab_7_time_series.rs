use vertigo::{Computed, DomNode, ResizeEvent, Value, bind, css, dom, get_driver};
use vertigo_graphs::{
    Band, BandParams, ChartContainer, ChartContainerParams, Cursor, CursorParams, GraphData, Grid,
    GridParams, Line, LineParams, LocalTime, ReferenceLine, ReferenceLineParams, Tick, Ticks,
    XAxis, XAxisParams, YAxis, YAxisParams, nice_ticks, time_ticks,
};

/// Seconds between two points
const STEP: i64 = 300;
const POINTS: i64 = 24 * 3600 / STEP;

const HEIGHT: f64 = 160.0;
const PADDING_X: f64 = 45.0;
const PADDING_Y: f64 = 22.0;

/// What was measured in one step, in Mbit/s
#[derive(Clone, Copy, PartialEq)]
struct Speed {
    min: f64,
    avg: f64,
    max: f64,
}

#[derive(Clone)]
struct Series {
    name: &'static str,
    color: &'static str,
    limit: f64,
    /// `None` where nothing was measured
    speeds: Vec<Option<Speed>>,
}

impl Series {
    fn new(name: &'static str, color: &'static str, limit: f64, seed: f64) -> Self {
        let wave = |i: i64, length: f64| (i as f64 / length + seed).sin();
        let speeds = (0..POINTS)
            .map(|i| {
                // An hour without data, with a single point in the middle of it
                if (180..192).contains(&i) && i != 186 {
                    return None;
                }
                let avg = limit * (0.45 + 0.25 * wave(i, 40.0) + 0.1 * wave(i, 5.0));
                let spread = limit * (0.12 + 0.08 * wave(i, 11.0));
                Some(Speed {
                    min: (avg - spread).max(0.0),
                    avg,
                    max: (avg + spread).min(limit),
                })
            })
            .collect();
        Self {
            name,
            color,
            limit,
            speeds,
        }
    }

    fn readout(&self, index: usize) -> String {
        match self.speeds.get(index) {
            Some(Some(Speed { min, avg, max })) => {
                format!("{}: {avg:.1} Mbit/s ({min:.1}–{max:.1})", self.name)
            }
            _ => format!("{}: no data", self.name),
        }
    }
}

pub fn render() -> DomNode {
    let from = (get_driver().utc_now() as i64 / 1000 / STEP - POINTS) * STEP;
    let utc_offset = get_driver().timezone_offset();

    // The width of the plots follows the width of the page
    let width = Value::new(900.0);
    let on_resize = bind!(width, |event: ResizeEvent| {
        width.set((event.width - 2.0 * PADDING_X - 2.0).max(200.0));
    });

    let series = [
        Series::new("Download", "#257de0", 50.0, 0.0),
        Series::new("Upload", "#f47230", 10.0, 2.0),
    ];
    let selected = Value::new(None);

    let readout = selected.map({
        let series = series.clone();
        move |selected: Option<usize>| {
            let Some(index) = selected else {
                return "Point at a chart".to_string();
            };
            let time = LocalTime::new(from + index as i64 * STEP, utc_offset);
            let speeds: Vec<String> = series.iter().map(|series| series.readout(index)).collect();
            format!("{}:{:02} – {}", time.hour, time.minute, speeds.join(", "))
        }
    });

    let charts = series.map(|series| {
        let axis = time_axis(from, utc_offset, &width);
        chart(series, &width, &axis, &selected)
    });

    dom! {
        <div {on_resize} css={css!{"font-family: sans-serif;"}}>
            <p id="readout">{readout}</p>
            {..charts}
        </div>
    }
}

/// Round hours, as many as there is room for
fn time_axis(from: i64, utc_offset: i32, width: &Value<f64>) -> Computed<Vec<Tick>> {
    let span = (POINTS - 1) * STEP;
    width.map(move |width| {
        time_ticks(from, from + span, (width / 70.0) as usize, |_| utc_offset)
            .ticks
            .into_iter()
            .map(|tick| {
                let LocalTime {
                    month,
                    day,
                    hour,
                    minute,
                    ..
                } = tick.local;
                Tick {
                    position: (tick.time - from) as f64 / span as f64 * width,
                    label: match (hour, minute) {
                        (0, 0) => format!("{day}.{month:02}"),
                        _ => format!("{hour}:{minute:02}"),
                    },
                }
            })
            .collect()
    })
}

fn chart(
    series: Series,
    width: &Value<f64>,
    axis: &Computed<Vec<Tick>>,
    selected: &Value<Option<usize>>,
) -> DomNode {
    let Series {
        name,
        color,
        limit,
        speeds,
    } = series;
    let Ticks {
        max,
        divisions,
        decimals,
        ..
    } = nice_ticks(limit * 1.1, 4);

    let to_y = move |speed: f64| speed / max * HEIGHT;
    let x = move |i: usize, width: f64| i as f64 / (POINTS - 1) as f64 * width;
    let points = width.map({
        let speeds = speeds.clone();
        move |width| {
            let y = |speed: &Option<Speed>| speed.map_or(f64::NAN, |speed| to_y(speed.avg));
            let points = speeds.iter().enumerate();
            points.map(|(i, speed)| (x(i, width), y(speed))).collect()
        }
    });
    let band = width.map(move |width| {
        let range = |speed: &Option<Speed>| match speed {
            Some(Speed { min, max, .. }) => (to_y(*min), to_y(*max)),
            None => (f64::NAN, f64::NAN),
        };
        let points = speeds.iter().map(range).enumerate();
        points
            .map(|(i, (low, high))| (x(i, width), low, high))
            .collect()
    });
    let data = GraphData {
        label: Computed::from(move |_| format!("{name} [Mbit/s]")),
        scale_x: width.to_computed(),
        scale_y: Computed::from(|_| HEIGHT),
        points,
    };

    let container = ChartContainerParams {
        padding_x: PADDING_X,
        padding_y: PADDING_Y,
        border: "none".into(),
        ..Default::default()
    };
    // Below the lines, and rendered anew when the width changes the ticks
    let axes = axis.render_value({
        let data = data.clone();
        move |ticks| {
            let grid = GridParams {
                stroke: "#e7e7e7".into(),
                y_divisions: divisions,
                x_positions: ticks.iter().map(|tick| tick.position).collect(),
                ..Default::default()
            };
            let x_axis = XAxisParams {
                stroke: "#c2c2c2".into(),
                ticks,
                label_color: "#666666".into(),
                ..Default::default()
            };
            let y_axis = YAxisParams {
                values: true,
                labels_only: true,
                decimals,
                divisions,
                value_scale: max,
                label_color: "#666666".into(),
                ..Default::default()
            };
            dom! {
                <g>
                    <Grid {&data} params={grid} />
                    <XAxis {&data} params={x_axis} />
                    <YAxis {&data} params={y_axis} />
                </g>
            }
        }
    });
    let band_params = BandParams {
        fill: color.into(),
        ..Default::default()
    };
    let limit_params = ReferenceLineParams {
        stroke: "#666666".into(),
        label: format!("limit {limit} Mbit/s"),
        ..Default::default()
    };
    let line = LineParams {
        color: color.into(),
        ..Default::default()
    };
    let cursor = CursorParams {
        dot_color: color.into(),
        ..Default::default()
    };
    let limit = Computed::from(move |_| to_y(limit));

    dom! {
        <ChartContainer {&data} params={container}>
            {axes}
            <Band {&data} {band} params={band_params} />
            <ReferenceLine {&data} y={limit} params={limit_params} />
            <Line {&data} params={line} />
            <Cursor {&data} selected={selected.clone()} params={cursor} />
        </ChartContainer>
    }
}
