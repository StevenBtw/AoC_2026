// Day 11 solution, the accumulator program
mod text_input;

use std::{cmp::Ordering, f32::consts::TAU, path::PathBuf, rc::Rc, time::{Duration, Instant}};

use gpui::{
    AnimationExt, App, Bounds, Context, Div, Entity, FocusHandle, KeyBinding, PathBuilder,
    PathPromptOptions, ScrollStrategy, SharedString, Task, SpringAnimation, SpringConfig, UniformListScrollHandle, Window, WindowBounds,
    WindowOptions, actions, canvas, div, fill, hsla, point, prelude::*, px, relative, rgb, size, uniform_list,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollEvent,
};
use kosmeo::{Dimensions, GraphInput, LayoutOptions, Preset};
use text_input::TextInput;
use gpui_platform::application;

const BG: u32 = 0x16181d;
const LINE: u32 = 0x2b2f38;
const ROW: u32 = 0x232733;
const FG: u32 = 0xd8dce4;
const DIM: u32 = 0x6c7386;
const ACC: u32 = 0xe0a458;
const MIRROR: u32 = 0x7aa2f7;
const GATE: u32 = 0x9ece6a;
const DONE: u32 = 0xa6e3a1;

actions!(day11, [Step, Back, RunAll, Reset, ToggleBounce, FrameStats, TogglePart, Submit, ToggleSpin]);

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
    fn parse(line: &str) -> Option<Self> {
        let t: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| t.get(i)?.parse::<i64>().ok();
        let (op, x) = if *t.get(2)? == "acc" { (Op::Add, num(4)?) } else { (Op::Reflect, num(2)?) };
        let cond = match t.get(7) {
            None => None,
            Some(c) => Some((if *c == "<" { Ordering::Less } else { Ordering::Greater }, num(8)?)),
        };
        Some(Self { op, x, cond, text: line.to_string().into() })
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

fn parse_program(text: &str) -> Option<Rc<[Instr]>> {
    text.lines().filter(|l| !l.trim().is_empty()).map(Instr::parse).collect()
}

fn run(program: &[Instr], start: i64) -> Rc<[i64]> {
    let mut acc = start;
    std::iter::once(start).chain(program.iter().map(|ins| { acc = ins.apply(acc); acc })).collect()
}

/// Part 2, using Kosmeo to layout a graph to visualise the walk-back of the program
fn walk_back(program: &[Instr], item: i64) -> Vec<Vec<(i64, i64, Vec<usize>)>> {
    let mut levels = vec![vec![(item, item, vec![])]];
    for ins in program.iter().rev() {
        let mut raw = Vec::new();
        for (p, &(lo, hi, _)) in levels.last().unwrap().iter().enumerate() {
            let (mut a, mut b) = match ins.op {
                Op::Add => (lo - ins.x, hi - ins.x),
                Op::Reflect => (ins.x - hi, ins.x - lo),
            };
            match ins.cond {
                Some((Ordering::Less, y)) => b = b.min(y),
                Some((Ordering::Greater, y)) => a = a.max(y + 1),
                _ => {}
            }
            if a <= b {
                raw.push((a, b, p));
            }   
            if let Some((ord, y)) = ins.cond {
                let (a, b) = match ord {
                    Ordering::Less => (lo.max(y), hi),
                    Ordering::Greater => (lo, hi.min(y)),
                    Ordering::Equal => unreachable!(),
                };
                if a <= b {
                    raw.push((a, b, p));
                }
            }
        }

        raw.sort_unstable_by_key(|&(lo, hi, _)| (lo, hi));
        let mut merged: Vec<(i64, i64, Vec<usize>)> = Vec::new();
        for (lo, hi, p) in raw {
            if let Some(last) = merged.last_mut().filter(|last| lo <= last.1 + 1) {
                last.1 = last.1.max(hi);
                if !last.2.contains(&p) {
                    last.2.push(p);
                }
            } else {
                merged.push((lo, hi, vec![p]));
            }
        }
        levels.push(merged);
    }
    levels
}

/// The walk-back levels as a graph for kosmeo: a node per range, with chains (one parent, one child) folded away.
fn graph(levels: &[Vec<(i64, i64, Vec<usize>)>]) -> (Vec<[u32; 2]>, Vec<u16>) {
    let first: Vec<usize> = levels.iter().scan(0, |n, l| Some(std::mem::replace(n, *n + l.len()))).collect();
    let mut children = vec![0; first.last().unwrap() + levels.last().unwrap().len()];
    for (k, level) in levels.iter().enumerate().skip(1) {
        for (_, _, parents) in level {
            parents.iter().for_each(|&p| children[first[k - 1] + p] += 1);
        }
    }
    let (mut node, mut edges, mut depth) = (vec![0u32; children.len()], vec![], vec![]);
    for (k, level) in levels.iter().enumerate() {
        for (j, (_, _, parents)) in level.iter().enumerate() {
            let id = first[k] + j;
            if parents.len() == 1 && children[id] == 1 {
                node[id] = node[first[k - 1] + parents[0]];
            } else {
                node[id] = depth.len() as u32;
                depth.push(k as u16);
                edges.extend(parents.iter().map(|&p| [node[first[k - 1] + p], node[id]]));
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    (edges, depth)
}

struct Part2 {
    locations: i64,
    done: bool,
    edges: Rc<[[u32; 2]]>,
    depth: Rc<[u16]>,
    counts: Rc<[i64]>,
    fraction: f32,
    positions: Option<Rc<[[f32; 3]]>>,
    status: SharedString,
    _layout: Task<()>,
}

fn reveal(w: f32, depth: &[u16], last: usize) -> (usize, usize) {
    let (w, n, last_f) = (w.clamp(0.0, 1.0), depth.len() as f32, last.max(1) as f32);
    let first = |k: usize| depth.partition_point(|&d| (d as usize) < k);
    let start = |k: usize| 0.5 * k as f32 / last_f + 0.5 * first(k) as f32 / n;
    let k = (1..=last).take_while(|&k| start(k) <= w).last().unwrap_or(0);
    let shown = (((w - 0.5 * k as f32 / last_f) * 2.0 * n) as usize + 1).clamp(first(k), first(k + 1)).max(1);
    (k, shown)
}

fn spinning(xyz: Rc<[[f32; 3]]>, edges: Rc<[[u32; 2]]>, depth: Rc<[u16]>, shown: usize, yaw: f32, pitch: f32, zoom: f32) -> impl IntoElement {
    let deepest = depth.iter().copied().max().unwrap_or(1).max(1) as f32;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center = point(bounds.center().x, bounds.center().y - bounds.size.height * 0.06);
            let scale = bounds.size.width.min(bounds.size.height) * 0.52 * zoom;
            let project = |[x, y, z]: [f32; 3]| {
                let (x, z) = (x * yaw.cos() - z * yaw.sin(), x * yaw.sin() + z * yaw.cos());
                let (y, z) = (y * pitch.cos() - z * pitch.sin(), y * pitch.sin() + z * pitch.cos());
                let s = 3.0 / (3.0 + z);
                (point(center.x + scale * (x * s), center.y + scale * (y * s)), s)
            };
            let color = |k: u16| hsla(0.78 - 0.64 * k as f32 / deepest, 0.85, 0.6, 0.85);
            let screen: Vec<_> = xyz.iter().map(|&p| project(p)).collect();
            const BANDS: u16 = 8;
            const MIN_EDGE: f32 = 6.0;
            let long = |&&[a, b]: &&[u32; 2]| {
                let (p, q) = (screen[a as usize].0, screen[b as usize].0);
                f32::from(p.x - q.x).abs() + f32::from(p.y - q.y).abs() >= MIN_EDGE
            };
            for band in 0..BANDS {
                let mut path = PathBuilder::stroke(px(0.6));
                for &[a, b] in edges.iter().filter(|e| (e[1] as usize) < shown).filter(long).filter(|e| depth[e[1] as usize] * BANDS / (deepest as u16 + 1) == band) {
                    path.move_to(screen[a as usize].0);
                    path.line_to(screen[b as usize].0);
                }
                if let Ok(path) = path.build() {
                    let mut c = color(band * (deepest as u16 + 1) / BANDS);
                    c.a = 0.35;
                    window.paint_path(path, c);
                }
            }
            let cols = (f32::from(bounds.size.width) / 2.0) as usize + 1;
            let mut lit = vec![false; cols * ((f32::from(bounds.size.height) / 2.0) as usize + 1)];
            for (i, &(at, s)) in screen.iter().enumerate().take(shown) {
                let (x, y) = (f32::from(at.x - bounds.left()) / 2.0, f32::from(at.y - bounds.top()) / 2.0);
                let Some(cell) = (x >= 0.0 && y >= 0.0).then(|| y as usize * cols + x as usize).filter(|&c| c < lit.len() && x < cols as f32) else { continue };
                if !std::mem::replace(&mut lit[cell], true) {
                    let side = px(1.6 * s);
                    window.paint_quad(fill(Bounds::new(at, size(side, side)), color(depth[i])));
                }
            }
            let side = px(12.);
            let item = screen[0].0;
            window.paint_quad(fill(Bounds::new(point(item.x - side / 2., item.y - side / 2.), size(side, side)), rgb(ACC)).corner_radii(side / 2.));
        },
    )
    .size_full()
}

fn symlog(v: f64) -> f64 {
    v.signum() * (1.0 + v.abs()).log10()
}

fn hline(y: f32, color: u32, label: impl Into<SharedString>) -> Div {
    div().absolute().left_0().right_0().top(relative(y)).border_t_1().border_color(rgb(color)).child(
        div().absolute().bottom_0().left_1().whitespace_nowrap().text_xs().text_color(rgb(color)).child(label.into()),
    )
}

fn count_panel(counts: Rc<[i64]>, k: usize, item: i64, answer: Option<Entity<TextInput>>) -> Div {
    let last = counts.len() - 1;
    let top = counts.iter().map(|&c| (c as f64).log10()).fold(1.0, f64::max);
    let (number, label) = if answer.is_some() { (DONE, DONE) } else { (ACC, DIM) };
    div()
        .absolute()
        .bottom_3()
        .left_3()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_3xl().text_color(rgb(number)).map(|d| match answer {
            Some(answer) => d.w(px(420.)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(answer),
            None => d.child(counts[k].to_string()),
        }))
        .child(div().text_color(rgb(label)).child(format!("locations reach item {item}, {k} of {last} instructions back")))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let pt = |i: usize| {
                        let y = (counts[i] as f64).log10() / top;
                        point(bounds.left() + bounds.size.width * (i as f32 / last.max(1) as f32), bounds.bottom() - bounds.size.height * y as f32)
                    };
                    let mut path = PathBuilder::stroke(px(1.5));
                    path.move_to(pt(0));
                    (1..=k).for_each(|i| path.line_to(pt(i)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, rgb(ACC));
                    }
                    let side = px(7.);
                    let at = pt(k);
                    window.paint_quad(fill(Bounds::new(point(at.x - side / 2., at.y - side / 2.), size(side, side)), rgb(ACC)).corner_radii(side / 2.));
                },
            )
            .w(px(260.))
            .h(px(56.)),
        )
}

