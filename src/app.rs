//! UI for Verity Calculator


use crate::solver::{Position, Shape2D, Shape3D, SolveOutcome, SwapStep, solve};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, FontSelection, Frame, Margin,
    Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Vec2, text::LayoutJob,
};

// Theme and palette colors 
const BG_COLOR: Color32 = Color32::from_rgb(247, 247, 247);
const TEXT_MUTED: Color32 = Color32::from_rgb(112, 112, 112);
const TEXT_STRONG: Color32 = Color32::from_rgb(38, 38, 38);
const STEP_TEXT_MUTED: Color32 = Color32::from_rgb(85, 85, 85);
const FOOTER_BG: Color32 = Color32::from_rgb(73, 76, 78);
const FOOTER_TEXT: Color32 = Color32::from_rgb(156, 164, 170);

// Interactive button and selection badge colors
const BTN_UNSELECTED: Color32 = Color32::from_rgb(128, 128, 128);
const BTN_FIRST: Color32 = Color32::from_rgb(0, 123, 255);
const BTN_SECOND: Color32 = Color32::from_rgb(40, 167, 69);
const BTN_IDENTICAL: Color32 = Color32::from_rgb(202, 138, 183);
const BADGE_IDENTICAL_TEXT: Color32 = Color32::from_rgb(134, 18, 99);
const TOOLTIP_PURPLE: Color32 = Color32::from_rgb(124, 0, 182);
const SWITCH_ON_BLUE: Color32 = Color32::from_rgb(33, 150, 243);
const SWITCH_OFF_GRAY: Color32 = Color32::from_rgb(204, 204, 204);

// Layout dimensions tuned so all controls and up to 3 solution steps fit in the default window.
const PANEL_MARGIN_X: f32 = 18.0;
const PANEL_MARGIN_Y: f32 = 10.0;
const BUTTON_SIZE: f32 = 68.0;
const STEP_BOX_SIZE: f32 = 54.0;

/// Visual badge drawn on the top-right corner of selected 2D/3D shape buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BadgeKind {
    /// First selected statue slot ("1").
    First,
    /// Second selected statue slot ("2").
    Second,
    /// Both first and second 3D statues share the same shape ("1&2").
    Identical,
}

impl BadgeKind {
    /// Background fill color applied to the selected shape button.
    fn fill_color(self) -> Color32 {
        match self {
            BadgeKind::First => BTN_FIRST,
            BadgeKind::Second => BTN_SECOND,
            BadgeKind::Identical => BTN_IDENTICAL,
        }
    }

    /// Short numeric label rendered inside the corner badge.
    fn text(self) -> &'static str {
        match self {
            BadgeKind::First => "1",
            BadgeKind::Second => "2",
            BadgeKind::Identical => "1&2",
        }
    }

    /// Text color inside the white badge circle.
    fn text_color(self) -> Color32 {
        match self {
            BadgeKind::First => BTN_FIRST,
            BadgeKind::Second => BTN_SECOND,
            BadgeKind::Identical => BADGE_IDENTICAL_TEXT,
        }
    }

    /// Circle radius of the corner badge (Identical is wider to fit "1&2").
    fn radius(self) -> f32 {
        match self {
            BadgeKind::First | BadgeKind::Second => 12.0,
            BadgeKind::Identical => 16.0,
        }
    }

    /// Font size used inside the badge circle.
    fn font_size(self) -> f32 {
        match self {
            BadgeKind::First | BadgeKind::Second => 13.0,
            BadgeKind::Identical => 12.5,
        }
    }
}

/// Application state for the Verity Calculator UI.
#[derive(Default)]
pub struct VerityApp {
    /// Inside 2D shape of the leftmost statue.
    first_2d: Option<Shape2D>,
    /// Inside 2D shape of the middle statue.
    second_2d: Option<Shape2D>,
    /// Outside 3D shape of the leftmost statue (or both 1st & 2nd when identical_3d is true).
    first_3d: Option<Shape3D>,
    /// Outside 3D shape of the middle statue (unused when identical_3d is true).
    second_3d: Option<Shape3D>,
    /// When enabled, clicking a single 3D shape assigns it to both the 1st and 2nd statues.
    identical_3d: bool,
    /// Latest solver result whenever all required inputs are populated.
    outcome: Option<SolveOutcome>,
}

