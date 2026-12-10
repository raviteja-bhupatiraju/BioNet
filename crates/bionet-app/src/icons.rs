//! Painted vector icons: chrome icons (`Icon`) and one icon per library component (`CompIcon`). All shape builders are pure.
use bionet_core::ir::Kind;
use egui::epaint::{CircleShape, PathShape, RectShape};
use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Step,
    Stop,
    FastForward,
    Build,
    Fit,
    ZoomIn,
    ZoomOut,
    Undo,
    Redo,
    Flip,
    Tidy,
    Settings,
    Help,
    Info,
    Warning,
    Error,
    Success,
    Check,
    Close,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    ArrowRight,
    Follow,
    Probe,
    Lesson,
    Sliders,
    Book,
    Wrench,
    Target,
    Hourglass,
    Spinner,
    Star,
    Neuron,
    KindNeuron,
    KindInput,
    Gauge,
    Dot,
    Ring,
    Home,
    More,
    Pencil,
}

pub const ALL: [Icon; 44] = [
    Icon::Play,
    Icon::Pause,
    Icon::Step,
    Icon::Stop,
    Icon::FastForward,
    Icon::Build,
    Icon::Fit,
    Icon::ZoomIn,
    Icon::ZoomOut,
    Icon::Undo,
    Icon::Redo,
    Icon::Flip,
    Icon::Tidy,
    Icon::Settings,
    Icon::Help,
    Icon::Info,
    Icon::Warning,
    Icon::Error,
    Icon::Success,
    Icon::Check,
    Icon::Close,
    Icon::ChevronDown,
    Icon::ChevronRight,
    Icon::ChevronLeft,
    Icon::ArrowRight,
    Icon::Follow,
    Icon::Probe,
    Icon::Lesson,
    Icon::Sliders,
    Icon::Book,
    Icon::Wrench,
    Icon::Target,
    Icon::Hourglass,
    Icon::Spinner,
    Icon::Star,
    Icon::Neuron,
    Icon::KindNeuron,
    Icon::KindInput,
    Icon::Gauge,
    Icon::Dot,
    Icon::Ring,
    Icon::Home,
    Icon::More,
    Icon::Pencil,
];

struct B {
    c: Pos2,
    col: Color32,
    on: Color32,
    sw: f32,
    out: Vec<Shape>,
}

impl B {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.c + vec2(x, y)
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, col: Color32) {
        let (a, b) = (self.p(a.0, a.1), self.p(b.0, b.1));
        self.out.push(Shape::line_segment([a, b], Stroke::new(w, col)));
        // round caps
        self.out.push(Shape::circle_filled(a, w / 2.0, col));
        self.out.push(Shape::circle_filled(b, w / 2.0, col));
    }
    fn poly(&mut self, pts: &[(f32, f32)], w: f32, col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        for q in [v[0], v[v.len() - 1]] {
            self.out.push(Shape::circle_filled(q, w / 2.0, col));
        }
        self.out.push(Shape::line(v, Stroke::new(w, col)));
    }
    fn fill(&mut self, pts: &[(f32, f32)], col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        self.out.push(Shape::Path(PathShape::convex_polygon(v, col, Stroke::NONE)));
    }
    fn stroke_poly(&mut self, pts: &[(f32, f32)], w: f32, col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        self.out.push(Shape::Path(PathShape::closed_line(v, Stroke::new(w, col))));
    }
    fn circle(&mut self, x: f32, y: f32, r: f32, col: Color32) {
        self.out.push(Shape::Circle(CircleShape::filled(self.p(x, y), r, col)));
    }
    fn ring(&mut self, x: f32, y: f32, r: f32, w: f32, col: Color32) {
        self.out.push(Shape::Circle(CircleShape::stroke(self.p(x, y), r, Stroke::new(w, col))));
    }
    fn rect(&mut self, cx: f32, cy: f32, w: f32, h: f32, r: u8, col: Color32) {
        let rect = Rect::from_center_size(self.p(cx, cy), vec2(w, h));
        self.out.push(Shape::Rect(RectShape::filled(rect, CornerRadius::same(r), col)));
    }
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, col: Color32) {
        let pts: Vec<(f32, f32)> = arc_pts(cx, cy, r, a0, a1);
        self.poly(&pts, w, col);
    }
}

fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    (0..=16)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / 16.0).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn head(tip: (f32, f32), dir_deg: f32, len: f32) -> Vec<(f32, f32)> {
    let d = dir_deg.to_radians();
    let (dx, dy) = (d.cos(), d.sin());
    let (px, py) = (-dy, dx);
    let base = (tip.0 - dx * len, tip.1 - dy * len);
    let hw = len * 0.55;
    vec![tip, (base.0 + px * hw, base.1 + py * hw), (base.0 - px * hw, base.1 - py * hw)]
}

fn rot_rect(cx: f32, cy: f32, w: f32, h: f32, ang: f32) -> Vec<(f32, f32)> {
    let (s, c) = ang.sin_cos();
    [(-w / 2.0, -h / 2.0), (w / 2.0, -h / 2.0), (w / 2.0, h / 2.0), (-w / 2.0, h / 2.0)].iter().map(|(x, y)| (cx + x * c - y * s, cy + x * s + y * c)).collect()
}

