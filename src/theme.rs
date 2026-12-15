//! Xar Design Master: shared graphite surfaces, cyan accents and window chrome.
use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

pub const WINDOW: Color32 = Color32::from_rgb(17, 23, 28);
pub const PANEL: Color32 = Color32::from_rgb(19, 24, 29);
pub const FIELD: Color32 = Color32::from_rgb(10, 15, 19);
pub const BORDER: Color32 = Color32::from_rgb(49, 59, 67);
pub const TEXT: Color32 = Color32::from_rgb(229, 234, 237);
pub const TITLE: Color32 = Color32::from_rgb(245, 248, 250);
pub const CYAN: Color32 = Color32::from_rgb(30, 207, 238);
pub const MUTED: Color32 = Color32::from_rgb(154, 168, 178);
pub const SUCCESS: Color32 = Color32::from_rgb(107, 221, 130);
pub const ERROR: Color32 = Color32::from_rgb(225, 125, 125);

// WallpaperXar-specific compact dimensions within XAR DESIGN MASTER 1.0.
pub const WINDOW_SIZE: [f32; 2] = [760.0, 540.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [680.0, 420.0];
pub const CONTROL_HEIGHT: f32 = 28.0;
pub const CONTROL_RADIUS: u8 = 4;

/// Use the system's installed Segoe UI on Windows. Do not redistribute fonts.
/// egui's bundled proportional font remains the fallback on every platform.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("XarBold".into()))
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut bold_family = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("WINDIR") {
        let directory = std::path::PathBuf::from(root).join("Fonts");
        if let Ok(bytes) = std::fs::read(directory.join("segoeui.ttf")) {
            fonts.font_data.insert("XarRegular".into(),egui::FontData::from_owned(bytes).into());
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0,"XarRegular".into());
        }
        if let Ok(bytes) = std::fs::read(directory.join("segoeuib.ttf")) {
            fonts.font_data.insert("XarBold".into(),egui::FontData::from_owned(bytes).into());
            bold_family.insert(0,"XarBold".into());
        }
    }
    fonts.families.insert(egui::FontFamily::Name("XarBold".into()),bold_family);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.indent = 16.0;
    style.spacing.icon_width = 16.0;
    style.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(13.0));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
    style.text_styles.insert(TextStyle::Heading, bold(19.0));

    let mut v = egui::Visuals::dark();
    v.panel_fill = WINDOW;
    v.window_fill = PANEL;
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = Color32::from_rgb(25, 32, 38);
    v.selection.bg_fill = Color32::from_rgb(20, 52, 62);
    v.selection.stroke = Stroke::new(1.0_f32, CYAN);
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    for (widget, fill, border) in [
        (&mut v.widgets.inactive, Color32::from_rgb(29, 36, 42), BORDER),
        (&mut v.widgets.hovered, Color32::from_rgb(35, 48, 57), CYAN),
        (&mut v.widgets.active, Color32::from_rgb(25, 58, 68), CYAN),
        (&mut v.widgets.open, Color32::from_rgb(30, 40, 47), CYAN),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0_f32, border);
        widget.fg_stroke = Stroke::new(1.5_f32, TEXT);
        widget.corner_radius = CornerRadius::same(CONTROL_RADIUS);
    }
    style.visuals = v;
    ctx.set_global_style(style);
}

pub fn footer() -> egui::Frame {
    egui::Frame::default().fill(WINDOW).inner_margin(egui::Margin::symmetric(12, 6))
}

/// Compact, explicit update action; keep the same control height as other settings.
pub fn update_install_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).size(13.0).color(CYAN))
        .fill(WINDOW).stroke(Stroke::new(1.0_f32, CYAN))
        .corner_radius(CONTROL_RADIUS).min_size(egui::vec2(0.0, CONTROL_HEIGHT))
}

pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).heading().strong().color(TITLE));
}

/// Two interlocking chevrons. The geometry is shared by the header and icon.
const LEFT: [[f32; 2]; 6] = [[0.08,0.12],[0.31,0.12],[0.61,0.5],[0.31,0.88],[0.08,0.88],[0.38,0.5]];
const RIGHT: [[f32; 2]; 6] = [[0.92,0.12],[0.69,0.12],[0.39,0.5],[0.69,0.88],[0.92,0.88],[0.62,0.5]];