impl VerityApp {
    /// Initializes egui_extras image loaders and configures the light theme.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self::default()
    }

    /// Toggles or assigns a 2D shape into the first open slot (first_2d, then second_2d).
    fn click_2d(&mut self, shape: Shape2D) {
        if self.first_2d == Some(shape) {
            self.first_2d = None;
        } else if self.second_2d == Some(shape) {
            self.second_2d = None;
        } else if self.first_2d.is_none() {
            self.first_2d = Some(shape);
        } else if self.second_2d.is_none() {
            self.second_2d = Some(shape);
        }
        self.recalculate();
    }

    /// Toggles or assigns a 3D shape according to identical_3d mode.
    fn click_3d(&mut self, shape: Shape3D) {
        if self.identical_3d {
            // In identical mode only a single 3D button (1&2) is active at once.
            self.first_3d = if self.first_3d == Some(shape) {
                None
            } else {
                Some(shape)
            };
            self.second_3d = None;
        } else if self.first_3d == Some(shape) {
            self.first_3d = None;
        } else if self.second_3d == Some(shape) {
            self.second_3d = None;
        } else if self.first_3d.is_none() {
            self.first_3d = Some(shape);
        } else if self.second_3d.is_none() {
            self.second_3d = Some(shape);
        }
        self.recalculate();
    }

    /// Switches between two-distinct 3D selection and single identical 3D selection.
    fn toggle_identical_3d(&mut self, enabled: bool) {
        self.identical_3d = enabled;
        // Drop the 2nd 3D selection so toggling back off starts cleanly from first_3d.
        self.second_3d = None;
        self.recalculate();
    }

    /// Clears the 2D inside shape selection and hides any stale solution.
    fn reset_2d(&mut self) {
        self.first_2d = None;
        self.second_2d = None;
        self.outcome = None;
    }

    /// Clears the 3D outside shape selection and hides any stale solution.
    fn reset_3d(&mut self) {
        self.first_3d = None;
        self.second_3d = None;
        self.outcome = None;
    }

    /// Runs [solve] if all required inputs are selected; otherwise clears outcome.
    fn recalculate(&mut self) {
        let effective_second_3d = if self.identical_3d {
            self.first_3d
        } else {
            self.second_3d
        };

        self.outcome = match (
            self.first_2d,
            self.second_2d,
            self.first_3d,
            effective_second_3d,
        ) {
            (Some(a2), Some(b2), Some(a3), Some(b3)) => Some(solve(a2, b2, a3, b3)),
            _ => None,
        };
    }

    /// Returns the active selection badge for a given 2D button, if selected.
    fn badge_for_2d(&self, shape: Shape2D) -> Option<BadgeKind> {
        if self.first_2d == Some(shape) {
            Some(BadgeKind::First)
        } else if self.second_2d == Some(shape) {
            Some(BadgeKind::Second)
        } else {
            None
        }
    }

    /// Returns the active selection badge for a given 3D button, if selected.
    fn badge_for_3d(&self, shape: Shape3D) -> Option<BadgeKind> {
        if self.identical_3d {
            (self.first_3d == Some(shape)).then_some(BadgeKind::Identical)
        } else if self.first_3d == Some(shape) {
            Some(BadgeKind::First)
        } else if self.second_3d == Some(shape) {
            Some(BadgeKind::Second)
        } else {
            None
        }
    }
}

