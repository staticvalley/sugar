use eframe::egui;
use sugar::algorithm::{Point, SugarImage};

#[derive(Default)]
struct SugarConfig {
    filename: String,
    size: SizeFields,
    point_input: PointInputFields,
    points: Vec<Point>,
}

struct SizeFields {
    width: u32,
    height: u32,
    width_buffer: String,
    height_buffer: String,
}

impl Default for SizeFields {
    fn default() -> Self {
        Self {
            width: 256,
            height: 256,
            width_buffer: "256".to_string(),
            height_buffer: "256".to_string(),
        }
    }
}

struct PointInputFields {
    x: u32,
    y: u32,
    x_buffer: String,
    y_buffer: String,
    color: [f32; 3],
}

impl Default for PointInputFields {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            x_buffer: "0".to_string(),
            y_buffer: "0".to_string(),
            color: [0.0, 0.0, 0.0],
        }
    }
}

struct SugarApplication {
    config: SugarConfig,
    texture: Option<egui::TextureHandle>,
    regen: bool,
    scene_bounds: egui::Rect,
}

impl SugarApplication {
    fn new() -> Self {
        let mut conf = SugarConfig::default();
        conf.points.push(Point {
            x: 40,
            y: 40,
            color: [0.33, 0.0, 0.0],
        });
        conf.points.push(Point {
            x: 140,
            y: 140,
            color: [0.0, 0.33, 0.0],
        });
        conf.points.push(Point {
            x: 220,
            y: 30,
            color: [0.0, 0.0, 0.33],
        });
        Self {
            config: conf,
            texture: None,
            regen: false,
            scene_bounds: egui::Rect::ZERO,
        }
    }

    fn update_texture(&mut self, ctx: &egui::Context) {
        let mut image = SugarImage::new(
            self.config.size.width,
            self.config.size.height,
            &self.config.points,
        );
        image.color_pixels();
        let size = [
            image.buffer.width() as usize,
            image.buffer.height() as usize,
        ];
        println!("{:?}", size);
        let egui_img = egui::ColorImage::from_rgb(size, image.buffer.as_flat_samples().as_slice());
        match &mut self.texture {
            Some(texture) => texture.set(egui_img, egui::TextureOptions::default()),
            None => {
                self.texture =
                    Some(ctx.load_texture("sugar", egui_img, egui::TextureOptions::default()));
            }
        }
    }
}

impl eframe::App for SugarApplication {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }
            });
        });

        egui::Panel::left("config_panel").show(ui, |ui| {
            egui::containers::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(8.0);
                ui.heading("Image Configuration");
                ui.add_space(8.0);

                ui.group(|ui| {
                    ui.label("Image Size");
                    ui.add_space(4.0);
                    egui::Grid::new("image_settings_grid")
                        .num_columns(3)
                        .spacing([4.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Width:");
                            integer_input_field(
                                ui,
                                &mut self.config.size.width,
                                &mut self.config.size.width_buffer,
                                4096,
                            );
                            ui.label("px");
                            ui.end_row();

                            ui.label("Height:");
                            integer_input_field(
                                ui,
                                &mut self.config.size.height,
                                &mut self.config.size.height_buffer,
                                4096,
                            );
                            ui.label("px");
                            ui.end_row();
                        });
                });

                ui.group(|ui| {
                    ui.label("Add Voronoi Point");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("x:");
                        integer_input_field(
                            ui,
                            &mut self.config.point_input.x,
                            &mut self.config.point_input.x_buffer,
                            self.config.size.width,
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label("y:");
                        integer_input_field(
                            ui,
                            &mut self.config.point_input.y,
                            &mut self.config.point_input.y_buffer,
                            self.config.size.height,
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label("color:");
                        egui::widgets::color_picker::color_edit_button_rgb(
                            ui,
                            &mut self.config.point_input.color,
                        );
                    });

                    if ui.button("Add Point").clicked() {
                        // note: can add points right on top of each other, should check for this
                        // and report
                        self.config.points.push(Point {
                            x: self.config.point_input.x,
                            y: self.config.point_input.y,
                            color: self.config.point_input.color,
                        });
                    }
                });

                ui.group(|ui| {
                    ui.label("Point List");
                    let mut removed_point: Option<usize> = None;
                    for (i, point) in self.config.points.iter_mut().enumerate() {
                        ui.add_space(4.0);
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(format!("x: {}", point.x));
                                ui.label(format!("y: {}", point.y));
                            });

                            if ui.button("Delete").clicked() {
                                removed_point = Some(i);
                            }
                        });
                    }
                    if let Some(idx) = removed_point {
                        self.config.points.remove(idx);
                    }
                });

                ui.separator();
                ui.add_space(4.0);
                if ui.button("Generate").clicked() {
                    self.regen = true;
                }
            });
        });

        if self.regen {
            self.update_texture(ui.ctx());
            self.regen = false;
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(texture) = &self.texture {
                let image = egui::Image::from_texture(texture).fit_to_original_size(1.0);
                let scene = egui::Scene::new().zoom_range(0.1..=20.0);

                // might use hook later for hover details
                let _hook = scene.show(ui, &mut self.scene_bounds, |ui| {
                    ui.add(image);
                });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.heading("No Image Generated");
                });
            }
        });
    }
}

fn integer_input_field(ui: &mut egui::Ui, value: &mut u32, buffer: &mut String, max_int: u32) {
    let hook = ui.add(egui::TextEdit::singleline(buffer).desired_width(40.0));
    if hook.changed() {
        match buffer.parse::<u32>() {
            Ok(parsed_value) => *value = parsed_value.min(max_int),
            Err(_) => (),
        }
    }

    if hook.lost_focus() {
        *buffer = value.to_string();
    }
}

fn main() -> eframe::Result {
    //let initial_image: SugarImage = todo!("construct or generate your starting image");
    //let mut app = SugarApplication::new(initial_image);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "sugar",
        options,
        Box::new(|cc| Ok(Box::new(SugarApplication::new()))),
    )
}