/// Pure: the shapes of `icon` centred at `c` in a square of side `s`. Two-colour icons use `on` for their glyph.
pub fn shapes2(icon: Icon, c: Pos2, s: f32, col: Color32, on: Color32, phase: f32) -> Vec<Shape> {
    let h = s / 2.0;
    let sw = (s / 9.0).max(1.5);
    let mut b = B { c, col, on, sw, out: Vec::new() };
    let k = |v: f32| v * h;
    match icon {
        Icon::Play => b.fill(&[(k(-0.55), k(-0.9)), (k(-0.55), k(0.9)), (k(0.9), 0.0)], col),
        Icon::Pause => {
            b.rect(k(-0.42), 0.0, k(0.55), k(1.8), 1, col);
            b.rect(k(0.42), 0.0, k(0.55), k(1.8), 1, col);
        }
        Icon::Step => {
            b.fill(&[(k(-0.9), k(-0.85)), (k(-0.9), k(0.85)), (k(0.35), 0.0)], col);
            b.rect(k(0.75), 0.0, k(0.32), k(1.7), 1, col);
        }
        Icon::Stop => b.rect(0.0, 0.0, k(1.5), k(1.5), 2, col),
        Icon::FastForward => {
            b.fill(&[(k(-0.95), k(-0.8)), (k(-0.95), k(0.8)), (0.0, 0.0)], col);
            b.fill(&[(0.0, k(-0.8)), (0.0, k(0.8)), (k(0.95), 0.0)], col);
        }
        Icon::Build => {
            b.line((k(-0.7), k(0.8)), (k(0.2), k(-0.1)), sw * 1.2, col);
            b.fill(&[(k(-0.1), k(-0.75)), (k(0.55), k(-0.1)), (k(0.8), k(-0.35)), (k(0.15), k(-1.0))], col);
        }
        Icon::Fit => {
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (x, y) = (sx * k(0.85), sy * k(0.85));
                b.poly(&[(x - sx * k(0.5), y), (x, y), (x, y - sy * k(0.5))], sw, col);
            }
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            b.ring(k(-0.15), k(-0.15), k(0.6), sw, col);
            b.line((k(0.3), k(0.3)), (k(0.9), k(0.9)), sw * 1.3, col);
            b.line((k(-0.45), k(-0.15)), (k(0.15), k(-0.15)), sw * 0.9, col);
            if icon == Icon::ZoomIn {
                b.line((k(-0.15), k(-0.45)), (k(-0.15), k(0.15)), sw * 0.9, col);
            }
        }
        Icon::Undo | Icon::Redo => {
            let m = if icon == Icon::Redo { -1.0 } else { 1.0 };
            let pts: Vec<(f32, f32)> = arc_pts(0.0, 0.0, k(0.65), 200.0, 470.0).into_iter().map(|(x, y)| (x * m, y)).collect();
            b.poly(&pts, sw, col);
            let a = 200.0f32.to_radians();
            let start = (k(0.65) * a.cos() * m, k(0.65) * a.sin());
            // tangent for increasing angle is (-sin, cos); the head points backwards along the path
            let back = (a.sin() * m, -a.cos());
            b.fill(&head(start, back.1.atan2(back.0).to_degrees(), k(0.45)), col);
        }
        Icon::Flip => {
            b.line((k(-0.85), k(-0.35)), (k(0.85), k(-0.35)), sw, col);
            b.fill(&head((k(0.95), k(-0.35)), 0.0, k(0.4)), col);
            b.line((k(0.85), k(0.35)), (k(-0.85), k(0.35)), sw, col);
            b.fill(&head((k(-0.95), k(0.35)), 180.0, k(0.4)), col);
        }
        Icon::Tidy => {
            for (len, y) in [(1.7, -0.6), (1.1, 0.0), (1.4, 0.6)] {
                b.rect(k(-0.85 + len / 2.0), k(y), k(len), k(0.3), 1, col);
            }
        }
        Icon::Settings => {
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                b.fill(&rot_rect(k(0.78) * a.cos(), k(0.78) * a.sin(), k(0.35), k(0.3), a), col);
            }
            b.ring(0.0, 0.0, k(0.55), sw * 1.4, col);
        }
        Icon::Help => {
            b.ring(0.0, 0.0, k(0.9), sw, col);
            let mut pts = arc_pts(0.0, k(-0.2), k(0.3), 180.0, 400.0);
            pts.push((0.0, k(0.15)));
            b.poly(&pts, sw, col);
            b.circle(0.0, k(0.5), sw * 0.55, col);
        }
        Icon::Info => {
            b.ring(0.0, 0.0, k(0.9), sw, col);
            b.circle(0.0, k(-0.45), k(0.12), col);
            b.line((0.0, k(-0.15)), (0.0, k(0.5)), sw * 1.2, col);
        }
        Icon::Warning => {
            b.stroke_poly(&[(0.0, k(-0.9)), (k(0.95), k(0.8)), (k(-0.95), k(0.8))], sw, col);
            b.line((0.0, k(-0.3)), (0.0, k(0.25)), sw, col);
            b.circle(0.0, k(0.52), k(0.1), col);
        }
        Icon::Error => {
            b.circle(0.0, 0.0, k(0.9), col);
            b.line((k(-0.38), k(-0.38)), (k(0.38), k(0.38)), sw * 1.2, on);
            b.line((k(0.38), k(-0.38)), (k(-0.38), k(0.38)), sw * 1.2, on);
        }
        Icon::Success => {
            b.circle(0.0, 0.0, k(0.9), col);
            b.poly(&[(k(-0.45), 0.0), (k(-0.12), k(0.36)), (k(0.48), k(-0.38))], sw * 1.2, on);
        }
        Icon::Check => b.poly(&[(k(-0.7), 0.0), (k(-0.2), k(0.55)), (k(0.75), k(-0.6))], sw * 1.3, col),
        Icon::Close => {
            b.line((k(-0.7), k(-0.7)), (k(0.7), k(0.7)), sw * 1.2, col);
            b.line((k(0.7), k(-0.7)), (k(-0.7), k(0.7)), sw * 1.2, col);
        }
        Icon::ChevronDown => b.poly(&[(k(-0.6), k(-0.3)), (0.0, k(0.3)), (k(0.6), k(-0.3))], sw * 1.3, col),
        Icon::ChevronRight => b.poly(&[(k(-0.3), k(-0.6)), (k(0.3), 0.0), (k(-0.3), k(0.6))], sw * 1.3, col),
        Icon::ChevronLeft => b.poly(&[(k(0.3), k(-0.6)), (k(-0.3), 0.0), (k(0.3), k(0.6))], sw * 1.3, col),
        Icon::ArrowRight => {
            b.line((k(-0.8), 0.0), (k(0.8), 0.0), sw, col);
            b.poly(&[(k(0.2), k(-0.6)), (k(0.8), 0.0), (k(0.2), k(0.6))], sw, col);
        }
        Icon::Follow => {
            b.line((k(0.75), k(-0.8)), (k(0.75), k(0.8)), sw * 1.2, col);
            b.fill(&[(k(-0.85), k(-0.6)), (k(-0.85), k(0.6)), (k(0.35), 0.0)], col);
        }
        Icon::Probe => {
            b.line((k(-0.8), k(0.8)), (k(0.4), k(-0.4)), sw, col);
            b.circle(k(0.55), k(-0.55), k(0.28), col);
            b.line((k(-0.95), k(0.95)), (k(-0.6), k(0.6)), sw, col);
        }
        Icon::Lesson => {
            b.fill(&[(0.0, k(-0.8)), (k(0.95), k(-0.3)), (0.0, k(0.2)), (k(-0.95), k(-0.3))], col);
            b.poly(&[(k(-0.5), k(0.0)), (k(-0.5), k(0.4)), (0.0, k(0.55)), (k(0.5), k(0.4)), (k(0.5), 0.0)], sw, col);
            b.line((k(0.75), k(-0.3)), (k(0.75), k(0.5)), sw, col);
        }
        Icon::Sliders => {
            for (y, x) in [(-0.6, -0.3), (0.0, 0.4), (0.6, -0.5)] {
                b.line((k(-0.9), k(y)), (k(0.9), k(y)), sw, col);
                b.circle(k(x), k(y), k(0.22), col);
            }
        }
        Icon::Book => {
            b.stroke_poly(&[(k(-0.9), k(-0.7)), (k(-0.05), k(-0.55)), (k(-0.05), k(0.8)), (k(-0.9), k(0.65))], sw, col);
            b.stroke_poly(&[(k(0.9), k(-0.7)), (k(0.05), k(-0.55)), (k(0.05), k(0.8)), (k(0.9), k(0.65))], sw, col);
            b.line((0.0, k(-0.55)), (0.0, k(0.8)), sw, col);
        }
        Icon::Wrench => {
            b.line((k(-0.75), k(0.75)), (k(0.15), k(-0.15)), sw * 1.6, col);
            b.arc(k(0.4), k(-0.4), k(0.4), 120.0, 420.0, sw * 1.4, col);
        }
        Icon::Target => {
            b.ring(0.0, 0.0, k(0.85), sw, col);
            b.ring(0.0, 0.0, k(0.45), sw, col);
            b.circle(0.0, 0.0, k(0.12), col);
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                b.line((dx * k(0.85), dy * k(0.85)), (dx * k(1.0), dy * k(1.0)), sw, col);
            }
        }
        Icon::Hourglass => {
            b.fill(&[(k(-0.6), k(-0.85)), (k(0.6), k(-0.85)), (0.0, 0.0)], col);
            b.fill(&[(0.0, 0.0), (k(0.6), k(0.85)), (k(-0.6), k(0.85))], col);
        }
        Icon::Spinner => {
            let a0 = phase * 360.0;
            b.arc(0.0, 0.0, k(0.75), a0, a0 + 270.0, sw * 1.3, col);
        }
        Icon::Star => {
            let pt = |i: usize, r: f32| {
                let a = (-90.0 + i as f32 * 36.0).to_radians();
                (r * a.cos(), r * a.sin())
            };
            for i in 0..5 {
                let (p0, p1, p2) = (pt(2 * i, k(0.95)), pt(2 * i + 1, k(0.4)), pt(2 * i + 2, k(0.95)));
                let p3 = pt(2 * i + 3, k(0.4));
                let _ = p3;
                b.fill(&[(0.0, 0.0), p0, p1], col);
                b.fill(&[(0.0, 0.0), p1, p2], col);
            }
        }
        Icon::Neuron => {
            b.circle(k(-0.25), 0.0, k(0.32), col);
            for e in [(-0.9, -0.6), (-0.95, 0.15), (-0.6, 0.75)] {
                b.line((k(-0.25), 0.0), (k(e.0), k(e.1)), sw, col);
            }
            b.line((k(0.05), 0.0), (k(0.85), 0.0), sw * 1.2, col);
            b.circle(k(0.9), 0.0, k(0.14), col);
        }
        Icon::KindNeuron => b.circle(0.0, 0.0, k(0.55), col),
        Icon::KindInput => b.fill(&[(0.0, k(-0.65)), (k(0.65), 0.0), (0.0, k(0.65)), (k(-0.65), 0.0)], col),
        Icon::Gauge => {
            b.arc(0.0, 0.0, k(0.85), 180.0, 360.0, sw, col);
            b.line((0.0, k(0.25)), (k(0.45), k(-0.45)), sw * 1.2, col);
            b.circle(0.0, k(0.25), k(0.12), col);
        }
        Icon::Dot => b.circle(0.0, 0.0, k(0.4), col),
        Icon::Ring => b.ring(0.0, 0.0, k(0.4), sw, col),
        Icon::Home => {
            b.poly(&[(k(-0.85), k(-0.05)), (0.0, k(-0.85)), (k(0.85), k(-0.05))], sw, col);
            b.poly(&[(k(-0.6), k(-0.25)), (k(-0.6), k(0.8)), (k(0.6), k(0.8)), (k(0.6), k(-0.25))], sw, col);
        }
        Icon::More => {
            for x in [-0.6, 0.0, 0.6] {
                b.circle(k(x), 0.0, k(0.14), col);
            }
        }
        Icon::Pencil => {
            b.line((k(-0.7), k(0.7)), (k(0.55), k(-0.55)), sw * 1.8, col);
            b.fill(&[(k(-0.85), k(0.85)), (k(-0.75), k(0.45)), (k(-0.45), k(0.75))], col);
        }
    }
    let _ = (b.col, b.on, b.sw);
    b.out
}