impl eframe::App for VerityApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Bottom attribution footer matching the original web app.
        egui::Panel::bottom("footer")
            .frame(
                Frame::new()
                    .fill(FOOTER_BG)
                    .inner_margin(Margin::symmetric(12, 7)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new("Made by")
                            .color(FOOTER_TEXT)
                            .size(13.0),
                    );
                    ui.hyperlink_to(
                        RichText::new("Joelpcm").size(13.0),
                        "https://github.com/Joelpcm",
                    );
                    ui.label(
                        RichText::new(". Original web by")
                            .color(FOOTER_TEXT)
                            .size(13.0),
                    );
                    ui.hyperlink_to(
                        RichText::new("yugnar").size(13.0),
                        "https://github.com/yugnar",
                    );
                    ui.label(
                        RichText::new("·  Dissection algorithm by")
                            .color(FOOTER_TEXT)
                            .size(13.0),
                    );
                    ui.hyperlink_to(
                        RichText::new("u/swegmesterflex").size(13.0),
                        "https://www.reddit.com/user/swegmesterflex/",
                    );
                });
            });

        // Main calculator panel with Ghost background watermark and scrollable content.
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_COLOR).inner_margin(Margin::symmetric(
                PANEL_MARGIN_X as i8,
                PANEL_MARGIN_Y as i8,
            )))
            .show(ui, |ui| {
                // Paint the watermark first so all UI widgets draw cleanly above it.
                paint_ghost_watermark(ui);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Title header with emphasized "Destiny 2" prefix.
                        let mut title_job = LayoutJob::default();
                        append_text_run(&mut title_job, ui.style(), "Destiny 2", 20.0, TEXT_STRONG);
                        append_text_run(
                            &mut title_job,
                            ui.style(),
                            " — Salvation's Edge Verity Calculator",
                            20.0,
                            TEXT_MUTED,
                        );
                        ui.vertical_centered(|ui| {
                            ui.add(egui::Label::new(title_job).wrap());
                        });
                        ui.add_space(6.0);

                        // 2D selection header + reset button.
                        section_header(
                            ui,
                            "2D",
                            "From left to right, select the first two 2D shapes in the encounter room.",
                            || self.reset_2d(),
                        );
                        // Leave vertical clearance above buttons so corner badges never overlap the header.
                        ui.add_space(12.0);

                        // 2D buttons row.
                        let clicked_2d = centered_button_row(ui, 3, BUTTON_SIZE, |ui, idx| {
                            let shape = Shape2D::BUTTON_ORDER[idx];
                            let badge = self.badge_for_2d(shape);
                            let resp = draw_2d_button(ui, shape, badge);
                            resp.clicked().then_some(shape)
                        });
                        if let Some(shape) = clicked_2d {
                            self.click_2d(shape);
                        }

                        ui.add_space(10.0);

                        // 3D selection header + reset button.
                        section_header(
                            ui,
                            "3D",
                            "From left to right, select the first two 3D shapes in the encounter room.",
                            || self.reset_3d(),
                        );
                        // Leave clearance for the taller "1&2" identical badge above row 1.
                        ui.add_space(14.0);

                        // 3D buttons (two rows of 3).
                        let mut clicked_3d = None;
                        for (row_idx, row) in [Shape3D::ROW1, Shape3D::ROW2].iter().enumerate() {
                            let hit = centered_button_row(ui, 3, BUTTON_SIZE, |ui, idx| {
                                let shape = row[idx];
                                let badge = self.badge_for_3d(shape);
                                let resp = draw_3d_button(ui, shape, badge);
                                resp.clicked().then_some(shape)
                            });
                            if hit.is_some() {
                                clicked_3d = hit;
                            }
                            // Extra spacing between row 1 and row 2 keeps row 2's "1&2" badge clear of row 1.
                            ui.add_space(if row_idx == 0 { 16.0 } else { 10.0 });
                        }
                        if let Some(shape) = clicked_3d {
                            self.click_3d(shape);
                        }

                        // Identical 3D toggle switch + clickable label.
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            let mut checked = self.identical_3d;
                            if material_switch(ui, &mut checked).changed() {
                                self.toggle_identical_3d(checked);
                            }
                            ui.add_space(4.0);
                            let label_resp = ui
                                .add(
                                    egui::Label::new(
                                        RichText::new("First two 3D shapes are identical")
                                            .size(15.5)
                                            .color(TEXT_MUTED),
                                    )
                                    .sense(Sense::click()),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand);
                            if label_resp.clicked() {
                                self.toggle_identical_3d(!self.identical_3d);
                            }
                        });

                        ui.add_space(8.0);

                        // Dissection solution output.
                        if let Some(outcome) = &self.outcome {
                            render_outcome(ui, outcome);
                        }
                    });
            });
    }
}

/// Appends a styled text run to an egui::text::LayoutJob.
fn append_text_run(
    job: &mut LayoutJob,
    style: &egui::Style,
    text: &str,
    size: f32,
    color: Color32,
) {
    RichText::new(text).size(size).color(color).append_to(
        job,
        style,
        FontSelection::Default,
        Align::Center,
    );
}

/// Paints the translucent Destiny Ghost watermark anchored to the bottom-left of the panel.
fn paint_ghost_watermark(ui: &egui::Ui) {
    // Expand by panel margins so the image sits flush against the bottom-left edge above the footer.
    let panel_rect = ui
        .max_rect()
        .expand2(Vec2::new(PANEL_MARGIN_X, PANEL_MARGIN_Y));
    let max_size = Vec2::new(panel_rect.width() * 0.6, panel_rect.height() * 0.6);
    let ghost = egui::Image::new(egui::include_image!("../assets/Ghost_1.webp"))
        .max_size(max_size)
        .tint(Color32::from_white_alpha(76));
    if let Some(size) = ghost.load_and_calc_size(ui, max_size) {
        let rect = Rect::from_min_size(
            Pos2::new(panel_rect.left(), panel_rect.bottom() - size.y),
            size,
        );
        ghost.paint_at(ui, rect);
    }
}