pub fn logo(p: &egui::Painter, rect: egui::Rect) {
    // Each chevron is split into two convex polygons.
    for (points, top, bottom) in [
        (LEFT, Color32::from_rgb(170, 182, 191), Color32::from_rgb(85, 100, 111)),
        (RIGHT, Color32::from_rgb(212, 248, 255), CYAN),
    ] {
        let v = |i: usize| rect.min + egui::vec2(points[i][0]*rect.width(), points[i][1]*rect.height());
        p.add(egui::Shape::convex_polygon(vec![v(0),v(1),v(2),v(5)],top,Stroke::NONE));
        p.add(egui::Shape::convex_polygon(vec![v(5),v(2),v(3),v(4)],bottom,Stroke::NONE));
    }
}

fn inside(poly: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut result = false;
    let mut j = poly.len()-1;
    for i in 0..poly.len() {
        let [xi, yi] = poly[i];
        let [xj, yj] = poly[j];
        if (yi > y) != (yj > y) && x < (xj-xi)*(y-yi)/(yj-yi)+xi {
            result = !result;
        }
        j = i;
    }
    result
}

pub fn window_icon() -> egui::IconData {
    const SIDE: usize = 64;
    let mut rgba = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let px = (x as f32 + 0.5) / SIDE as f32;
            let py = (y as f32 + 0.5) / SIDE as f32;
            let pixel = if inside(&RIGHT,px,py) {
                if py < 0.5 { [212,248,255,255] } else { [30,207,238,255] }
            } else if inside(&LEFT,px,py) {
                if py < 0.5 { [170,182,191,255] } else { [85,100,111,255] }
            } else { [17,23,28,255] };
            rgba.extend_from_slice(&pixel);
        }
    }
    egui::IconData { rgba, width: SIDE as u32, height: SIDE as u32 }
}

/// Lightweight monitor symbol; no icon font or additional dependencies.
pub fn monitor_icon(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    let at = |x: f32, y: f32| r.min + egui::vec2(x * r.width(), y * r.height());
    let stroke = Stroke::new(1.5_f32, TITLE);
    let p = ui.painter();
    p.rect_stroke(egui::Rect::from_min_max(at(0.08, 0.13), at(0.92, 0.69)),
        2, stroke, egui::StrokeKind::Inside);
    p.line_segment([at(0.5, 0.69), at(0.5, 0.88)], stroke);
    p.line_segment([at(0.28, 0.88), at(0.72, 0.88)], stroke);
}

/// Vertically centered, clipped path with full path available in a tooltip.
pub fn path_field(ui: &mut egui::Ui, path: &str, width: f32) {
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, CONTROL_HEIGHT), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CONTROL_RADIUS, FIELD);
    p.rect_stroke(r, CONTROL_RADIUS, Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
    let clip = egui::Rect::from_min_max(r.min + egui::vec2(10.0, 0.0), r.max - egui::vec2(10.0, 0.0));
    p.with_clip_rect(clip.intersect(ui.clip_rect())).text(
        egui::pos2(clip.left(), r.center().y), egui::Align2::LEFT_CENTER,
        path, FontId::proportional(13.0), if ui.is_enabled() { TEXT } else { MUTED });
    response.on_hover_text(path);
}

/// Flat, consistent typography and borders for the interval pair only.
pub fn interval_style(ui: &mut egui::Ui) {
    let s = ui.style_mut();
    for kind in [TextStyle::Body, TextStyle::Button, TextStyle::Monospace] {
        s.text_styles.insert(kind, FontId::proportional(13.0));
    }
    s.spacing.button_padding = egui::vec2(5.0, 3.0);
    s.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, CYAN);
    s.visuals.extreme_bg_color = WINDOW;
}

#[derive(Clone, Copy)]
pub enum Icon { Folder, Next, Refresh, Settings, Close }