pub fn shapes(icon: Icon, c: Pos2, s: f32, col: Color32, phase: f32) -> Vec<Shape> {
    shapes2(icon, c, s, col, Color32::BLACK, phase)
}

pub fn paint(p: &Painter, c: Pos2, s: f32, icon: Icon, col: Color32) {
    p.extend(shapes(icon, c, s, col, 0.0));
}

pub fn paint2(p: &Painter, c: Pos2, s: f32, icon: Icon, col: Color32, on: Color32) {
    p.extend(shapes2(icon, c, s, col, on, 0.0));
}

pub fn paint_spinner(p: &Painter, c: Pos2, s: f32, col: Color32, now_s: f64) {
    p.extend(shapes(Icon::Spinner, c, s, col, now_s.fract() as f32));
}

// ---------------------------------------------------------------- component icons

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompIcon {
    Lif,
    LifCurr,
    PerfectIf,
    AdaptiveLif,
    Adex,
    Izhikevich,
    Qif,
    Hh,
    RateUnit,
    ResonateFire,
    SurrogateLif,
    Poisson,
    RegularInput,
    BurstInput,
    SingleSpike,
    ExpCond,
    ExpCondStdp,
    /// Generated per-synapse learning rules (`Kind::Plasticity`: book STDP variants, Hebb rate rule, BCM).
    PlasticRule,
    ExpCurr,
    ExpCurrInh,
    AlphaCurr,
    DeltaCurr,
    StimStep,
    StimPulses,
    StimRamp,
    StimSine,
    StimDc,
    StimAlpha,
    CablePassive,
    CableHh,
    Spiral2D,
    LimitCycle,
    Butterfly,
    Orbits,
    CondNeuron,
    HhBook,
    VClamp,
    RcCircuit,
    Nernst,
    LifVariant,
    Izh2007,
    LifNoise,
    AlphaCond,
    AlphaCondInh,
    AlphaDirect,
    DualExp,
    ExpCondGen,
    TraceEuler,
    Quantal,
    PoissonRef,
    PoissonInhom,
    PoissonCorr,
    FallbackNeuron,
    FallbackInput,
    FallbackSynapse,
    FallbackOther,
}

pub const ALL_COMP: [CompIcon; 56] = [
    CompIcon::Lif,
    CompIcon::LifCurr,
    CompIcon::PerfectIf,
    CompIcon::AdaptiveLif,
    CompIcon::Adex,
    CompIcon::Izhikevich,
    CompIcon::Qif,
    CompIcon::Hh,
    CompIcon::RateUnit,
    CompIcon::ResonateFire,
    CompIcon::SurrogateLif,
    CompIcon::Poisson,
    CompIcon::RegularInput,
    CompIcon::BurstInput,
    CompIcon::SingleSpike,
    CompIcon::ExpCond,
    CompIcon::ExpCondStdp,
    CompIcon::PlasticRule,
    CompIcon::ExpCurr,
    CompIcon::ExpCurrInh,
    CompIcon::AlphaCurr,
    CompIcon::DeltaCurr,
    CompIcon::StimStep,
    CompIcon::StimPulses,
    CompIcon::StimRamp,
    CompIcon::StimSine,
    CompIcon::StimDc,
    CompIcon::StimAlpha,
    CompIcon::CablePassive,
    CompIcon::CableHh,
    CompIcon::Spiral2D,
    CompIcon::LimitCycle,
    CompIcon::Butterfly,
    CompIcon::Orbits,
    CompIcon::CondNeuron,
    CompIcon::HhBook,
    CompIcon::VClamp,
    CompIcon::RcCircuit,
    CompIcon::Nernst,
    CompIcon::LifVariant,
    CompIcon::Izh2007,
    CompIcon::LifNoise,
    CompIcon::AlphaCond,
    CompIcon::AlphaCondInh,
    CompIcon::AlphaDirect,
    CompIcon::DualExp,
    CompIcon::ExpCondGen,
    CompIcon::TraceEuler,
    CompIcon::Quantal,
    CompIcon::PoissonRef,
    CompIcon::PoissonInhom,
    CompIcon::PoissonCorr,
    CompIcon::FallbackNeuron,
    CompIcon::FallbackInput,
    CompIcon::FallbackSynapse,
    CompIcon::FallbackOther,
];

