use egui::{
    Button, Color32, ComboBox, DragValue, Frame, Grid, Pos2, Rect, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Window, emath::OrderedFloat, pos2, vec2,
};

use crate::state::{
    Action, ColorMap, ColorStop, Gradient, Interpolation, RangeMode, Rgba8, TransferFunction,
    app::AppData,
    command::SetColorMap,
    gradient::{apply_curve, preset},
};

fn section(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);

    ui.label(RichText::new(title).strong());

    Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
}

pub struct ColorMapWindow {
    gradient_name: String,
    stops: Vec<ColorStop>,
    interpolation: Interpolation,
    offset: f32,
    scale: f32,
    range_mode: RangeMode,
    fixed_min: f32,
    fixed_max: f32,
    transfer_function: TransferFunction,
    symmetric: bool,
    show: bool,
    gradient_error: Option<String>,
}

impl ColorMapWindow {
    pub fn new() -> Box<dyn crate::ui::Window> {
        let gradient = preset::viridis();
        Box::new(Self {
            gradient_name: gradient.name().to_owned(),
            stops: gradient.stops().to_vec(),
            interpolation: gradient.interpolation(),
            offset: 0.5,
            scale: 0.0,
            range_mode: RangeMode::Global,
            fixed_min: 0.0,
            fixed_max: 0.0,
            transfer_function: TransferFunction::Linear,
            symmetric: false,
            show: false,
            gradient_error: None,
        })
    }

    fn draw_gradient_preview(&self, ui: &mut Ui) {
        let desired_size = vec2(ui.available_width(), 32.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());

        let painter = ui.painter();
        let width = rect.width();
        let height = rect.height();

        if width <= 0.0 || height <= 0.0 {
            return;
        }

        // Draw the gradient as adjacent vertical strips.
        let steps = (width.ceil() as usize).max(1);

        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let t1 = (i + 1) as f32 / steps as f32;

            let rgba = self.preview_rgba8_at(t0);

            let color = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);

            let x0 = rect.left() + t0 * width;
            let x1 = rect.left() + t1 * width;