struct Day11 {
    program: Rc<[Instr]>,
    path: SharedString,
    item: i64,
    item_input: Entity<TextInput>,
    answer: Entity<TextInput>,
    trace: Rc<[i64]>,
    pc: usize,
    bouncy: bool,
    show_part2: bool,
    part2: Option<Part2>,
    back: usize,
    preset: Preset,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    drag: Option<Point<Pixels>>,
    spin: Option<Task<()>>,
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
}

impl Day11 {
    /// Walks back, then steps kosmeo once per frame so the layout unfolds on screen.
    fn start_part2(&mut self, cx: &mut Context<Self>) {
        let levels = walk_back(&self.program, self.item);
        let counts: Rc<[i64]> = levels.iter().map(|level| level.iter().map(|(lo, hi, _)| hi - lo + 1).sum()).collect();
        let (edges, depth) = graph(&levels);
        let n = depth.len() as u32;
        self.part2 = Some(Part2 {
            locations: *counts.last().unwrap(),
            done: false,
            edges: edges.clone().into(),
            depth: depth.into(),
            counts,
            fraction: 0.0,
            positions: None,
            status: format!("kosmeo {}, {n} nodes", self.preset.name_in(Dimensions::Three)).into(),
            _layout: Task::ready(()),
        });
        let preset = self.preset;
        let mut options = LayoutOptions::preset(preset);
        options.dimensions = Dimensions::Three;
        options.measures = Some(false);
        let mut run = match kosmeo::create_layout(&GraphInput::new(n, edges), &options) {
            Ok(run) => run,
            Err(e) => return self.part2.as_mut().unwrap().status = format!("kosmeo refused the layout: {e}").into(),
        };
        let layout = cx.spawn(async move |this, cx| {
            let started = Instant::now();
            let mut drawn = false;
            loop {
                let step = run.step(1);
                let xyz = (!step.done || !drawn).then(|| {
                    let flat = run.positions();
                    let mut mid = [0f32; 3];
                    flat.chunks(3).for_each(|c| (0..3).for_each(|a| mid[a] += c[a] / n as f32));
                    let mut xyz: Vec<[f32; 3]> = flat.chunks(3).map(|c| [c[0] - mid[0], c[1] - mid[1], c[2] - mid[2]]).collect();
                    let mut radii: Vec<f32> = xyz.iter().map(|p| p.iter().map(|v| v * v).sum()).collect();
                    let at = radii.len() * 95 / 100;
                    let radius = radii.select_nth_unstable_by(at, f32::total_cmp).1.sqrt().max(1e-6);
                    xyz.iter_mut().for_each(|p| p.iter_mut().for_each(|v| *v /= radius));
                    xyz
                });
                drawn = true;
                let updated = this.update(cx, |this, cx| {
                    let part2 = this.part2.as_mut().unwrap();
                    if let Some(xyz) = xyz {
                        part2.positions = Some(xyz.into());
                    }
                    part2.done = step.done;
                    part2.fraction = step.fraction;
                    if step.done {
                        println!("part 2: {}", part2.locations);
                    }
                    part2.status = format!(
                        "kosmeo {}, {n} nodes · {:.0}%{}",
                        preset.name_in(Dimensions::Three),
                        step.fraction * 100.0,
                        if step.done { format!(" in {:.1}s", started.elapsed().as_secs_f32()) } else { String::new() }
                    )
                    .into();
                    if step.done && this.back == this.program.len() {
                        this.finish(cx);
                    }
                    cx.notify();
                });
                if step.done || updated.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(16)).await;
            }
        });
        if let Some(part2) = &mut self.part2 {
            part2._layout = layout;
        }
    }
 
    fn finish(&mut self, cx: &mut Context<Self>) {
        self.set_spin(false, cx);
        let total = self.part2.as_ref().map_or(0, |p| p.locations).to_string();
        // A fresh read-only input each time, so it starts with nothing selected.
        self.answer = cx.new(|cx| {
            let mut answer = TextInput::new(total, "", cx);
            answer.read_only = true;
            answer
        });
    }

    fn set_spin(&mut self, on: bool, cx: &mut Context<Self>) {
        self.spin = on.then(|| {
            cx.spawn(async move |this, cx| {
                let mut last = Instant::now();
                loop {
                    cx.background_executor().timer(Duration::from_millis(16)).await;
                    let dt = std::mem::replace(&mut last, Instant::now()).elapsed().as_secs_f32();
                    if this.update(cx, |this, cx| {
                        this.yaw += TAU * dt / 240.0;
                        cx.notify();
                    })
                    .is_err()
                    {
                        break;
                    }
                }
            })
        });
        cx.notify();
    }

    fn toggle_part(&mut self, cx: &mut Context<Self>) {
        self.show_part2 = !self.show_part2;
        cx.notify();
    }

    fn rerun(&mut self, cx: &mut Context<Self>) {
        self.trace = run(&self.program, self.item);
        self.part2 = None;
        self.spin = None;
        self.back = 0;
        self.pc = 0;
        cx.notify();
    }

    fn open_file(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else { return };
            let Some(path) = paths.pop() else { return };
            let _ = this.update(cx, |this, cx| this.load(path, cx));
        })
        .detach();
    }

    fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let name = path.file_name().map_or(path.display().to_string(), |n| n.to_string_lossy().into_owned());
        match std::fs::read_to_string(&path).ok().and_then(|text| parse_program(&text)) {
            Some(program) if !program.is_empty() => {
                self.program = program;
                self.path = name.into();
                self.rerun(cx);
            }
            _ => {
                self.path = format!("{name} is not a logistics program").into();
                cx.notify();
            }
        }
    }

    fn tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let part2 = self.part2.as_ref();
        let data = part2.and_then(|p| p.positions.clone().map(|xyz| (xyz, p.edges.clone(), p.depth.clone())));
        let (yaw, pitch, zoom) = (self.yaw, self.pitch, self.zoom);
        let status = part2.map_or("".into(), |p| p.status.clone());
        let counts = part2.map(|p| (p.counts.clone(), p.depth.clone()));
        let steps = self.program.len();
        let finished = part2.is_some_and(|p| p.done) && self.back == steps;
        let answer = self.answer.clone();
        let item = self.item;
        let spring = SpringConfig::new(170.0, if self.bouncy { 8.0 } else { 26.0 }, 1.0);
        div()
            .relative()
            .flex_1()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, _, _| this.drag = Some(ev.position)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drag = None))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                let Some(from) = this.drag.filter(|_| ev.dragging()) else { return };
                let d = ev.position - from;
                this.yaw -= f32::from(d.x) * 0.01;
                this.pitch = (this.pitch + f32::from(d.y) * 0.01).clamp(-1.5, 1.5);
                this.drag = Some(ev.position);
                cx.notify();
            }))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(20.)).y);
                this.zoom = (this.zoom * (dy * 0.002).exp()).clamp(0.2, 20.0);
                cx.notify();
            }))
            .when(part2.is_none(), |this| {
                this.child(div().size_full().flex().items_center().justify_center().text_color(rgb(DIM)).child(format!(
                    "space walks the program back from item {item}; hold it to keep walking, enter walks all the way"
                )))
            })
            .child(div().absolute().top_0().left_0().size_full().with_spring(
                "walk",
                SpringAnimation::new(spring).to(self.back as f32).with_epsilon(0.001),
                move |this, t| {
                    this.when_some(counts.clone(), |this, (counts, depth)| {
                        let (k, shown) = reveal(t / steps as f32, &depth, counts.len() - 1);
                        let answer = (finished && shown == depth.len()).then(|| answer.clone());
                        this.when_some(data.clone(), |this, (xyz, edges, depth)| this.child(spinning(xyz, edges, depth, shown, yaw, pitch, zoom)))
                            .child(count_panel(counts, k, item, answer))
                    })
                },
            ))
            .child(
                div().absolute().top_2().left_3().right_3().flex().gap_2().items_center().text_color(rgb(DIM)).child(status).child(div().flex_1()).children(
                    [Preset::Multilevel, Preset::Classic, Preset::Circle].map(|preset| {
                        let name = preset.name_in(Dimensions::Three);
                        div()
                            .id(name)
                            .px_2()
                            .rounded(px(4.))
                            .bg(rgb(ROW))
                            .when(preset == self.preset, |d| d.text_color(rgb(ACC)))
                            .child(name)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.preset = preset;
                                this.start_part2(cx);
                            }))
                    }),
                ),
            )
    }

    /// The cursor of the part on screen: instructions run (part 1) or walked back from the end (part 2).
    fn cursor(&self) -> usize {
        if self.show_part2 { self.back } else { self.pc }
    }

    fn go(&mut self, to: usize, cx: &mut Context<Self>) {
        let to = to.min(self.program.len());
        if self.show_part2 {
            if self.part2.is_none() && to > 0 {
                self.start_part2(cx);
                self.set_spin(true, cx);
            }
            self.back = to;
            if to == self.program.len() && self.part2.as_ref().is_some_and(|p| p.done) {
                self.finish(cx);
            }
        } else {
            self.pc = to;
            self.scroll_handle.scroll_to_item(self.pc.saturating_sub(1), ScrollStrategy::Center);
        }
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
            .on_action(cx.listener(|this, _: &Step, _, cx| this.go(this.cursor() + 1, cx)))
            .on_action(cx.listener(|this, _: &Back, _, cx| this.go(this.cursor().saturating_sub(1), cx)))
            .on_action(cx.listener(|this, _: &RunAll, _, cx| this.go(usize::MAX, cx)))
            .on_action(cx.listener(|this, _: &Reset, _, cx| this.go(0, cx)))
            .on_action(cx.listener(|this, _: &ToggleBounce, _, cx| {
                this.bouncy = !this.bouncy;
                cx.notify();
            }))
            .on_action(cx.listener(|_, _: &FrameStats, window, _| window.cycle_debug_frame_overlay_mode()))
            .on_action(cx.listener(|this, _: &TogglePart, _, cx| this.toggle_part(cx)))
            .on_action(cx.listener(|this, _: &ToggleSpin, _, cx| this.set_spin(this.spin.is_none(), cx)))
            .on_action(cx.listener(|this, _: &Submit, _, cx| {
                if let Ok(item) = this.item_input.read(cx).content.trim().parse()
                    && item != this.item
                {
                    this.item = item;
                    this.rerun(cx);
                }
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(FG))
            .font_family("Consolas")
            .text_sm()
            .child(
                div().flex().items_center().gap_3().px_3().py_2().border_b_1().border_color(rgb(LINE))
                    .child("Day 11 · Sprawling Warehouse")
                    .child(
                        div().id("file").px_2().py_1().rounded(px(4.)).bg(rgb(ROW)).cursor_pointer().hover(|s| s.bg(rgb(LINE)))
                            .on_click(cx.listener(|this, _, _, cx| this.open_file(cx)))
                            .child(format!("{} ▾", self.path)),
                    )
                    .child(div().text_color(rgb(DIM)).child("item"))
                    .child(div().w(px(150.)).flex_shrink_0().child(self.item_input.clone()))
                    .child(div().flex().rounded(px(4.)).bg(rgb(ROW)).children([false, true].map(|part2| {
                        div()
                            .id(if part2 { "part 2" } else { "part 1" })
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .cursor_pointer()
                            .text_color(rgb(DIM))
                            .when(part2 == self.show_part2, |d| d.bg(rgb(LINE)).text_color(rgb(ACC)))
                            .child(if part2 { "part 2" } else { "part 1" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.show_part2 != part2 {
                                    this.toggle_part(cx);
                                }
                            }))
                    })))
                    .child(div().flex_1())
                    .child(match &self.part2 {
                        Some(p) if self.show_part2 && p.done && self.back == n => "all locations found".into(),
                        Some(p) if self.show_part2 => format!("{} of {n} back", reveal(self.back as f32 / n as f32, &p.depth, p.counts.len() - 1).0),
                        _ if self.show_part2 => format!("0 of {n} back"),
                        _ => format!("item {} → location {location}", self.item),
                    }),
            )
            .when(self.show_part2, |this| {
                this.child(self.tree(cx)).child(
                    div().px_3().py_2().border_t_1().border_color(rgb(LINE)).text_color(rgb(DIM))
                        .child("space walk back · shift-space undo · enter walk all the way · r reset · a autorotate · tab part 1 · f frame stats"),
                )
            })
            .when(!self.show_part2, |this| this.child(self.part1(cx)))
    }
}