impl CompIcon {
    /// Kind family of the icon (neuron / input / synapse / other).
    pub fn kind(self) -> Kind {
        use CompIcon::*;
        match self {
            Lif | LifCurr | PerfectIf | AdaptiveLif | Adex | Izhikevich | Qif | Hh | RateUnit | ResonateFire | SurrogateLif | FallbackNeuron => Kind::Neuron,
            CablePassive | CableHh | Spiral2D | LimitCycle | Butterfly | Orbits | CondNeuron | HhBook | VClamp | RcCircuit | Nernst | LifVariant | Izh2007 | LifNoise => Kind::Neuron,
            Poisson | RegularInput | BurstInput | SingleSpike | FallbackInput => Kind::Input,
            PoissonRef | PoissonInhom | PoissonCorr => Kind::Input,
            ExpCond | ExpCondStdp | ExpCurr | ExpCurrInh | AlphaCurr | DeltaCurr | FallbackSynapse => Kind::Synapse,
            // Electrodes (book.stim_*) are synapse-kind components.
            StimStep | StimPulses | StimRamp | StimSine | StimDc | StimAlpha => Kind::Synapse,
            AlphaCond | AlphaCondInh | AlphaDirect | DualExp | ExpCondGen | TraceEuler | Quantal => Kind::Synapse,
            PlasticRule => Kind::Plasticity,
            FallbackOther => Kind::Neuron,
        }
    }

    pub fn is_fallback(self) -> bool {
        matches!(self, CompIcon::FallbackNeuron | CompIcon::FallbackInput | CompIcon::FallbackSynapse | CompIcon::FallbackOther)
    }
}

/// Book components (`book.*`), matched on the full id.
fn book_comp_icon(id: &str) -> Option<CompIcon> {
    Some(match id {
        "book.stim_step" => CompIcon::StimStep,
        "book.stim_pulse_train" => CompIcon::StimPulses,
        "book.stim_ramp" => CompIcon::StimRamp,
        "book.stim_sine" => CompIcon::StimSine,
        "book.stim_dc" => CompIcon::StimDc,
        "book.stim_alpha" => CompIcon::StimAlpha,
        "book.linear_osc" | "book.damped_spring" => CompIcon::Spiral2D,
        "book.vanderpol" | "book.fhn" => CompIcon::LimitCycle,
        "book.lorenz" => CompIcon::Butterfly,
        "book.lotka_volterra" => CompIcon::Orbits,
        "book.lif_cond" | "book.izh2007_cond" | "book.izh2007_cond_si" => CompIcon::CondNeuron,
        "book.hh_book" => CompIcon::HhBook,
        "book.hh_vclamp" => CompIcon::VClamp,
        "book.rc_circuit" => CompIcon::RcCircuit,
        "book.nernst" => CompIcon::Nernst,
        "book.lif_analytic" | "book.lif_norm_euler" | "book.lif_norm_exact" => CompIcon::LifVariant,
        "book.izhikevich2007" | "book.izhikevich2007_gs" => CompIcon::Izh2007,
        "book.lif_noise" => CompIcon::LifNoise,
        "book.alpha_cond" | "book.alpha_cond_site" => CompIcon::AlphaCond,
        "book.alpha_cond_inh" | "book.alpha_cond_inh_site" => CompIcon::AlphaCondInh,
        "book.alpha_direct" => CompIcon::AlphaDirect,
        "book.dual_exp_cond" => CompIcon::DualExp,
        "book.exp_cond_gen" => CompIcon::ExpCondGen,
        "book.exp_trace_euler" => CompIcon::TraceEuler,
        "book.quantal_syn" => CompIcon::Quantal,
        "book.poisson_ref" => CompIcon::PoissonRef,
        "book.poisson_inhom" => CompIcon::PoissonInhom,
        "book.poisson_corr" => CompIcon::PoissonCorr,
        "book.stdp_mult_alpha" | "book.stdp_mult_direct" | "book.stdp_inverted" | "book.hebb_rate" | "book.bcm"
        | "book.nmda_cond" | "book.stp_tm" | "book.ltp_early_late" => CompIcon::PlasticRule,
        _ => return None,
    })
}

/// Library ids with or without the "bionet." prefix; book ids with their full "book." id; unknown ids -> the
/// fallback of `kind`.
pub fn comp_icon(id: &str, kind: Kind) -> CompIcon {
    if let Some(icon) = book_comp_icon(id) {
        return icon;
    }
    let short = id.strip_prefix("bionet.").unwrap_or(id);
    match short {
        "lif" => CompIcon::Lif,
        "lif_curr" => CompIcon::LifCurr,
        "perfect_if" => CompIcon::PerfectIf,
        "adaptive_lif" => CompIcon::AdaptiveLif,
        "adex" => CompIcon::Adex,
        "izhikevich" => CompIcon::Izhikevich,
        "qif" => CompIcon::Qif,
        "hh" => CompIcon::Hh,
        "rate_unit" => CompIcon::RateUnit,
        "resonate_fire" => CompIcon::ResonateFire,
        "surrogate_lif" => CompIcon::SurrogateLif,
        "poisson" => CompIcon::Poisson,
        "regular_input" => CompIcon::RegularInput,
        "burst_input" => CompIcon::BurstInput,
        "single_spike" => CompIcon::SingleSpike,
        "exp_cond" => CompIcon::ExpCond,
        "exp_cond_stdp" => CompIcon::ExpCondStdp,
        "exp_curr" => CompIcon::ExpCurr,
        "exp_curr_inh" => CompIcon::ExpCurrInh,
        "alpha_curr" => CompIcon::AlphaCurr,
        "delta_curr" => CompIcon::DeltaCurr,
        "cable_passive" => CompIcon::CablePassive,
        "cable_hh" => CompIcon::CableHh,
        _ => match kind {
            Kind::Neuron => CompIcon::FallbackNeuron,
            Kind::Input => CompIcon::FallbackInput,
            Kind::Synapse => CompIcon::FallbackSynapse,
            _ => CompIcon::FallbackOther,
        },
    }
}

type Pt = (f32, f32);

struct D {
    min: Pos2,
    u: f32,
    fg: Color32,
    out: Vec<Shape>,
}

impl D {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.min + vec2(x, y) * self.u
    }
    fn w(&self, w: f32) -> f32 {
        (w * self.u).max(1.0)
    }
    fn cf(&mut self, x: f32, y: f32, r: f32, col: Color32) {
        self.out.push(Shape::circle_filled(self.p(x, y), r * self.u, col));
    }
    fn co(&mut self, x: f32, y: f32, r: f32, w: f32) {
        self.out.push(Shape::circle_stroke(self.p(x, y), r * self.u, Stroke::new(self.w(w), self.fg)));
    }
    fn l(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32) {
        self.pl(&[(x1, y1), (x2, y2)], w);
    }
    fn lc(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, col: Color32) {
        let st = Stroke::new(self.w(w), col);
        self.out.push(Shape::line_segment([self.p(x1, y1), self.p(x2, y2)], st));
    }
    fn pl(&mut self, pts: &[Pt], w: f32) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        let r = self.w(w) / 2.0;
        self.out.push(Shape::circle_filled(v[0], r, self.fg));
        self.out.push(Shape::circle_filled(v[v.len() - 1], r, self.fg));
        self.out.push(Shape::line(v, Stroke::new(self.w(w), self.fg)));
    }
    fn f(&mut self, pts: &[Pt]) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        self.out.push(Shape::Path(PathShape::convex_polygon(v, self.fg, Stroke::NONE)));
    }
    fn r(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, rad: f32, w: f32) {
        let rect = Rect::from_min_max(self.p(x1, y1), self.p(x2, y2));
        self.out.push(Shape::Rect(RectShape::stroke(rect, CornerRadius::same((rad * self.u).round().clamp(0.0, 255.0) as u8), Stroke::new(self.w(w), self.fg), StrokeKind::Inside)));
    }
    fn a(&mut self, cx: f32, cy: f32, rad: f32, a0: f32, a1: f32, w: f32) {
        self.pl(&arc_pts(cx, cy, rad, a0, a1), w);
    }
    fn h(&mut self, x: f32, y: f32, len: f32, dir: f32) {
        let pts = head((x, y), dir, len);
        self.f(&pts);
    }
}

