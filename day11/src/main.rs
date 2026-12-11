// Day 11 solution, the accumulator program
use std::{cmp::Ordering, rc::Rc};

use gpui::{
    Action, AnimationExt, App, Bounds, Context, Div, FocusHandle, KeyBinding, PathBuilder, ScrollStrategy,
    SharedString, SpringAnimation, SpringConfig, UniformListScrollHandle, Window, WindowBounds,
    WindowOptions, actions, canvas, div, point, prelude::*, px, relative, rgb, size, uniform_list,
};
use gpui_platform::application;

const BG: u32 = 0x16181d;
const LINE: u32 = 0x2b2f38;
const ROW: u32 = 0x232733;
const FG: u32 = 0xd8dce4;
const DIM: u32 = 0x6c7386;
const ACC: u32 = 0xe0a458;
const MIRROR: u32 = 0x7aa2f7;
const GATE: u32 = 0x9ece6a;

/// Start items reachable with keys 1-4.
const STARTS: [i64; 4] = [2026, 2027, 0, 1_000_000_000_000];

actions!(day11, [Step, Back, RunAll, Reset, ToggleBounce, FrameStats]);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = day11, no_json)]
struct SetStart(usize);

enum Op {
    Add,     // acc = acc + x
    Reflect, // acc = x - acc
}

struct Instr {
    op: Op,
    x: i64,
    cond: Option<(Ordering, i64)>,
    text: SharedString,
}

impl Instr {
    fn parse(line: &str) -> Self {
        let t: Vec<&str> = line.split_whitespace().collect();
        let num = |s: &str| s.parse::<i64>().unwrap_or_else(|e| panic!("{line}: {e}"));
        let (op, x) = if t[2] == "acc" { (Op::Add, num(t[4])) } else { (Op::Reflect, num(t[2])) };
        let cond = t.get(7).map(|c| (if *c == "<" { Ordering::Less } else { Ordering::Greater }, num(t[8])));
        Self { op, x, cond, text: line.to_string().into() }
    }

    fn runs(&self, acc: i64) -> bool {
        self.cond.is_none_or(|(ord, y)| acc.cmp(&y) == ord)
    }

    fn apply(&self, acc: i64) -> i64 {
        match self.op {
            _ if !self.runs(acc) => acc,
            Op::Add => acc + self.x,
            Op::Reflect => self.x - acc,
        }
    }
}

fn run(program: &[Instr], start: i64) -> Rc<[i64]> {
    let mut acc = start;
    std::iter::once(start).chain(program.iter().map(|ins| { acc = ins.apply(acc); acc })).collect()
}

fn symlog(v: f64) -> f64 {
    v.signum() * (1.0 + v.abs()).log10()
}

fn hline(y: f32, color: u32, label: impl Into<SharedString>) -> Div {
    div().absolute().left_0().right_0().top(relative(y)).border_t_1().border_color(rgb(color)).child(
        div().absolute().bottom_0().left_1().whitespace_nowrap().text_xs().text_color(rgb(color)).child(label.into()),
    )
}

struct Day11 {
    program: Rc<[Instr]>,
    start: usize,
    trace: Rc<[i64]>,
    pc: usize,
    bouncy: bool,
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
}

impl Day11 {
    fn go(&mut self, pc: usize, cx: &mut Context<Self>) {
        self.pc = pc.min(self.program.len());
        self.scroll_handle.scroll_to_item(self.pc.saturating_sub(1), ScrollStrategy::Center);
        cx.notify();
    }

    /// The funnel chart
    fn chart(&self) -> impl IntoElement {
        let (program, trace) = (self.program.clone(), self.trace.clone());
        let n = program.len();
        let smax = trace
            .iter()
            .copied()
            .chain(program.iter().filter_map(|ins| ins.cond.map(|(_, g)| g)))
            .map(|v| symlog(v as f64).abs())
            .fold(1.0, f64::max);
        let y = move |v: f64| (0.5 - 0.45 * symlog(v) / smax) as f32;
        let spring = SpringConfig::new(170.0, if self.bouncy { 8.0 } else { 26.0 }, 1.0);
        let last = self.pc.checked_sub(1).map(|i| &self.program[i]);

        div()
            .relative()
            .h(px(320.))
            .mx_3()
            .my_2()
            .overflow_hidden()
            .children([12, 8, 4, 0, -4, -8, -12].map(|k: i32| {
                let label = if k == 0 { "0".to_string() } else { format!("{}1e{}", if k < 0 { "-" } else { "" }, k.abs()) };
                hline(y(k.signum() as f64 * 10f64.powi(k.abs())), LINE, label)
            }))
            .when_some(last, |this, ins| {
                this.when_some(ins.cond, |this, (ord, g)| {
                    let cmp = if ord == Ordering::Less { "<" } else { ">" };
                    this.child(hline(y(g as f64), GATE, format!("runs only if acc {cmp} {g}")))
                })
                .when(matches!(ins.op, Op::Reflect), |this| {
                    let x = ins.x;
                    this.child(hline(y(x as f64 / 2.0), MIRROR, format!("{x} - acc flips acc across {}", x as f64 / 2.0)))
                })
            })
            .with_spring(
                "time",
                SpringAnimation::new(spring).to(self.pc as f32).with_epsilon(0.001),
                move |this, t| {
                    let t = t.clamp(0.0, n as f32);
                    let at = {
                        let trace = trace.clone();
                        move |i: usize, f: f32| {
                            let (a, b) = (y(trace[i] as f64), y(trace[i + 1] as f64));
                            ((i as f32 + f) / n as f32, a + (b - a) * f)
                        }
                    };
                    let (dot_x, dot_y) = at((t as usize).min(n - 1), t - (t as usize).min(n - 1) as f32);
                    this.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let pt = |(x, y): (f32, f32)| point(bounds.left() + bounds.size.width * x, bounds.top() + bounds.size.height * y);
                                for (color, taken) in [(FG, true), (DIM, false)] {
                                    let mut path = PathBuilder::stroke(px(1.5));
                                    for i in (0..n).filter(|&i| (i as f32) < t && program[i].runs(trace[i]) == taken) {
                                        path.move_to(pt(at(i, 0.0)));
                                        path.line_to(pt(at(i, (t - i as f32).min(1.0))));
                                    }
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, rgb(color));
                                    }
                                }
                            },
                        )
                        .size_full(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(dot_x))
                            .top(relative(dot_y))
                            .size(px(11.))
                            .ml(px(-5.5))
                            .mt(px(-5.5))
                            .rounded_full()
                            .bg(rgb(ACC)),
                    )
                },
            )
    }
}

