use egui::{Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

pub const BG: Color32 = Color32::from_rgb(17, 19, 24);
pub const HEADER: Color32 = Color32::from_rgb(24, 27, 33);
const CARD: Color32 = Color32::from_rgb(29, 33, 41);
pub const SURFACE: Color32 = Color32::from_rgb(37, 42, 51);
pub const TEXT: Color32 = Color32::from_rgb(241, 242, 245);
pub const MUTED: Color32 = Color32::from_rgb(160, 165, 177);
pub const QUIET: Color32 = Color32::from_rgb(115, 121, 135);
pub const CPU: Color32 = Color32::from_rgb(91, 169, 245);
pub const GPU: Color32 = Color32::from_rgb(101, 205, 133);
pub const RAM: Color32 = Color32::from_rgb(171, 139, 232);
pub const TEMP: Color32 = Color32::from_rgb(233, 170, 88);
pub const GRID: Color32 = Color32::from_rgb(44, 49, 59);
pub const COMPACT: f32 = 434.;
pub const TWO_COLUMNS: f32 = 1060.;
pub fn padding(width: f32) -> f32 {
    if width < 580. { 14. } else { PAD }
}
pub const GAP: f32 = 20.;
pub const PAD: f32 = 24.;
pub const LABEL: f32 = 13.;
pub const VALUE: f32 = 19.;
pub const HERO: f32 = 44.;
pub const CURVE: f32 = 2.;
pub const FILL: f32 = 0.13;

pub fn area(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y), vec2(w, h))
}

pub fn card(ui: &Ui, r: Rect, pad: f32) -> Rect {
    let shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(42),
    };
    ui.painter().add(shadow.as_shape(r, 14));
    ui.painter().rect_filled(r, 14, CARD);
    r.shrink(pad)
}

pub fn label(ui: &Ui, r: Rect, value: &str, size: f32, color: Color32) {
    if !ui.is_rect_visible(r) {
        return;
    }
    let font = FontId::proportional(size);
    let painter = ui.painter();
    let mut galley = painter.layout_no_wrap(value.into(), font, color);
    if galley.size().x > r.width() {
        let fit = (size * r.width() / galley.size().x).max(12.);
        let mut job = egui::text::LayoutJob::simple_singleline(
            value.into(),
            FontId::proportional(fit),
            color,
        );
        job.wrap.max_width = r.width();
        job.wrap.max_rows = 1;
        galley = painter.layout_job(job);
        ui.interact(
            r,
            ui.scope_id().with((r.min.x.to_bits(), r.min.y.to_bits())),
            Sense::hover(),
        )
        .on_hover_text(value);
    }
    let origin = Align2::LEFT_CENTER
        .anchor_size(r.left_center(), galley.size())
        .min;
    painter.galley(origin, galley, color);
}

pub fn metric(ui: &Ui, r: Rect, name: &str, value: &str, color: Color32) {
    ui.painter().vline(
        r.left(),
        (r.top() + 4.)..=(r.bottom() - 4.),
        Stroke::new(1., GRID),
    );
    let w = r.width() - 14.;
    label(ui, area(r, 12., 0., w, 18.), name, LABEL, MUTED);
    label(
        ui,
        area(r, 12., 20., w, 27.),
        value,
        VALUE,
        if value == "N/D" { QUIET } else { color },
    );
}

pub fn bar(ui: &Ui, r: Rect, fraction: f32, color: Color32) {
    ui.painter()
        .rect_filled(r, 3, Color32::from_rgb(54, 60, 73));
    if fraction > 0. {
        ui.painter().rect_filled(
            area(r, 0., 0., r.width() * fraction.min(1.), r.height()),
            3,
            color,
        );
    }
}

pub enum Icon {
    Logo,
    Cpu,
    Gpu,
    Ram,
    Apps,
}

pub fn heading(ui: &Ui, r: Rect, icon: Icon, title: &str) {
    let p = ui.painter();
    let at = |x, y| pos2(r.left() + x, r.center().y + y);
    let color = match icon {
        Icon::Cpu => CPU,
        Icon::Gpu => GPU,
        Icon::Apps => Color32::from_rgb(198, 187, 222),
        _ => RAM,
    };
    let stroke = Stroke::new(1.8, color);
    let outline = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h)),
            3,
            stroke,
            StrokeKind::Inside,
        );
    };
    match icon {
        Icon::Logo => {
            p.rect_filled(
                Rect::from_center_size(at(12., 0.), vec2(34., 34.)),
                9,
                Color32::from_rgb(49, 51, 68),
            );
            for (i, h) in [8., 14., 20.].into_iter().enumerate() {
                p.rect_filled(
                    Rect::from_min_size(at(3. + i as f32 * 7., 10. - h), vec2(5., h)),
                    2,
                    [CPU, Color32::from_rgb(140, 146, 249), RAM][i],
                );
            }
        }
        Icon::Cpu => {
            outline(3., -9., 18., 18.);
            for a in [6_f32, 12., 18.] {
                for (x, y) in [(a, -9.), (a, 9.), (3., a - 12.), (21., a - 12.)] {
                    let v = if y.abs() == 9.0_f32 {
                        vec2(0., y.signum() * 3.)
                    } else {
                        vec2((x - 12.).signum() * 3., 0.)
                    };
                    p.line_segment([at(x, y), at(x, y) + v], stroke);
                }
            }
        }
        Icon::Gpu => {
            outline(1., -8., 24., 16.);
            p.circle_stroke(at(17., 0.), 4., stroke);
            for y in [-3., 1.] {
                p.line_segment([at(4., y), at(9., y)], stroke);
            }
            p.line_segment([at(5., 10.), at(15., 10.)], stroke);
        }
        Icon::Ram => {
            outline(0., -8., 25., 15.);
            for x in [5., 10., 15., 20.] {
                p.line_segment([at(x, -4.), at(x, 2.)], stroke);
                p.line_segment([at(x, 7.), at(x, 10.)], stroke);
            }
        }
        Icon::Apps => {
            for y in [-5., 0., 5.] {
                p.line_segment([at(1., y), at(12., y + 5.)], stroke);
                p.line_segment([at(12., y + 5.), at(23., y)], stroke);
            }
            p.line_segment([at(1., -5.), at(12., -10.)], stroke);
            p.line_segment([at(12., -10.), at(23., -5.)], stroke);
        }
    }
    let logo = matches!(icon, Icon::Logo);
    let offset = if logo { 42. } else { 36. };
    label(
        ui,
        area(r, offset, 0., r.width() - offset, r.height()),
        title,
        if logo { 24. } else { 20. },
        TEXT,
    );
}