fn neuron_trace(icon: CompIcon) -> (&'static [Pt], f32) {
    match icon {
        CompIcon::Lif | CompIcon::LifCurr | CompIcon::SurrogateLif => (&[(12.5, 17.0), (14.0, 14.6), (15.5, 13.2), (17.0, 12.4), (17.0, 5.0), (17.0, 18.5), (18.5, 15.6), (20.0, 14.0), (21.5, 13.0), (23.5, 12.4)], 1.6),
        CompIcon::PerfectIf => (&[(12.5, 18.0), (17.0, 10.5), (17.0, 5.0), (17.0, 18.5), (23.5, 11.0)], 1.6),
        CompIcon::AdaptiveLif => (&[(12.5, 17.0), (13.8, 12.0), (13.8, 5.0), (13.8, 17.5), (16.2, 12.0), (16.2, 5.0), (16.2, 17.5), (20.2, 12.0), (20.2, 5.0), (20.2, 17.5), (23.5, 14.0)], 1.4),
        CompIcon::Adex => (&[(12.5, 17.0), (13.2, 15.8), (13.6, 13.5), (13.8, 5.0), (13.8, 17.5), (15.4, 16.0), (16.0, 13.5), (16.2, 5.0), (16.2, 17.5), (18.8, 16.0), (19.9, 13.5), (20.2, 5.0), (20.2, 17.5), (23.5, 15.5)], 1.4),
        CompIcon::Izhikevich => (&[(12.5, 16.0), (13.6, 12.0), (13.6, 5.0), (13.9, 15.0), (15.0, 12.0), (15.0, 5.0), (15.3, 15.0), (16.4, 12.0), (16.4, 5.0), (16.7, 16.5), (23.5, 16.0)], 1.4),
        CompIcon::Qif => (&[(12.5, 14.0), (13.5, 15.2), (14.5, 15.6), (15.5, 15.2), (16.5, 13.8), (17.3, 11.5), (18.0, 8.0), (18.3, 5.0), (18.3, 18.5), (19.5, 17.5), (21.0, 16.6), (23.5, 16.2)], 1.6),
        CompIcon::Hh => (&[(12.5, 15.0), (14.5, 15.0), (15.5, 13.5), (16.3, 6.0), (17.0, 4.8), (17.8, 7.0), (18.6, 16.5), (19.6, 18.0), (21.0, 16.4), (23.5, 15.2)], 1.6),
        CompIcon::RateUnit => (&[(12.5, 18.0), (15.0, 17.6), (16.6, 16.4), (17.6, 14.0), (18.4, 10.5), (19.4, 8.0), (21.0, 6.8), (23.5, 6.4)], 1.6),
        CompIcon::ResonateFire => (&[(12.5, 13.0), (13.5, 11.8), (14.5, 13.0), (15.5, 14.4), (16.5, 12.6), (17.5, 10.6), (18.5, 13.0), (19.3, 15.4), (20.3, 11.0), (20.8, 5.0), (20.8, 18.5), (23.5, 14.0)], 1.4),
        _ => (&[], 0.0),
    }
}

/// Pure. Design box 24x24 with origin at the top-left; point (x, y) maps to rect.min + (x, y) * u.
pub fn comp_icon_shapes(icon: CompIcon, rect: Rect, fg: Color32, bg: Color32) -> Vec<Shape> {
    let mut d = D { min: rect.min, u: rect.width() / 24.0, fg, out: Vec::new() };
    use CompIcon::*;
    match icon {
        Lif | LifCurr | PerfectIf | AdaptiveLif | Adex | Izhikevich | Qif | Hh | RateUnit | ResonateFire | SurrogateLif | FallbackNeuron => {
            if icon == RateUnit {
                d.co(7.5, 12.0, 4.2, 1.6);
            } else {
                d.cf(7.5, 12.0, 4.2, fg);
            }
            if icon == FallbackNeuron {
                d.l(11.7, 12.0, 21.0, 12.0, 1.8);
                d.cf(21.8, 12.0, 1.6, fg);
            } else {
                d.pl(&[(4.4, 9.2), (2.6, 7.0), (1.2, 6.4)], 1.5);
                d.pl(&[(4.4, 14.8), (2.6, 17.0), (1.2, 17.6)], 1.5);
                let (pts, w) = neuron_trace(icon);
                d.pl(pts, w);
            }
            match icon {
                Adex => d.l(13.0, 21.0, 23.0, 21.0, 1.4),
                LifCurr => d.f(&[(20.5, 19.0), (23.5, 19.0), (23.5, 22.0), (20.5, 22.0)]),
                SurrogateLif => {
                    d.a(20.5, 19.5, 2.6, 200.0, 470.0, 1.3);
                    let a = 470.0f32.to_radians();
                    let tip = (20.5 + 2.6 * a.cos(), 19.5 + 2.6 * a.sin());
                    d.h(tip.0, tip.1, 2.2, 470.0 + 90.0);
                }
                _ => {}
            }
        }
        Poisson | RegularInput | BurstInput | SingleSpike | FallbackInput => {
            let ticks: &[(f32, f32)] = match icon {
                Poisson => &[(15.0, 9.0), (16.6, 12.0), (21.0, 8.0)],
                RegularInput => &[(3.0, 7.0), (7.5, 7.0), (12.0, 7.0), (16.5, 7.0), (21.0, 7.0)],
                BurstInput => &[(3.0, 7.0), (4.8, 7.0), (6.6, 7.0), (14.0, 7.0), (15.8, 7.0), (17.6, 7.0)],
                FallbackInput => &[(10.0, 9.0), (15.0, 9.0), (20.0, 9.0)],
                _ => &[],
            };
            if icon == SingleSpike {
                d.l(12.0, 4.0, 12.0, 19.5, 2.2);
                d.cf(12.0, 4.0, 1.6, fg);
            } else {
                d.l(1.5, 19.5, 22.5, 19.5, 1.2);
            }
            if icon == Poisson {
                d.r(1.5, 3.5, 12.5, 14.5, 2.5, 1.6);
                for (x, y) in [(4.5, 6.5), (7.0, 9.0), (9.5, 11.5)] {
                    d.cf(x, y, 1.2, fg);
                }
            }
            if icon == FallbackInput {
                d.f(&[(2.0, 6.0), (5.0, 6.0), (5.0, 19.5), (2.0, 19.5)]);
            }
            for (x, top) in ticks {
                d.l(*x, *top, *x, 19.5, 1.8);
            }
        }
        ExpCond | ExpCondStdp | PlasticRule | ExpCurr | ExpCurrInh | AlphaCurr | DeltaCurr | FallbackSynapse => {
            let hollow = matches!(icon, ExpCond | ExpCondStdp); // PlasticRule: filled terminal + learning arrow
            let minus = icon == ExpCurrInh;
            d.l(6.0, 1.5, 6.0, 5.0, 1.6);
            if hollow {
                d.co(6.0, 8.6, 3.6, 1.6);
            } else {
                d.cf(6.0, 8.6, 3.6, fg);
            }
            d.pl(&[(1.5, 15.5), (6.0, 13.8), (10.5, 15.5)], 1.8);
            let sign = if hollow { fg } else { bg };
            d.lc(4.4, 8.6, 7.6, 8.6, 1.3, sign);
            if !minus {
                d.lc(6.0, 7.0, 6.0, 10.2, 1.3, sign);
            }
            if icon == ExpCurrInh {
                d.l(11.5, 6.0, 23.5, 6.0, 1.0);
            } else {
                d.l(11.5, 20.0, 23.5, 20.0, 1.0);
            }
            match icon {
                ExpCond | ExpCondStdp | PlasticRule | ExpCurr => d.pl(&[(12.5, 20.0), (12.5, 6.0), (14.0, 10.0), (16.0, 13.4), (18.0, 15.6), (20.0, 17.2), (23.5, 18.6)], 1.6),
                ExpCurrInh => d.pl(&[(12.5, 6.0), (12.5, 19.0), (14.0, 15.0), (16.0, 11.6), (18.0, 9.4), (20.0, 7.8), (23.5, 6.6)], 1.6),
                AlphaCurr => d.pl(&[(12.0, 20.0), (13.5, 14.0), (15.0, 9.0), (16.5, 7.8), (18.0, 9.6), (20.0, 13.6), (23.5, 18.0)], 1.6),
                DeltaCurr => {
                    d.l(17.5, 20.0, 17.5, 6.0, 2.2);
                    d.h(17.5, 6.0, 2.4, 270.0);
                }
                _ => d.l(12.5, 13.0, 23.5, 13.0, 1.6),
            }
            if matches!(icon, ExpCondStdp | PlasticRule) {
                d.a(20.0, 6.5, 2.6, 200.0, 470.0, 1.3);
                let a = 470.0f32.to_radians();
                d.h(20.0 + 2.6 * a.cos(), 6.5 + 2.6 * a.sin(), 2.2, 560.0);
            }
        }
        FallbackOther => {
            d.r(3.0, 3.0, 21.0, 21.0, 4.0, 1.6);
            d.cf(12.0, 12.0, 3.0, fg);
        }
        _ => book_icon(&mut d, icon, bg),
    }
    d.out
}