impl Render for Day11 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.program.len();
        let location = if self.pc == n { self.trace[n].to_string() } else { "—".into() };

        div()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &Step, _, cx| this.go(this.pc + 1, cx)))
            .on_action(cx.listener(|this, _: &Back, _, cx| this.go(this.pc.saturating_sub(1), cx)))
            .on_action(cx.listener(|this, _: &RunAll, _, cx| this.go(usize::MAX, cx)))
            .on_action(cx.listener(|this, _: &Reset, _, cx| this.go(0, cx)))
            .on_action(cx.listener(|this, _: &ToggleBounce, _, cx| {
                this.bouncy = !this.bouncy;
                cx.notify();
            }))
            .on_action(cx.listener(|_, _: &FrameStats, window, _| window.cycle_debug_frame_overlay_mode()))
            .on_action(cx.listener(|this, SetStart(ix): &SetStart, _, cx| {
                this.start = *ix;
                this.trace = run(&this.program, STARTS[*ix]);
                this.go(0, cx);
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(FG))
            .font_family("Consolas")
            .text_sm()
            .child(
                div().flex().justify_between().px_3().py_2().border_b_1().border_color(rgb(LINE))
                    .child("Day 11 · Sprawling Warehouse")
                    .child(format!("item {} → location {location}", STARTS[self.start])),
            )
            .child(self.chart())
            .child(div().px_3().py_1().border_t_1().border_color(rgb(LINE)).child(match self.pc.checked_sub(1) {
                None => format!("acc starts at item {}; space runs the first instruction", STARTS[self.start]),
                Some(i) => {
                    let (a, b) = (self.trace[i], self.trace[i + 1]);
                    let effect = if self.program[i].runs(a) { format!("{a} → {b}") } else { format!("{a} fails the condition, acc stays") };
                    format!("{}: {}    {effect}", i + 1, self.program[i].text)
                }
            }))
            .child(
                uniform_list(
                    "program",
                    n,
                    cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                        range
                            .map(|ix| {
                                let ins = &this.program[ix];
                                let done = ix < this.pc;
                                let skipped = done && !ins.runs(this.trace[ix]);
                                div()
                                    .id(ix)
                                    .flex()
                                    .w_full()
                                    .gap_4()
                                    .px_3()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| this.go(ix + 1, cx)))
                                    .when(ix == this.pc.saturating_sub(1), |d| d.bg(rgb(ROW)))
                                    .when(skipped, |d| d.text_color(rgb(DIM)))
                                    .child(div().w(px(32.)).text_right().child((ix + 1).to_string()))
                                    .child(div().flex_1().child(ins.text.clone()))
                                    .when(done, |d| {
                                        d.child(if skipped { "skipped".into() } else { this.trace[ix + 1].to_string() })
                                    })
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.scroll_handle)
                .flex_1()
                .border_t_1()
                .border_color(rgb(LINE)),
            )
            .child(
                div().px_3().py_2().border_t_1().border_color(rgb(LINE)).text_color(rgb(DIM)).child(format!(
                    "{}/{n} · space step · shift-space back · enter run · r reset · 1-4 start · f frame stats · d {}",
                    self.pc,
                    if self.bouncy { "bouncy" } else { "calm" }
                )),
            )
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let program: Rc<[Instr]> = input.lines().map(Instr::parse).collect();
    let trace = run(&program, STARTS[0]);
    println!("part 1: {}", trace[program.len()]);

    application().run(move |cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("space", Step, None),
            KeyBinding::new("shift-space", Back, None),
            KeyBinding::new("enter", RunAll, None),
            KeyBinding::new("r", Reset, None),
            KeyBinding::new("d", ToggleBounce, None),
            KeyBinding::new("f", FrameStats, None),
            KeyBinding::new("1", SetStart(0), None),
            KeyBinding::new("2", SetStart(1), None),
            KeyBinding::new("3", SetStart(2), None),
            KeyBinding::new("4", SetStart(3), None),
        ]);
        let bounds = Bounds::centered(None, size(px(1000.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let focus_handle = cx.focus_handle();
                    window.focus(&focus_handle, cx);
                    Day11 {
                        program,
                        start: 0,
                        trace,
                        pc: 0,
                        bouncy: false,
                        focus_handle,
                        scroll_handle: UniformListScrollHandle::new(),
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[test]
fn example() {
    let program: Vec<Instr> = include_str!("../example.txt").lines().map(Instr::parse).collect();
    assert_eq!(run(&program, 2026)[program.len()], 3545);
}