/// Draw a compact icon in a real egui button (including keyboard focus).
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, accent: bool) -> egui::Response {
    let response = ui.add_sized([CONTROL_HEIGHT, CONTROL_HEIGHT], egui::Button::new("").frame(false))
        .on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    let p = ui.painter();
    let r = response.rect.shrink(6.0);
    let at = |x: f32,y: f32| r.min + egui::vec2(x*r.width(),y*r.height());
    let color = if !ui.is_enabled() { MUTED.gamma_multiply(0.55) }
        else if accent || response.hovered() || response.has_focus() { CYAN } else { TEXT };
    let stroke = Stroke::new(1.5_f32, color);
    if response.hovered() || response.has_focus() {
        p.rect_stroke(response.rect, CONTROL_RADIUS, Stroke::new(1.0_f32, color), egui::StrokeKind::Inside);
    }
    match icon {
        Icon::Folder => {
            p.add(egui::Shape::closed_line(vec![at(0.05,0.2),at(0.4,0.2),at(0.52,0.35),at(0.94,0.35),at(0.94,0.85),at(0.05,0.85)],stroke));
        }
        Icon::Next => {
            p.add(egui::Shape::closed_line(vec![at(0.16,0.12),at(0.68,0.5),at(0.16,0.88)],stroke));
            p.line_segment([at(0.83,0.12),at(0.83,0.88)],stroke);
        }
        Icon::Refresh => {
            let points=(0..=20).map(|i|{
                let a=0.25+ i as f32 * 5.2/20.0;
                r.center()+egui::vec2(a.cos(),a.sin())*r.width()*0.38
            }).collect::<Vec<_>>();
            let end=*points.last().unwrap();
            p.add(egui::Shape::line(points,stroke));
            p.add(egui::Shape::line(vec![end+egui::vec2(-4.0,-1.0),end,end+egui::vec2(0.0,4.0)],stroke));
        }
        Icon::Close => {
            p.line_segment([at(0.18,0.18),at(0.82,0.82)],stroke);
            p.line_segment([at(0.82,0.18),at(0.18,0.82)],stroke);
        }
        Icon::Settings => {
            let points=(0..32).map(|i|{
                let a=i as f32*std::f32::consts::TAU/32.0;
                let radius=if i%4==0 || i%4==3 {0.35} else {0.47};
                r.center()+egui::vec2(a.cos(),a.sin())*r.width()*radius
            }).collect::<Vec<_>>();
            p.add(egui::Shape::closed_line(points,stroke));
            p.circle_stroke(r.center(),r.width()*0.17,stroke);
        }
    }
    response
}

/// Shared compact toggle for playback and preferences.
pub fn toggle_switch(ui: &mut egui::Ui, running: bool, label: &str) -> egui::Response {
    let response = ui.add_sized([38.0, CONTROL_HEIGHT], egui::Button::new("").frame(false))
        .on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), running, label));
    let track = egui::Rect::from_center_size(response.rect.center(), egui::vec2(38.0, 20.0));
    let p=ui.painter();
    p.rect_filled(track, 10, if running { CYAN } else { BORDER });
    if response.hovered() || response.has_focus() {
        p.rect_stroke(track.expand(2.0), 12, Stroke::new(1.0_f32,CYAN), egui::StrokeKind::Inside);
    }
    let x = if running {track.right()-10.0} else {track.left()+10.0};
    p.circle_filled(egui::pos2(x,track.center().y),7.0,if running {Color32::from_rgb(4,22,30)} else {MUTED});
    response
}

 
/// Preference rows share the playback switch's geometry and keyboard behavior.
pub fn preference_toggle(ui: &mut egui::Ui, label: &str, value: &mut bool) -> bool {
    let mut changed=false;
    ui.horizontal(|ui|{
        ui.label(egui::RichText::new(label).size(13.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
            if toggle_switch(ui,*value,label).clicked(){*value=!*value;changed=true;}
        });
    });
    changed
}

/// Text navigation with an underline only on the active tab.
pub fn settings_tab(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let response=ui.add(egui::Button::new(egui::RichText::new(label).size(13.0)
        .color(if active {CYAN} else {MUTED})).frame(false));
    if active || response.has_focus() {
        let r=response.rect;
        ui.painter().line_segment([r.left_bottom()+egui::vec2(4.0,-1.0),r.right_bottom()+egui::vec2(-4.0,-1.0)],Stroke::new(1.0_f32,CYAN));
    }
    response
}

/// Fixed-width settings shell; only the content area can scroll.
pub fn settings_window(ctx: &egui::Context, mut contents: impl FnMut(&mut egui::Ui, f32)) {
    let screen=ctx.content_rect();
    let width=(screen.width()-48.0).clamp(240.0,440.0);
    let body_height=(screen.height()-150.0).clamp(100.0,240.0);
    egui::Window::new("WallpaperXar settings")
        .id(egui::Id::new("xar-system-settings"))
        .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO)
        .title_bar(false).collapsible(false).resizable(false)
        .frame(egui::Frame::window(&ctx.global_style()).fill(WINDOW).inner_margin(12))
        .default_width(width)
        .show(ctx,|ui|{
            ui.set_width(width);
            contents(ui,body_height);
        });
}