            painter.rect_filled(
                Rect::from_min_max(pos2(x0, rect.top()), pos2(x1 + 0.5, rect.bottom())),
                0.0,
                color,
            );
        }

        // Outline the preview.
        painter.rect_stroke(
            rect,
            0.0,
            ui.visuals().widgets.noninteractive.bg_stroke,
            StrokeKind::Inside,
        );

        // Mark the positions of the color stops.
        for stop in &self.stops {
            let t = stop.t.into_inner();

            if !(0.0..=1.0).contains(&t) {
                continue;
            }

            let x = rect.left() + t * width;

            painter.line_segment(
                [pos2(x, rect.bottom()), pos2(x, rect.bottom() + 5.0)],
                Stroke::new(1.0_f32, ui.visuals().text_color()),
            );
        }
    }

    fn draw_mapping_preview(&self, ui: &mut Ui) {
        let desired_size = vec2(ui.available_width(), 180.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());

        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }

        let painter = ui.painter();
        let margin = 12.0;
        let plot_rect = Rect::from_min_max(
            rect.min + vec2(margin, margin),
            rect.max - vec2(margin, margin),
        );

        let x_min = 0.0_f32;
        let x_max = 1.0_f32;
        let y_min = -1.0_f32;
        let y_max = 1.0_f32;

        let to_screen = |x: f32, y: f32| {
            pos2(
                plot_rect.left() + (x - x_min) / (x_max - x_min) * plot_rect.width(),
                plot_rect.bottom() - (y - y_min) / (y_max - y_min) * plot_rect.height(),
            )
        };

        // Plot background and border.
        painter.rect_filled(plot_rect, 2.0, ui.visuals().extreme_bg_color);
        painter.rect_stroke(
            plot_rect,
            2.0,
            ui.visuals().widgets.noninteractive.bg_stroke,
            StrokeKind::Inside,
        );

        // Grid and zero line.
        for i in 0..=4 {
            let x = i as f32 / 4.0;
            let p = to_screen(x, 0.0);

            painter.line_segment(
                [pos2(p.x, plot_rect.top()), pos2(p.x, plot_rect.bottom())],
                Stroke::new(1.0_f32, ui.visuals().weak_text_color()),
            );
        }

        for i in 0..=4 {
            let y = y_min + (y_max - y_min) * i as f32 / 4.0;
            let p = to_screen(0.0, y);

            painter.line_segment(
                [pos2(plot_rect.left(), p.y), pos2(plot_rect.right(), p.y)],
                Stroke::new(
                    1.0_f32,
                    if y.abs() < 0.001 {
                        ui.visuals().text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    },
                ),
            );
        }

        // Transfer curve.
        let points: Vec<Pos2> = (0..=200)
            .map(|i| {
                let x = i as f32 / 200.0;
                let y = self.preview_mapping_at(x);
                to_screen(x, y.clamp(y_min, y_max))
            })
            .collect();

        painter.add(Shape::line(
            points,
            Stroke::new(2.0_f32, Color32::from_rgb(100, 190, 255)),
        ));

        // Neutral point marker.
        let neutral_x = self.offset.clamp(0.0, 1.0);
        let neutral_pos = to_screen(neutral_x, 0.0);

        painter.circle_filled(neutral_pos, 4.0, Color32::YELLOW);
    }

    fn preview_rgba8_at(&self, t: f32) -> [u8; 4] {
        let mut stops = self.stops.clone();
        stops.sort_by_key(|stop| stop.t);

        if stops.is_empty() {
            return [0, 0, 0, 255];
        }

        if stops.len() == 1 {
            let color = stops[0].color;
            return [color.r, color.g, color.b, color.a];
        }

        let t = t.clamp(0.0, 1.0);

        if t <= stops[0].t.into_inner() {
            let c = stops[0].color;
            return [c.r, c.g, c.b, c.a];
        }

        if t >= stops[stops.len() - 1].t.into_inner() {
            let c = stops[stops.len() - 1].color;
            return [c.r, c.g, c.b, c.a];
        }

        let idx = stops.partition_point(|stop| stop.t.into_inner() < t);

        let a = &stops[idx - 1];
        let b = &stops[idx];

        let ta = a.t.into_inner();
        let tb = b.t.into_inner();
        let local_t = (t - ta) / (tb - ta);
        let local_t = apply_curve(self.interpolation, local_t);

        let lerp = |a: u8, b: u8| {
            (a as f32 + (b as f32 - a as f32) * local_t)
                .round()
                .clamp(0.0, 255.0) as u8
        };

        [
            lerp(a.color.r, b.color.r),
            lerp(a.color.g, b.color.g),
            lerp(a.color.b, b.color.b),
            lerp(a.color.a, b.color.a),
        ]
    }

    fn preview_mapping_at(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        let offset = self.offset.clamp(0.0, 1.0);

        let distance = x - offset;

        let normalized = if self.symmetric {
            distance.abs() / offset.max(1.0 - offset).max(f32::EPSILON)
        } else if distance < 0.0 {
            distance / offset.max(f32::EPSILON)
        } else {
            distance / (1.0 - offset).max(f32::EPSILON)
        };

        let sign = if self.symmetric {
            if distance < 0.0 { -1.0 } else { 1.0 }
        } else {
            1.0
        };

        let t = normalized.abs().clamp(0.0, 1.0);

        let curved = match self.transfer_function {
            TransferFunction::Linear => t,
            TransferFunction::Logarithmic => (1.0 + 9.0 * t).ln() / 10.0_f32.ln(),
            TransferFunction::Quadratic => t * t,
            TransferFunction::Power(power) => t.powf(power.max(0.01)),
            TransferFunction::Exponential => (t.exp() - 1.0) / (std::f32::consts::E - 1.0),
            TransferFunction::Sigmoid {
                steepness,
                midpoint,
            } => {
                let k = steepness.max(0.01);
                let midpoint = midpoint.clamp(0.0, 1.0);
                let sigmoid = |v: f32| 1.0 / (1.0 + (-k * (v - midpoint)).exp());
                let lo = sigmoid(0.0);
                let hi = sigmoid(1.0);
                ((sigmoid(t) - lo) / (hi - lo)).clamp(0.0, 1.0)
            }
        };

        sign * curved * self.scale
    }

    fn draw_gradient_trasformation_preview(&self, ui: &mut Ui) {
        let desired_size = vec2(ui.available_width(), 32.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());

        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }

        let painter = ui.painter();
        let steps = (rect.width().ceil() as usize).max(1);

        for i in 0..steps {
            let x = i as f32 / steps as f32;
            let mapped_t = ColorMap::new(
                self.offset,
                self.scale,
                self.range_mode,
                self.transfer_function,
                self.symmetric,
            )
            .map(x, (0.0, 1.0));
            let rgba = self.preview_rgba8_at(mapped_t);

            let color = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);

            let x0 = rect.left() + x * rect.width();
            let x1 = rect.left() + (i + 1) as f32 / steps as f32 * rect.width();

            painter.rect_filled(
                Rect::from_min_max(
                    pos2(x0, rect.top()),
                    pos2((x1 + 0.5).min(rect.right()), rect.bottom()),
                ),
                0.0,
                color,
            );
        }

        painter.rect_stroke(
            rect,
            0.0,
            ui.visuals().widgets.noninteractive.bg_stroke,
            StrokeKind::Inside,
        );
    }
}