/// Renders a section header ("Select **first** two 2D/3D shapes:") with tooltip and reset button.
fn section_header(ui: &mut egui::Ui, dim: &str, tooltip: &str, on_reset: impl FnOnce()) {
    ui.horizontal(|ui| {
        // Explicit spaces inside labels give natural typography around the interactive "first" tooltip.
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(RichText::new("Select ").size(17.0).color(TEXT_MUTED));
        ui.label(RichText::new("first").size(17.0).color(TOOLTIP_PURPLE))
            .on_hover_cursor(CursorIcon::Help)
            .on_hover_text(tooltip);
        ui.label(RichText::new(" two ").size(17.0).color(TEXT_MUTED));
        ui.label(RichText::new(dim).size(17.0).color(TEXT_STRONG));
        ui.label(RichText::new(" shapes:").size(17.0).color(TEXT_MUTED));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let reset_btn = egui::Button::new(RichText::new("↺ Reset").size(13.5))
                .corner_radius(CornerRadius::same(14));
            if ui
                .add(reset_btn)
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!("Clear {dim} selection"))
                .clicked()
            {
                on_reset();
            }
        });
    });
}

/// Lays out count items of width item_width centered horizontally with responsive spacing.
fn centered_button_row<T>(
    ui: &mut egui::Ui,
    count: usize,
    item_width: f32,
    mut draw_item: impl FnMut(&mut egui::Ui, usize) -> Option<T>,
) -> Option<T> {
    let available = ui.available_width();
    let total_buttons = count as f32 * item_width;
    let gap = ((available - total_buttons) / (count as f32 + 1.0)).clamp(16.0, 72.0);
    let row_width = total_buttons + gap * (count.saturating_sub(1) as f32);
    let side_pad = ((available - row_width) * 0.5).max(0.0);

    let mut result = None;
    ui.horizontal(|ui| {
        ui.add_space(side_pad);
        ui.spacing_mut().item_spacing.x = gap;
        for idx in 0..count {
            if let Some(val) = draw_item(ui, idx) {
                result = Some(val);
            }
        }
    });
    result
}

/// Paints the shared square tile background and 2 px black border used by buttons and step slots.
fn paint_shape_tile(painter: &egui::Painter, rect: Rect, fill: Color32) {
    painter.rect(
        rect,
        CornerRadius::same(4),
        fill,
        Stroke::new(2.0, Color32::BLACK),
        StrokeKind::Inside,
    );
}

/// Draws a selectable 2D shape button with vector geometry and optional corner badge.
fn draw_2d_button(ui: &mut egui::Ui, shape: Shape2D, badge: Option<BadgeKind>) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BUTTON_SIZE), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(shape.label());

    let fill = badge.map_or(BTN_UNSELECTED, BadgeKind::fill_color);
    let painter = ui.painter();
    paint_shape_tile(painter, rect, fill);
    draw_2d_shape(painter, rect, shape);
    if let Some(b) = badge {
        draw_badge(painter, rect, b);
    }
    response
}

/// Draws a selectable 3D shape button using its bundled PNG icon and optional corner badge.
fn draw_3d_button(ui: &mut egui::Ui, shape: Shape3D, badge: Option<BadgeKind>) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BUTTON_SIZE), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(shape.display_name());

    let fill = badge.map_or(BTN_UNSELECTED, BadgeKind::fill_color);
    paint_shape_tile(ui.painter(), rect, fill);

    let max_icon = Vec2::splat(BUTTON_SIZE * 0.72);
    let img = egui::Image::new(shape_3d_image(shape)).max_size(max_icon);
    let size = img.load_and_calc_size(ui, max_icon).unwrap_or(max_icon);
    let img_rect = Rect::from_center_size(rect.center(), size);
    img.paint_at(ui, img_rect);

    if let Some(b) = badge {
        draw_badge(ui.painter(), rect, b);
    }
    response
}