/// Soma disc at the left with two dendrites (shared by the neuron glyphs).
fn soma(d: &mut D) {
    let fg = d.fg;
    d.cf(7.5, 12.0, 4.2, fg);
    d.pl(&[(4.4, 9.2), (2.6, 7.0), (1.2, 6.4)], 1.5);
    d.pl(&[(4.4, 14.8), (2.6, 17.0), (1.2, 17.6)], 1.5);
}

/// Presynaptic stem + knob (hollow = conductance) + cleft + sign (shared by the synapse glyphs).
fn syn_knob(d: &mut D, hollow: bool, minus: bool, bg: Color32) {
    let fg = d.fg;
    d.l(6.0, 1.5, 6.0, 5.0, 1.6);
    if hollow {
        d.co(6.0, 8.6, 3.6, 1.6);
    } else {
        d.cf(6.0, 8.6, 3.6, fg);
    }
    d.pl(&[(1.5, 15.5), (6.0, 13.8), (10.5, 15.5)], 1.8);
    let sign = if hollow { fg } else { bg };
    d.lc(4.4, 8.6, 7.6, 8.6, 1.3, sign);
    if !minus {
        d.lc(6.0, 7.0, 6.0, 10.2, 1.3, sign);
    }
}

/// Closed ellipse polyline (first point == last point).
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pt> {
    (0..=32)
        .map(|i| {
            let a = i as f32 / 32.0 * std::f32::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// Book components (electrodes, oscillators, book neuron/synapse/input variants) and the cable components.
fn book_icon(d: &mut D, icon: CompIcon, bg: Color32) {
    use std::f32::consts::PI;
    use CompIcon::*;
    let fg = d.fg;
    match icon {
        StimStep | StimPulses | StimRamp | StimSine | StimDc | StimAlpha => {
            // electrode: holder, thin needle, filled tapered tip
            d.l(1.4, 1.4, 3.6, 3.6, 2.2);
            d.l(3.6, 3.6, 6.5, 6.5, 1.2);
            d.f(&[(6.9, 5.9), (9.2, 9.2), (5.9, 6.9)]);
            d.l(11.0, 20.0, 23.5, 20.0, 1.0);
            let wave: Vec<Pt> = match icon {
                StimStep => vec![(11.5, 20.0), (15.5, 20.0), (15.5, 10.0), (23.5, 10.0)],
                StimPulses => vec![
                    (11.5, 20.0),
                    (12.5, 20.0),
                    (12.5, 11.0),
                    (14.5, 11.0),
                    (14.5, 20.0),
                    (16.5, 20.0),
                    (16.5, 11.0),
                    (18.5, 11.0),
                    (18.5, 20.0),
                    (20.5, 20.0),
                    (20.5, 11.0),
                    (22.5, 11.0),
                    (22.5, 20.0),
                    (23.5, 20.0),
                ],
                StimRamp => vec![(11.5, 20.0), (13.5, 20.0), (21.5, 10.0), (21.5, 20.0), (23.5, 20.0)],
                StimSine => (0..=24)
                    .map(|i| {
                        let t = i as f32 / 24.0;
                        (11.5 + 12.0 * t, 15.0 - 4.5 * (t * 3.0 * PI).sin())
                    })
                    .collect(),
                StimDc => vec![(11.5, 20.0), (11.5, 11.0), (23.5, 11.0)],
                _ => vec![(11.5, 20.0), (13.0, 20.0), (14.2, 14.0), (15.5, 10.2), (16.8, 9.4), (18.2, 10.8), (20.0, 14.6), (21.8, 17.6), (23.5, 19.0)],
            };
            d.pl(&wave, 1.6);
        }
        CablePassive | CableHh => {
            for x0 in [1.5f32, 9.25, 17.0] {
                d.r(x0, 9.5, x0 + 5.5, 15.5, 1.2, 1.5);
            }
            d.l(7.0, 12.5, 9.25, 12.5, 1.4);
            d.l(14.75, 12.5, 17.0, 12.5, 1.4);
            if icon == CablePassive {
                for (x, r) in [(4.25, 1.7), (12.0, 1.2), (19.75, 0.7)] {
                    d.cf(x, 12.5, r, fg);
                }
            } else {
                d.pl(&[(17.0, 7.0), (18.6, 7.0), (19.6, 1.8), (20.6, 8.2), (21.4, 7.0), (22.5, 7.0)], 1.3);
            }
        }
        Spiral2D | LimitCycle | Butterfly | Orbits => {
            d.pl(&[(2.5, 2.5), (2.5, 21.5), (21.5, 21.5)], 1.2);
            let (cx, cy): (f32, f32) = (13.5, 11.5);
            match icon {
                Spiral2D => {
                    let pts: Vec<Pt> = (0..=48)
                        .map(|i| {
                            let t = i as f32 / 48.0;
                            let a = t * 4.0 * PI;
                            let r = 8.0 * (1.0 - 0.85 * t);
                            (cx + r * a.cos(), cy + r * a.sin())
                        })
                        .collect();
                    d.pl(&pts, 1.4);
                    d.cf(cx, cy, 1.0, fg);
                }
                LimitCycle => {
                    let pts: Vec<Pt> = (0..=32)
                        .map(|i| {
                            let a = i as f32 / 32.0 * 2.0 * PI;
                            (cx + 7.5 * a.cos(), cy + 5.5 * a.sin() - 1.5 * (2.0 * a).sin())
                        })
                        .collect();
                    d.pl(&pts, 1.5);
                    d.h(12.0, 17.0, 2.8, 180.0);
                    d.co(cx, cy, 1.0, 1.0);
                }
                Butterfly => {
                    for (a, ys, w) in [(8.5f32, 2.0f32, 1.5f32), (5.5, 1.7, 1.1)] {
                        let pts: Vec<Pt> = (0..=48)
                            .map(|i| {
                                let t = i as f32 / 48.0 * 2.0 * PI;
                                let s = 1.0 + t.sin() * t.sin();
                                (cx + a * t.cos() / s, cy + ys * a * t.sin() * t.cos() / s)
                            })
                            .collect();
                        d.pl(&pts, w);
                    }
                }
                _ => {
                    for (rx, ry, w) in [(8.0f32, 6.5f32, 1.4f32), (5.2, 4.2, 1.3), (2.6, 2.1, 1.2)] {
                        d.pl(&ellipse(cx + 0.5, cy, rx, ry), w);
                    }
                    d.cf(cx + 0.5, cy, 0.8, fg);
                }
            }
        }
        CondNeuron | HhBook | VClamp | LifVariant | Izh2007 | LifNoise => {
            soma(d);
            match icon {
                CondNeuron => {
                    let (pts, w) = neuron_trace(Lif);
                    d.pl(pts, w);
                    d.l(15.5, 20.8, 19.1, 20.8, 1.3);
                    d.co(21.0, 20.8, 1.9, 1.3);
                }
                HhBook => {
                    let (pts, w) = neuron_trace(Hh);
                    d.pl(pts, w);
                    d.r(12.8, 18.6, 16.4, 22.2, 0.6, 1.2);
                    d.l(13.8, 20.4, 15.4, 20.4, 1.0);
                }
                VClamp => {
                    d.pl(&[(12.5, 15.0), (13.5, 15.0), (13.5, 5.0), (23.5, 5.0)], 1.6);
                    d.pl(&[(13.5, 20.0), (15.0, 15.5), (17.0, 12.5), (19.5, 10.8), (23.5, 10.0)], 1.3);
                    d.pl(&[(13.5, 11.0), (15.5, 14.5), (18.0, 17.0), (20.5, 18.4), (23.5, 19.2)], 1.3);
                }
                LifVariant => {
                    let (pts, w) = neuron_trace(Lif);
                    d.pl(pts, w);
                    d.pl(&[(19.0, 22.5), (20.5, 22.5), (20.5, 21.0), (22.0, 21.0), (22.0, 19.5), (23.5, 19.5)], 1.2);
                }
                Izh2007 => {
                    let (pts, w) = neuron_trace(Izhikevich);
                    d.pl(pts, w);
                    d.a(21.0, 19.0, 2.2, 0.0, 180.0, 1.2);
                }
                _ => d.pl(
                    &[(12.5, 16.0), (13.3, 13.5), (14.1, 15.8), (14.9, 12.8), (15.7, 14.6), (16.5, 11.2), (17.3, 13.4), (18.1, 10.0), (18.9, 12.6), (19.7, 9.4), (20.5, 12.0), (21.3, 10.4), (22.1, 13.2), (23.0, 11.0)],
                    1.3,
                ),
            }
        }
        RcCircuit => {
            d.l(2.5, 4.0, 21.5, 4.0, 1.5);
            d.l(2.5, 20.0, 21.5, 20.0, 1.5);
            d.cf(2.5, 4.0, 1.3, fg);
            d.cf(2.5, 20.0, 1.3, fg);
            // resistor branch
            d.pl(&[(7.0, 4.0), (7.0, 6.5), (9.4, 7.75), (4.6, 10.25), (9.4, 12.75), (4.6, 15.25), (7.0, 16.5), (7.0, 20.0)], 1.4);
            // capacitor branch
            d.l(17.0, 4.0, 17.0, 10.8, 1.4);
            d.l(13.5, 10.8, 20.5, 10.8, 1.8);
            d.l(13.5, 13.2, 20.5, 13.2, 1.8);
            d.l(17.0, 13.2, 17.0, 20.0, 1.4);
        }
        Nernst => {
            d.l(1.5, 12.0, 10.0, 12.0, 1.4);
            d.l(10.0, 4.5, 10.0, 19.5, 1.8);
            d.l(14.0, 8.0, 14.0, 16.0, 2.4);
            d.l(14.0, 12.0, 22.5, 12.0, 1.4);
            for (x, y) in [(4.5, 6.0), (19.0, 5.5), (20.0, 18.5)] {
                d.cf(x, y, 1.4, fg);
            }
        }
        AlphaCond | AlphaCondInh | AlphaDirect | DualExp | ExpCondGen | TraceEuler => {
            syn_knob(d, icon != TraceEuler, icon == AlphaCondInh, bg);
            if icon == AlphaCondInh {
                d.l(11.5, 6.0, 23.5, 6.0, 1.0);
            } else {
                d.l(11.5, 20.0, 23.5, 20.0, 1.0);
            }
            match icon {
                AlphaCond => d.pl(&[(12.0, 20.0), (13.5, 14.0), (15.0, 9.0), (16.5, 7.8), (18.0, 9.6), (20.0, 13.6), (23.5, 18.0)], 1.6),
                AlphaCondInh => d.pl(&[(12.0, 6.0), (13.5, 12.0), (15.0, 17.0), (16.5, 18.2), (18.0, 16.4), (20.0, 12.4), (23.5, 8.0)], 1.6),
                AlphaDirect => {
                    for x0 in [12.0f32, 15.5, 19.0] {
                        d.pl(&[(x0, 20.0), (x0 + 1.0, 15.0), (x0 + 1.8, 13.0), (x0 + 2.6, 14.5), (x0 + 3.6, 18.0), (x0 + 4.5, 19.6)], 1.3);
                    }
                }
                DualExp => {
                    d.pl(&[(12.0, 20.0), (13.0, 16.0), (14.2, 11.5), (15.5, 9.0), (16.8, 8.6), (18.5, 10.6), (20.5, 13.8), (23.5, 17.0)], 1.6);
                    d.l(15.5, 20.0, 15.5, 22.5, 1.2);
                    d.l(20.5, 20.0, 20.5, 22.5, 1.2);
                }
                ExpCondGen => {
                    d.pl(&[(12.5, 20.0), (12.5, 6.0), (14.0, 10.0), (16.0, 13.4), (18.0, 15.6), (20.0, 17.2), (23.5, 18.6)], 1.6);
                    d.co(20.5, 7.0, 1.8, 1.3);
                    for k in 0..6 {
                        let a = (k as f32 * 60.0).to_radians();
                        d.l(20.5 + 2.4 * a.cos(), 7.0 + 2.4 * a.sin(), 20.5 + 3.3 * a.cos(), 7.0 + 3.3 * a.sin(), 1.3);
                    }
                }
                _ => d.pl(
                    &[(12.5, 20.0), (12.5, 6.0), (14.5, 6.0), (14.5, 11.0), (16.5, 11.0), (16.5, 14.2), (18.5, 14.2), (18.5, 16.4), (20.5, 16.4), (20.5, 17.8), (22.5, 17.8), (22.5, 18.8), (23.5, 18.8)],
                    1.4,
                ),
            }
        }
        Quantal => {
            d.l(12.0, 1.2, 12.0, 4.5, 1.6);
            d.co(12.0, 10.0, 5.2, 1.6);
            for (x, y) in [(10.0, 9.0), (14.0, 9.0), (12.0, 12.4)] {
                d.cf(x, y, 1.2, fg);
            }
            d.pl(&[(4.5, 19.0), (12.0, 17.4), (19.5, 19.0)], 1.8);
            for (x, y) in [(10.0, 21.8), (14.2, 22.2)] {
                d.cf(x, y, 1.2, fg);
            }
        }
        PoissonRef | PoissonInhom | PoissonCorr => {
            d.l(1.5, 19.5, 22.5, 19.5, 1.2);
            d.r(1.5, 3.5, 12.5, 14.5, 2.5, 1.6);
            for (x, y) in [(4.5, 6.5), (7.0, 9.0), (9.5, 11.5)] {
                d.cf(x, y, 1.2, fg);
            }
            let ticks: &[(f32, f32)] = match icon {
                PoissonRef => &[(14.5, 8.0), (19.0, 9.0), (23.0, 7.0)],
                PoissonInhom => &[(16.0, 12.0), (17.6, 7.5), (19.2, 7.0), (21.0, 12.0)],
                _ => &[(15.0, 13.5), (18.0, 13.5), (21.5, 13.5)],
            };
            for (x, top) in ticks {
                d.l(*x, *top, *x, 19.5, 1.8);
            }
            match icon {
                PoissonRef => {
                    // dead time after the first spike
                    d.l(14.5, 22.2, 17.5, 22.2, 1.2);
                    d.l(17.5, 21.2, 17.5, 23.2, 1.0);
                }
                PoissonInhom => {
                    let env: Vec<Pt> = (0..=20)
                        .map(|i| {
                            let x = 13.0 + 10.5 * i as f32 / 20.0;
                            (x, 15.0 - 10.0 * (-((x - 18.5) / 2.8).powi(2)).exp())
                        })
                        .collect();
                    d.pl(&env, 1.2);
                }
                _ => {
                    d.l(14.0, 11.0, 23.0, 11.0, 1.2);
                    for x in [15.0f32, 18.0, 21.5] {
                        d.l(x, 5.0, x, 11.0, 1.8);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Tile (fill kind_X_soft, icon kind_X, padding 2 units).
pub fn comp_tile(ui: &mut Ui, icon: CompIcon, kind: Kind, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_comp_tile(ui.painter(), rect, icon, kind, &crate::theme::tokens(ui.ctx()), false);
    resp
}

pub fn paint_comp_tile(p: &Painter, rect: Rect, icon: CompIcon, kind: Kind, t: &crate::theme::Tokens, greyed: bool) {
    let u = rect.width() / 24.0;
    let (fg, bg) = if greyed { (t.text_faint, t.bg_hover) } else { (t.kind_color(kind), t.kind_soft(kind)) };
    p.rect_filled(rect, CornerRadius::same((6.0 * u).round().clamp(0.0, 255.0) as u8), bg);
    p.extend(comp_icon_shapes(icon, rect.shrink(2.0 * u), fg, bg));
}

pub fn centered(c: Pos2, s: f32) -> Rect {
    Rect::from_center_size(c, vec2(s, s))
}

#[allow(dead_code)]
fn _unused(_: Pos2) -> Pos2 {
    pos2(0.0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_shapes() {
        let c = pos2(50.0, 50.0);
        let lim = Rect::from_center_size(c, vec2(16.0, 16.0)).expand(3.0);
        for icon in ALL {
            let sh = shapes(icon, c, 16.0, Color32::WHITE, 0.3);
            assert!(!sh.is_empty(), "{icon:?}");
            let mut r = Rect::NOTHING;
            for s in &sh {
                r = r.union(s.visual_bounding_rect());
            }
            assert!(lim.contains_rect(r), "{icon:?}: {r:?}");
        }
    }

    #[test]
    fn all_listed() {
        fn idx(i: Icon) -> usize {
            match i {
                Icon::Play => 0,
                Icon::Pause => 1,
                Icon::Step => 2,
                Icon::Stop => 3,
                Icon::FastForward => 4,
                Icon::Build => 5,
                Icon::Fit => 6,
                Icon::ZoomIn => 7,
                Icon::ZoomOut => 8,
                Icon::Undo => 9,
                Icon::Redo => 10,
                Icon::Flip => 11,
                Icon::Tidy => 12,
                Icon::Settings => 13,
                Icon::Help => 14,
                Icon::Info => 15,
                Icon::Warning => 16,
                Icon::Error => 17,
                Icon::Success => 18,
                Icon::Check => 19,
                Icon::Close => 20,
                Icon::ChevronDown => 21,
                Icon::ChevronRight => 22,
                Icon::ChevronLeft => 23,
                Icon::ArrowRight => 24,
                Icon::Follow => 25,
                Icon::Probe => 26,
                Icon::Lesson => 27,
                Icon::Sliders => 28,
                Icon::Book => 29,
                Icon::Wrench => 30,
                Icon::Target => 31,
                Icon::Hourglass => 32,
                Icon::Spinner => 33,
                Icon::Star => 34,
                Icon::Neuron => 35,
                Icon::KindNeuron => 36,
                Icon::KindInput => 37,
                Icon::Gauge => 38,
                Icon::Dot => 39,
                Icon::Ring => 40,
                Icon::Home => 41,
                Icon::More => 42,
                Icon::Pencil => 43,
            }
        }
        for (i, icon) in ALL.iter().enumerate() {
            assert_eq!(idx(*icon), i);
        }
    }

    #[test]
    fn comp_icons_in_box() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(24.0, 24.0));
        for icon in ALL_COMP {
            let sh = comp_icon_shapes(icon, rect, Color32::WHITE, Color32::BLACK);
            assert!(!sh.is_empty(), "{icon:?}");
            let mut r = Rect::NOTHING;
            for s in &sh {
                r = r.union(s.visual_bounding_rect());
            }
            assert!(rect.expand(1.5).contains_rect(r), "{icon:?}: {r:?}");
        }
    }

    #[test]
    fn every_library_component_has_icon() {
        let (cat, _) = crate::library::load_catalog();
        // Every catalog component (library `bionet.*`, cable and book `book.*`) must have a bespoke icon; the
        // per-kind fallback is only for user components loaded at runtime.
        for ir in cat.all() {
            assert!(!comp_icon(&ir.id, ir.kind).is_fallback(), "component {} needs an icon in icons.rs", ir.id);
        }
    }

    #[test]
    fn book_icon_kinds_match() {
        let (cat, _) = crate::library::load_catalog();
        for ir in cat.all() {
            assert_eq!(comp_icon(&ir.id, ir.kind).kind(), ir.kind, "component {}: icon kind differs from the .bn kind", ir.id);
        }
    }

    #[test]
    fn fallbacks_by_kind() {
        assert_eq!(comp_icon("x.unknown", Kind::Input), CompIcon::FallbackInput);
        assert_eq!(comp_icon("x.unknown", Kind::Neuron), CompIcon::FallbackNeuron);
        assert_eq!(comp_icon("x.unknown", Kind::Synapse), CompIcon::FallbackSynapse);
    }

    #[test]
    fn prefix_optional() {
        assert_eq!(comp_icon("lif", Kind::Neuron), comp_icon("bionet.lif", Kind::Neuron));
    }

    #[test]
    fn distinct_shapes() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(24.0, 24.0));
        let sigs: Vec<(CompIcon, String)> = ALL_COMP.iter().filter(|i| !i.is_fallback()).map(|i| (*i, format!("{:?}", comp_icon_shapes(*i, rect, Color32::WHITE, Color32::BLACK)))).collect();
        for i in 0..sigs.len() {
            for j in i + 1..sigs.len() {
                assert_ne!(sigs[i].1, sigs[j].1, "{:?} == {:?}", sigs[i].0, sigs[j].0);
            }
        }
    }
}