impl crate::ui::Window for ColorMapWindow {
    fn show_button(&mut self, ui: &mut Ui, data: &AppData) {
        let gradient = data.gradient();
        let color_map = data.color_map();
        if ui.button("Color map").clicked() {
            ui.close();
            self.gradient_name = gradient.name().to_owned();
            self.stops = gradient.stops().to_vec();
            self.interpolation = gradient.interpolation();
            self.offset = color_map.offset();
            self.scale = color_map.scale();
            self.range_mode = color_map.range_mode();
            if let RangeMode::Fixed { min, max } = self.range_mode {
                self.fixed_min = min;
                self.fixed_max = max;
            } else {
                self.fixed_min = 0.0;
                self.fixed_max = 0.0;
            }
            self.transfer_function = color_map.transfer_function();
            self.symmetric = color_map.symmetric();
            self.show = true;
            self.gradient_error = None;
        }
    }

    fn render(&mut self, ui: &mut Ui, _data: &AppData) -> Option<Action> {
        if !self.show {
            return None;
        }

        let mut action = None;

        Window::new("Color Map")
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                section(ui, "Gradient", |ui| {
                    Grid::new("gradient").spacing([12.0, 6.0]).show(ui, |ui| {
                        ui.label("Preset:")
                            .on_hover_text("Choose a built-in gradient or edit its color stops to create a custom gradient.");

                        ComboBox::from_id_salt("gradient_preset")
                            .selected_text(&self.gradient_name)
                            .show_ui(ui, |ui| {
                                for gradient in preset::builtin_gradients() {
                                    if ui
                                        .selectable_label(
                                            self.gradient_name == gradient.name(),
                                            gradient.name(),
                                        )
                                        .on_hover_text(format!("Use the {} gradient.", gradient.name()))
                                        .clicked()
                                    {
                                        self.gradient_name = gradient.name().to_owned();
                                        self.stops = gradient.stops().to_vec();
                                        self.interpolation = gradient.interpolation();
                                        self.gradient_error = None;
                                    }
                                }
                            });

                        ui.label("Interpolation:")
                            .on_hover_text("Controls how colors are blended between consecutive stops.");

                        ComboBox::from_id_salt("gradient_interpolation")
                            .selected_text(match self.interpolation {
                                Interpolation::Linear => "Linear",
                                Interpolation::EaseIn => "Ease in",
                                Interpolation::EaseOut => "Ease out",
                                Interpolation::EaseInOut => "Ease in-out",
                                Interpolation::Step => "Step",
                                Interpolation::Smoothstep => "Smoothstep",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.interpolation, Interpolation::Linear, "Linear")
                                    .on_hover_text("Blend colors at a constant rate.");

                                ui.selectable_value(&mut self.interpolation, Interpolation::EaseIn, "Ease in")
                                    .on_hover_text("Start slowly, then accelerate.");

                                ui.selectable_value(&mut self.interpolation, Interpolation::EaseOut, "Ease out")
                                    .on_hover_text("Start quickly, then decelerate.");

                                ui.selectable_value(&mut self.interpolation, Interpolation::EaseInOut, "Ease in-out")
                                    .on_hover_text("Start slowly, accelerate in the middle, then slow down.");

                                ui.selectable_value(&mut self.interpolation, Interpolation::Step, "Step")
                                    .on_hover_text("Keep the first stop's color until the next stop.");

                                ui.selectable_value(&mut self.interpolation, Interpolation::Smoothstep, "Smoothstep")
                                    .on_hover_text("Blend smoothly with zero slope at both ends.");
                            });
                    });

                    ui.add_space(6.0);
                    self.draw_gradient_preview(ui);
                    ui.add_space(12.0);

                    ui.label(RichText::new("Color stops").strong());

                    // Keep the editable stop list ordered by position.
                    self.stops.sort_by_key(|stop| stop.t);

                    let mut remove_stop = None;
                    let mut gradient_changed = false;

                    for (i, stop) in self.stops.iter_mut().enumerate() {
                        ui.push_id(("gradient_stop", i), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(format!("Stop {}", i + 1));

                                let mut t = stop.t.into_inner();

                                if ui
                                    .add(
                                        DragValue::new(&mut t)
                                            .range(0.0..=1.0)
                                            .speed(0.01)
                                            .fixed_decimals(3),
                                    )
                                    .changed()
                                {
                                    stop.t = OrderedFloat(t);
                                    gradient_changed = true;
                                }

                                let mut color = Color32::from_rgba_unmultiplied(
                                    stop.color.r,
                                    stop.color.g,
                                    stop.color.b,
                                    stop.color.a,
                                );

                                if ui.color_edit_button_srgba(&mut color).changed() {
                                    stop.color = ColorStop::new(
                                        t,
                                        Rgba8::new(color.r(), color.g(), color.b(), color.a()),
                                    )
                                    .color;

                                    gradient_changed = true;
                                }

                                if ui.small_button("−").clicked() {
                                    remove_stop = Some(i);
                                }
                            });
                        });
                    }

                    if let Some(index) = remove_stop {
                        if self.stops.len() > 1 {
                            self.stops.remove(index);
                            gradient_changed = true;
                        }
                    }

                    ui.horizontal(|ui| {
                        if ui.button("+ Add stop").clicked() {
                            let mut sorted = self.stops.clone();
                            sorted.sort_by_key(|stop| stop.t);

                            let (t, color) = match sorted.len() {
                                0 => (0.0, Rgba8::new(255, 255, 255, 255)),
                                1 => (1.0, sorted[0].color),
                                _ => {
                                    // Insert at the midpoint of the largest gap.
                                    let mut gap = (0.0_f32, 0.0_f32, 1.0_f32);

                                    for pair in sorted.windows(2) {
                                        let a = pair[0].t.into_inner();
                                        let b = pair[1].t.into_inner();

                                        if b - a > gap.0 {
                                            gap = (b - a, a, b);
                                        }
                                    }

                                    let t = (gap.1 + gap.2) * 0.5;

                                    let left = sorted
                                        .iter()
                                        .rev()
                                        .find(|stop| stop.t.into_inner() < t)
                                        .unwrap();

                                    let right =
                                        sorted.iter().find(|stop| stop.t.into_inner() > t).unwrap();

                                    let local_t = (t - left.t.into_inner())
                                        / (right.t.into_inner() - left.t.into_inner());

                                    let lerp = |a: u8, b: u8| {
                                        (a as f32 + (b as f32 - a as f32) * local_t)
                                            .round()
                                            .clamp(0.0, 255.0)
                                            as u8
                                    };

                                    (
                                        t,
                                        Rgba8::new(
                                            lerp(left.color.r, right.color.r),
                                            lerp(left.color.g, right.color.g),
                                            lerp(left.color.b, right.color.b),
                                            lerp(left.color.a, right.color.a),
                                        ),
                                    )
                                }
                            };

                            self.stops.push(ColorStop::new(t, color));
                            self.stops.sort_by_key(|stop| stop.t);
                            gradient_changed = true;
                        }
                    });

                    if gradient_changed {
                        self.gradient_name = "Custom".to_owned();
                    }

                    // Validate positions without panicking in Gradient::new().
                    let mut sorted_positions: Vec<f32> =
                        self.stops.iter().map(|stop| stop.t.into_inner()).collect();

                    sorted_positions.sort_by(f32::total_cmp);

                    self.gradient_error =
                        if sorted_positions.windows(2).any(|pair| pair[0] == pair[1]) {
                            Some("Color stop positions must be unique.".to_owned())
                        } else {
                            None
                        };

                    if let Some(error) = &self.gradient_error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                });

                section(ui, "Mapping", |ui| {
                    self.draw_mapping_preview(ui);
                    self.draw_gradient_trasformation_preview(ui);
                    ui.add_space(6.0);
                    Grid::new("color_map_controls")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Range:").on_hover_text("Determines how input values are normalized before color mapping.");
                            ComboBox::from_id_salt("color_map_range")
                                .selected_text(match self.range_mode {
                                    RangeMode::Global => "Global",
                                    RangeMode::PerSample => "Per sample",
                                    RangeMode::Fixed { .. } => "Fixed",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.range_mode,
                                        RangeMode::Global,
                                        "Global",
                                    );
                                    ui.selectable_value(
                                        &mut self.range_mode,
                                        RangeMode::PerSample,
                                        "Per sample",
                                    );
                                    ui.selectable_value(
                                        &mut self.range_mode,
                                        RangeMode::Fixed {
                                            min: self.fixed_min,
                                            max: self.fixed_max,
                                        },
                                        "Fixed",
                                    );
                                });
                            ui.end_row();

                            if matches!(self.range_mode, RangeMode::Fixed { .. }) {
                                ui.label("Minimum:").on_hover_text("Lower bound of the input range when Fixed range is selected.");
                                ui.add(DragValue::new(&mut self.fixed_min));
                                ui.end_row();

                                ui.label("Maximum:").on_hover_text("Upper bound of the input range when Fixed range is selected.");
                                ui.add(DragValue::new(&mut self.fixed_max));
                                ui.end_row();
                            }

                            ui.label("Offset:").on_hover_text("Neutral input position. Values below and above this position are mapped relative to it.");
                            ui.add(DragValue::new(&mut self.offset).speed(0.01));
                            ui.end_row();

                            ui.label("Scale:").on_hover_text("Controls the magnitude of the mapped output. Zero collapses the mapping to zero.");
                            ui.add(DragValue::new(&mut self.scale).speed(0.01));
                            ui.end_row();

                            ui.label("Transfer function:").on_hover_text("Controls the nonlinear shaping applied to normalized values.");
                            ComboBox::from_id_salt("color_map_transfer")
                                .selected_text(match self.transfer_function {
                                    TransferFunction::Linear => "Linear",
                                    TransferFunction::Logarithmic => "Logarithmic",
                                    TransferFunction::Quadratic => "Quadratic",
                                    TransferFunction::Power(_) => "Power",
                                    TransferFunction::Exponential => "Exponential",
                                    TransferFunction::Sigmoid { .. } => "Sigmoid",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Linear,
                                        "Linear",
                                    );
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Logarithmic,
                                        "Logarithmic",
                                    );
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Quadratic,
                                        "Quadratic",
                                    );
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Power(2.0),
                                        "Power",
                                    );
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Exponential,
                                        "Exponential",
                                    );
                                    ui.selectable_value(
                                        &mut self.transfer_function,
                                        TransferFunction::Sigmoid {
                                            steepness: 10.0,
                                            midpoint: 0.5,
                                        },
                                        "Sigmoid",
                                    );
                                });
                            ui.end_row();

                            match &mut self.transfer_function {
                                TransferFunction::Power(exponent) => {
                                    ui.horizontal(|ui| {
                                        ui.label("Exponent:")
                                            .on_hover_text("Controls the curve shape. Values above 1 emphasize larger normalized values; values below 1 emphasize smaller ones.");

                                        ui.add(
                                            DragValue::new(exponent)
                                                .range(0.1..=10.0)
                                                .speed(0.1),
                                        )
                                        .on_hover_text("Power exponent.");
                                    });
                                }

                                TransferFunction::Sigmoid {
                                    steepness,
                                    midpoint,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Steepness:")
                                            .on_hover_text("Controls how sharply the sigmoid transitions around its midpoint.");

                                        ui.add(
                                            DragValue::new(steepness)
                                                .range(0.1..=30.0)
                                                .speed(0.1),
                                        )
                                        .on_hover_text("Higher values produce a steeper transition.");
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Midpoint:")
                                            .on_hover_text("Normalized input value at the center of the sigmoid transition.");

                                        ui.add(
                                            DragValue::new(midpoint)
                                                .range(0.0..=1.0)
                                                .speed(0.01)
                                                .fixed_decimals(2),
                                        )
                                        .on_hover_text("0 places the transition at the lower endpoint; 1 places it at the upper endpoint.");
                                    });
                                }

                                _ => {}
                            }
                        });

                        ui.checkbox(&mut self.symmetric, "Symmetric around neutral point")
                            .on_hover_text(
                                "Mirror the mapping symmetrically around the neutral point (offset), \
                                 so inputs equally distant from the neutral point produce equal-magnitude \
                                 outputs with opposite signs.",
                            );
                });

                ui.add_space(6.0);
                ui.separator();

                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(self.gradient_error.is_none(), Button::new("Apply"))
                        .clicked()
                    {
                        self.show = false;

                        action = Some(Action::Command(Box::new(SetColorMap::new(
                            Gradient::new(
                                self.gradient_name.clone(),
                                self.stops.clone(),
                                self.interpolation,
                            ),
                            ColorMap::new(
                                self.offset,
                                self.scale,
                                self.range_mode,
                                self.transfer_function,
                                self.symmetric,
                            ),
                        ))));
                    }

                    if ui.button("Cancel").clicked() {
                        self.show = false
                    }
                });
            });

        action
    }
}