/// Draws a circular selection badge (1, 2, or 1&2) anchored at the button's top-right corner.
fn draw_badge(painter: &egui::Painter, rect: Rect, badge: BadgeKind) {
    let radius = badge.radius();
    let center = Pos2::new(rect.right() - 3.0, rect.top() + 3.0);
    painter.circle(
        center,
        radius,
        Color32::WHITE,
        Stroke::new(2.0, Color32::BLACK),
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        badge.text(),
        FontId::proportional(badge.font_size()),
        badge.text_color(),
    );
}

/// Draws a filled black 2D symbol (Circle, Square, or Triangle) centered inside rect.
fn draw_2d_shape(painter: &egui::Painter, rect: Rect, shape: Shape2D) {
    let center = rect.center();
    let size = rect.width().min(rect.height());
    match shape {
        Shape2D::Circle => {
            painter.circle_filled(center, size * 0.34, Color32::BLACK);
        }
        Shape2D::Square => {
            painter.rect_filled(
                Rect::from_center_size(center, Vec2::splat(size * 0.60)),
                CornerRadius::ZERO,
                Color32::BLACK,
            );
        }
        Shape2D::Triangle => {
            let half_w = size * 0.34;
            let height = size * 0.56;
            let top_y = center.y - height * 0.52;
            let bot_y = center.y + height * 0.48;
            let points = vec![
                Pos2::new(center.x, top_y),
                Pos2::new(center.x + half_w, bot_y),
                Pos2::new(center.x - half_w, bot_y),
            ];
            painter.add(Shape::convex_polygon(points, Color32::BLACK, Stroke::NONE));
        }
    }
}

/// Maps a 3D solid enum variant to its embedded PNG ImageSource.
fn shape_3d_image(shape: Shape3D) -> egui::ImageSource<'static> {
    match shape {
        Shape3D::Sphere => egui::include_image!("../assets/sphere.png"),
        Shape3D::Pyramid => egui::include_image!("../assets/pyramid.png"),
        Shape3D::Cube => egui::include_image!("../assets/cube.png"),
        Shape3D::Cone => egui::include_image!("../assets/cone.png"),
        Shape3D::Cylinder => egui::include_image!("../assets/cylinder.png"),
        Shape3D::Prism => egui::include_image!("../assets/prism.png"),
    }
}

/// Custom animated Material-style toggle switch matching the web app's slider toggle.
fn material_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(46.0, 26.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response = response.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg = Color32::from_rgb(
            egui::lerp(
                SWITCH_OFF_GRAY.r() as f32..=SWITCH_ON_BLUE.r() as f32,
                how_on,
            ) as u8,
            egui::lerp(
                SWITCH_OFF_GRAY.g() as f32..=SWITCH_ON_BLUE.g() as f32,
                how_on,
            ) as u8,
            egui::lerp(
                SWITCH_OFF_GRAY.b() as f32..=SWITCH_ON_BLUE.b() as f32,
                how_on,
            ) as u8,
        );
        let radius = 0.5 * rect.height();
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius.round() as u8), bg);
        let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let knob_center = Pos2::new(knob_x, rect.center().y);
        ui.painter()
            .circle_filled(knob_center, radius - 3.0, Color32::WHITE);
    }
    response
}

/// Renders the solver output section: "Already Solved", invalid input explanation, or swap steps.
fn render_outcome(ui: &mut egui::Ui, outcome: &SolveOutcome) {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Solution:").size(19.0).color(TEXT_STRONG));
    });
    ui.add_space(6.0);

    match outcome {
        SolveOutcome::AlreadySolved => {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("ALREADY SOLVED — No dissection swaps needed.")
                        .size(16.5)
                        .color(BTN_SECOND),
                );
            });
        }
        SolveOutcome::InvalidConditions(reason) => {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Invalid initial conditions")
                        .size(17.5)
                        .color(Color32::from_rgb(200, 40, 40)),
                );
                ui.label(
                    RichText::new(reason)
                        .size(14.0)
                        .color(Color32::from_rgb(180, 50, 50)),
                );
            });
        }
        SolveOutcome::Solved(steps) => {
            for (idx, step) in steps.iter().enumerate() {
                render_step_card(ui, idx + 1, *step);
                ui.add_space(6.0);
            }
        }
    }
}

