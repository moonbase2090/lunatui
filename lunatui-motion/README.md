# lunatui-motion

![The motion tour: a header border draws itself in, cards arrive one after another and count up, ranked bars glide and swap places, an area chart scrolls through new samples, then a ring wipe opens a race of easing curves over flowing gradients](../docs/media/motion-tour.gif)

Motion for terminal interfaces: everything an app needs to make panels arrive one after
another, numbers count and glide, bars grow, colors flow through gradients and screens wipe
into each other, all driven by one frame clock.

- `FrameClock` keeps a fixed 60 fps grid against real elapsed time. A late frame skips grid
  slots instead of slowing the animation, so motion never drifts from the wall clock.
- `Ease` holds the curves: cubic, quart, quint, expo, sine, circ, back, elastic, bounce,
  smoothstep and an emphasized bezier for long arrivals.
- `Value` is a number that glides to each new target and keeps its speed when retargeted
  mid-flight; `Keyed` holds a set of them by key, for per-row values and row positions.
  `Animated` moves colors and rectangles the same way.
- `Stagger` schedules items that enter one after another; `BorderDraw` orders a border's cells
  so a box can draw its frame in; `slide_offset` gives the rows left in a slide-in.
- `Ramp` is a multi-stop gradient blended in `OKLab` or `OKLCH`, with `cycle` for colors that
  flow over time; `mix` fades a color against its background.
- `Wipe` is a soft-edged mask for uncovering one screen over another.
- `Series` scrolls a chart window through new samples in sub-sample steps, even when samples
  arrive faster than the scroll settles, and resamples it at any resolution with monotone
  smoothing that never overshoots the data; `blend_series` moves a chart between data sets.
- `effect` holds composable cell effects (fade, dissolve, sweep, slide, HSL shift and a
  border draw-in) that run over the grid the widgets drew, plus `wipe_between` and
  `crossfade` for screen transitions.
- `Grouped` prints count-ups with separators and fixed decimals.
- `MotionPolicy` reads `LUNATUI_REDUCED_MOTION`; reduced motion snaps every timing to its end.

```rust
use core::time::Duration;
use lunatui_motion::{Ease, FrameClock, Keyed, MotionPolicy, Ramp, Stagger, Timing};

let ms = Duration::from_millis;
let policy = MotionPolicy::new(false);
let mut clock = FrameClock::fps60();
let reveal = Stagger::new(ms(90), Timing::new(ms(420), Ease::OutCubic)).with_policy(policy);
let mut bytes = Keyed::new(Timing::new(ms(450), Ease::OutCubic).with_policy(policy)).enter_from(0.0);
let ramp = Ramp::new(&[[40, 200, 220], [140, 90, 240], [250, 80, 160]]);

let frame = clock.tick(ms(250)); // real time since start
bytes.set("used", 6.4e9, frame.time); // a new sample arrived
let shown = bytes.get(&"used", frame.time).unwrap_or_default();
let panel_alpha = reveal.progress(1, frame.time);
let bar_color = ramp.cycle(0.3, frame.time.as_secs_f32() * 0.2);
assert!(shown >= 0.0 && (0.0..=1.0).contains(&panel_alpha));
let _ = bar_color;
```

The recording above is real output from `cargo run -p lunatui --features app --example motion`,
recorded at 100x30 with asciinema and rendered by the pinned `agg`; nothing is painted over it.
One 100x40 frame of 40 eased gradient bars plus a border draw-in takes about 0.6 ms
(`cargo bench -p lunatui-motion --bench frame_budget`), well inside the 16.6 ms budget.

The crate is `no_std` with `alloc`; the default `std` feature adds `SystemFrameClock` and
`MotionPolicy::from_env`.