impl Day11 {
    fn part1(&self, cx: &mut Context<Self>) -> Div {
        let n = self.program.len();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(self.chart())
            .child(div().px_3().py_1().border_t_1().border_color(rgb(LINE)).child(match self.pc.checked_sub(1) {
                None => format!("acc starts at item {}; space runs the first instruction", self.item),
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
                    "{}/{n} · space step · shift-space back · enter run · r reset · tab part 2 · f frame stats · d {}",
                    self.pc,
                    if self.bouncy { "bouncy" } else { "calm" }
                )),
            )
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let program = parse_program(&input).unwrap_or_else(|| panic!("{path} is not a logistics program"));
    let trace = run(&program, 2026);
    println!("part 1: {}", trace[program.len()]);

    application().run(move |cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("space", Step, None),
            KeyBinding::new("shift-space", Back, None),
            KeyBinding::new("enter", RunAll, None),
            KeyBinding::new("r", Reset, None),
            KeyBinding::new("d", ToggleBounce, None),
            KeyBinding::new("f", FrameStats, None),
            KeyBinding::new("a", ToggleSpin, None),
            KeyBinding::new("tab", TogglePart, None),
            KeyBinding::new("enter", Submit, Some("TextInput")),
            KeyBinding::new("backspace", text_input::Backspace, None),
            KeyBinding::new("delete", text_input::Delete, None),
            KeyBinding::new("left", text_input::Left, None),
            KeyBinding::new("right", text_input::Right, None),
            KeyBinding::new("shift-left", text_input::SelectLeft, None),
            KeyBinding::new("shift-right", text_input::SelectRight, None),
            KeyBinding::new("ctrl-a", text_input::SelectAll, None),
            KeyBinding::new("ctrl-v", text_input::Paste, None),
            KeyBinding::new("ctrl-c", text_input::Copy, None),
            KeyBinding::new("ctrl-x", text_input::Cut, None),
            KeyBinding::new("home", text_input::Home, None),
            KeyBinding::new("end", text_input::End, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1000.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    let focus_handle = cx.focus_handle();
                    window.focus(&focus_handle, cx);
                    Day11 {
                        program,
                        path: path.into(),
                        item: 2026,
                        item_input: cx.new(|cx| TextInput::new("2026", "item number", cx)),
                        answer: cx.new(|cx| {
                            let mut answer = TextInput::new("", "", cx);
                            answer.read_only = true;
                            answer
                        }),
                        trace,
                        pc: 0,
                        bouncy: false,
                        show_part2: false,
                        part2: None,
                        back: 0,
                        preset: Preset::Multilevel,
                        yaw: 0.0,
                        pitch: 0.35,
                        zoom: 1.0,
                        drag: None,
                        spin: None,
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
    let program = parse_program(include_str!("../example.txt")).unwrap();
    assert_eq!(run(&program, 2026)[program.len()], 3545);
}

#[test]
fn reveal_shares_steps() {
    // Root at level 0, nothing until level 3, then two nodes on level 3 and two on level 4.
    let depth = [0, 3, 3, 4, 4];
    assert_eq!(reveal(0.0, &depth, 4), (0, 1));
    // Level 2 starts at w = 0.5 * 2/4 + 0.5 * 1/5 = 0.35: the empty levels are walked with only the root shown.
    assert_eq!(reveal(0.4, &depth, 4), (2, 1));
    assert_eq!(reveal(1.0, &depth, 4), (4, 5));
    let shown: Vec<usize> = (0..=20).map(|i| reveal(i as f32 / 20.0, &depth, 4).1).collect();
    assert!(shown.windows(2).all(|p| p[0] <= p[1]), "never hides nodes going forward: {shown:?}");
}

#[test]
fn example_part2() {
    let program = parse_program(include_str!("../example.txt")).unwrap();
    let levels = walk_back(&program, 2026);
    let locations = levels.last().unwrap();
    assert_eq!(locations.iter().map(|(lo, hi, _)| hi - lo + 1).sum::<i64>(), 40);
    assert_eq!((locations[0].0, locations.last().unwrap().1), (412, 507));
}