/// Renders one numbered dissection step with formatted inline text and a 3-slot visual diagram.
fn render_step_card(ui: &mut egui::Ui, step_num: usize, step: SwapStep) {
    // Build a single LayoutJob so commas and spaces flow cleanly without widget gaps.
    let mut job = LayoutJob::default();
    let style = ui.style();
    append_text_run(
        &mut job,
        style,
        &format!("{step_num}. Excise "),
        15.0,
        STEP_TEXT_MUTED,
    );
    append_text_run(&mut job, style, step.first_shape.label(), 15.0, TEXT_STRONG);
    append_text_run(&mut job, style, " from ", 15.0, STEP_TEXT_MUTED);
    append_text_run(&mut job, style, step.first_pos.label(), 15.0, TEXT_STRONG);
    append_text_run(&mut job, style, ", Excise ", 15.0, STEP_TEXT_MUTED);
    append_text_run(
        &mut job,
        style,
        step.second_shape.label(),
        15.0,
        TEXT_STRONG,
    );
    append_text_run(&mut job, style, " from ", 15.0, STEP_TEXT_MUTED);
    append_text_run(&mut job, style, step.second_pos.label(), 15.0, TEXT_STRONG);

    Frame::new()
        .inner_margin(Margin {
            left: 8,
            ..Default::default()
        })
        .show(ui, |ui| {
            ui.add(egui::Label::new(job).wrap());
        });
    ui.add_space(4.0);

    // Draw the 3 statue slots (LEFT, MID, RIGHT) showing which 2D symbols to excise in this step.
    centered_button_row::<()>(ui, 3, STEP_BOX_SIZE, |ui, idx| {
        let pos = Position::ALL[idx];
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(STEP_BOX_SIZE), Sense::hover());
            let painter = ui.painter();
            paint_shape_tile(painter, rect, BTN_UNSELECTED);
            if let Some(shape) = step.shape_at(pos) {
                draw_2d_shape(painter, rect, shape);
            }
            ui.allocate_ui_with_layout(
                Vec2::new(STEP_BOX_SIZE, 14.0),
                egui::Layout::top_down(Align::Center),
                |ui| {
                    ui.label(RichText::new(pos.label()).size(11.0).color(TEXT_MUTED));
                },
            );
        });
        None
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_and_identical_toggle_flow() {
        let mut app = VerityApp::default();

        app.click_2d(Shape2D::Circle);
        app.click_2d(Shape2D::Triangle);
        assert_eq!(app.badge_for_2d(Shape2D::Circle), Some(BadgeKind::First));
        assert_eq!(app.badge_for_2d(Shape2D::Triangle), Some(BadgeKind::Second));

        // Deselecting first and picking Square fills the first slot again.
        app.click_2d(Shape2D::Circle);
        assert_eq!(app.first_2d, None);
        app.click_2d(Shape2D::Square);
        assert_eq!(app.first_2d, Some(Shape2D::Square));
        assert_eq!(app.second_2d, Some(Shape2D::Triangle));

        app.click_3d(Shape3D::Prism);
        app.click_3d(Shape3D::Cone);
        assert!(app.outcome.is_some());

        // Switching identical mode ON drops second_3d and shows 1&2 on first_3d.
        app.toggle_identical_3d(true);
        assert_eq!(app.second_3d, None);
        assert_eq!(app.badge_for_3d(Shape3D::Prism), Some(BadgeKind::Identical));
        assert!(app.outcome.is_some());

        // Reset 3D clears solution.
        app.reset_3d();
        assert!(app.outcome.is_none());
    }

    #[test]
    fn embedded_assets_decode_cleanly() {
        let assets: [(&str, &[u8]); 9] = [
            ("verity_icon.png", include_bytes!("../assets/verity_icon.png")),
            ("kofi_logo.png", include_bytes!("../assets/kofi_logo.png")),
            ("Ghost_1.webp", include_bytes!("../assets/Ghost_1.webp")),
            ("sphere.png", include_bytes!("../assets/sphere.png")),
            ("pyramid.png", include_bytes!("../assets/pyramid.png")),
            ("cube.png", include_bytes!("../assets/cube.png")),
            ("cone.png", include_bytes!("../assets/cone.png")),
            ("cylinder.png", include_bytes!("../assets/cylinder.png")),
            ("prism.png", include_bytes!("../assets/prism.png")),
        ];

        for (name, bytes) in assets {
            let img = image::load_from_memory(bytes)
                .unwrap_or_else(|err| panic!("Failed to decode embedded asset {name}: {err}"));
            assert!(img.width() > 0 && img.height() > 0, "{name} is empty");
        }
    }
}
