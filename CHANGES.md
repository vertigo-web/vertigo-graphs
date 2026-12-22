<!-- markdownlint-configure-file { "no-duplicate-heading": { "siblings_only": true } } -->

<!-- markdownlint-disable-next-line first-line-h1 -->
## Unreleased

### Added

* `Graph` component
* `GraphData` - data shared by all chart components
* Building blocks for composed charts: `ChartContainer`, `Grid`, `XAxis`, `YAxis`, `Line`, `Bar`, `FillGradient`,
  `Legend` and `Tooltip`
* `nice_ticks` - round tick values for an axis (steps of 1, 2 or 5 × 10ⁿ), for the `divisions`, `value_scale`
  and `decimals` of `YAxisParams` and the `y_divisions` of `GridParams`
* Gaps in a series: a point of `GraphData::points` whose `y` is `f64::NAN` breaks lines and areas instead of
  joining the points around it, and a point between two gaps is drawn as a dot
* `Band` - the area between a low and a high value of each point, f. ex. the minimum and the maximum behind a line of
  averages
* `XAxisParams::ticks` and `YAxisParams::ticks` - `Tick`s at places of their own with labels next to the axis, f. ex.
  of time, and `GridParams::x_positions` for the vertical lines at them
* `label_color` and `font_size` of `XAxisParams` and `YAxisParams`
* `time_ticks` - round local times for the ticks of a time axis, also where the clock is put forward or back, as
  `LocalTime`s for the application to write in its own language
* `Cursor` - finds the point of a series nearest to the pointer, for a readout of its values, and marks it with
  a line and a dot, in several charts at once if they share its `selected`
* `ReferenceLine` - a dashed line at a given value, f. ex. a limit, with a label
* `ChartContainerParams::border`, and no title in a `ChartContainer` whose `label` is empty
