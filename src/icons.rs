use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, TextureHandle, TextureOptions, pos2};
use rasterlottie::{Animation, PreparedAnimation, RenderConfig, Renderer, Rgba8};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Interaction {
    Hover,
    HoverReplay,
    ClickReplay,
    Toggle,
    Loop,
}

struct IconInstance {
    prepared: Option<PreparedAnimation>,
    first_frame: f32,
    last_frame: f32,
    frame_rate: f32,
    frame: f32,
    direction: f32,
    interaction: Interaction,
    active: bool,
    was_hovered: bool,
    last_tick: Instant,
    rendered_frame: Option<i32>,
    rendered_color: Color32,
    texture: Option<TextureHandle>,
}

impl IconInstance {
    fn new(icon: &'static str) -> Self {
        let mut instance = Self {
            prepared: None,
            first_frame: 0.0,
            last_frame: 0.0,
            frame_rate: 30.0,
            frame: 0.0,
            direction: 0.0,
            interaction: interaction_for(icon),
            active: false,
            was_hovered: false,
            last_tick: Instant::now(),
            rendered_frame: None,
            rendered_color: Color32::TRANSPARENT,
            texture: None,
        };

        if let Some(source) = animation_json(icon) {
            if let Ok(animation) = Animation::from_json_str(source) {
                instance.first_frame = animation.in_point;
                instance.last_frame = (animation.out_point - 1.0).max(animation.in_point);
                instance.frame_rate = animation.frame_rate.max(1.0);
                instance.frame = instance.first_frame;
                instance.prepared = Renderer::target_corpus().prepare(&animation).ok();
            }
        }

        instance
    }

    fn advance(&mut self, hovered: bool, clicked: bool, active: Option<bool>, reduce_motion: bool) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;

        if reduce_motion {
            if let Some(active) = active {
                self.active = active;
            }
            self.frame = if self.active {
                self.last_frame
            } else {
                self.first_frame
            };
            self.direction = 0.0;
            self.was_hovered = hovered;
            return;
        }

        match self.interaction {
            Interaction::Hover => {
                self.direction = if hovered {
                    1.0
                } else if self.frame > self.first_frame {
                    -1.0
                } else {
                    0.0
                };
            }
            Interaction::HoverReplay => {
                if hovered && !self.was_hovered {
                    self.frame = self.first_frame;
                    self.direction = 1.0;
                }
            }
            Interaction::ClickReplay => {
                if clicked {
                    self.frame = self.first_frame;
                    self.direction = 1.0;
                }
            }
            Interaction::Toggle => {
                if let Some(next_active) = active {
                    if next_active != self.active {
                        self.active = next_active;
                        self.direction = if next_active { 1.0 } else { -1.0 };
                    }
                } else if clicked {
                    self.active = !self.active;
                    self.direction = if self.active { 1.0 } else { -1.0 };
                }
            }
            Interaction::Loop => {
                self.direction = 1.0;
            }
        }

        self.was_hovered = hovered;

        if self.direction == 0.0 {
            return;
        }

        self.frame += self.direction * elapsed * self.frame_rate;

        if self.frame >= self.last_frame {
            self.frame = self.last_frame;
            if self.interaction == Interaction::Loop {
                self.frame = self.first_frame;
            } else {
                self.direction = 0.0;
            }
        } else if self.frame <= self.first_frame {
            self.frame = self.first_frame;
            self.direction = 0.0;
        }
    }

    fn update_texture(&mut self, context: &egui::Context, color: Color32) {
        let frame_index = self.frame.round() as i32;
        if self.rendered_frame == Some(frame_index) && self.rendered_color == color {
            return;
        }

        let Some(prepared) = self.prepared.as_ref() else {
            return;
        };

        let rendered = prepared.render_frame(
            frame_index as f32,
            RenderConfig::new(Rgba8::TRANSPARENT, 1.0),
        );

        let Ok(mut frame) = rendered else {
            self.prepared = None;
            self.texture = None;
            return;
        };

        for pixel in frame.pixels.chunks_exact_mut(4) {
            if pixel[3] > 0 {
                pixel[0] = color.r();
                pixel[1] = color.g();
                pixel[2] = color.b();
            }
        }

        let image = egui::ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            &frame.pixels,
        );

        if let Some(texture) = self.texture.as_mut() {
            texture.set(image, TextureOptions::LINEAR);
        } else {
            self.texture = Some(context.load_texture(
                format!("useanimations-{frame_index}"),
                image,
                TextureOptions::LINEAR,
            ));
        }

        self.rendered_frame = Some(frame_index);
        self.rendered_color = color;
    }
}

#[derive(Default)]
pub struct AnimatedIcons {
    instances: HashMap<(&'static str, &'static str), IconInstance>,
}

impl AnimatedIcons {
    pub fn draw(
        &mut self,
        context: &egui::Context,
        ui: &mut egui::Ui,
        instance: &'static str,
        icon: &'static str,
        rect: Rect,
        hovered: bool,
        clicked: bool,
        active: Option<bool>,
        color: Color32,
        reduce_motion: bool,
    ) {
        let runtime = self
            .instances
            .entry((instance, icon))
            .or_insert_with(|| IconInstance::new(icon));

        runtime.advance(hovered, clicked, active, reduce_motion);
        runtime.update_texture(context, color);

        if let Some(texture) = runtime.texture.as_ref() {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else if let Some(source) = static_svg(icon) {
            ui.put(
                rect,
                egui::Image::new(source)
                    .fit_to_exact_size(rect.size())
                    .tint(color),
            );
        }

        if runtime.direction != 0.0 {
            context.request_repaint_after(Duration::from_millis(16));
        }
    }
}

fn interaction_for(icon: &str) -> Interaction {
    match icon {
        "camera" | "crop" | "save" | "checkCircle" | "stopCircle" | "scissors" | "refresh" => {
            Interaction::ClickReplay
        }
        "video" | "menu" | "playPause" => Interaction::Toggle,
        "sun" | "moon" | "arrowRight" | "image" | "penTool" => Interaction::HoverReplay,
        "loop" => Interaction::Loop,
        _ => Interaction::Hover,
    }
}

fn animation_json(icon: &str) -> Option<&'static str> {
    match icon {
        "camera" => Some(include_str!("../assets/useanimations/camera.json")),
        "video" => Some(include_str!("../assets/useanimations/video.json")),
        "crop" => Some(include_str!("../assets/useanimations/crop.json")),
        "copy" => Some(include_str!("../assets/useanimations/copy.json")),
        "save" => Some(include_str!("../assets/useanimations/save.json")),
        "edit" => Some(include_str!("../assets/useanimations/edit.json")),
        "settings" => Some(include_str!("../assets/useanimations/settings.json")),
        "sun" => Some(include_str!("../assets/useanimations/sun.json")),
        "moon" => Some(include_str!("../assets/useanimations/moon.json")),
        "checkCircle" => Some(include_str!("../assets/useanimations/checkCircle.json")),
        "stopCircle" => Some(include_str!("../assets/useanimations/stopCircle.json")),
        "playPause" => Some(include_str!("../assets/useanimations/playPause.json")),
        "menu" => Some(include_str!("../assets/useanimations/menu.json")),
        "scissors" => Some(include_str!("../assets/useanimations/scissors.json")),
        "trash" => Some(include_str!("../assets/useanimations/trash.json")),
        "arrowRight" => Some(include_str!("../assets/useanimations/arrowRight.json")),
        "image" => Some(include_str!("../assets/useanimations/image.json")),
        "penTool" => Some(include_str!("../assets/useanimations/penTool.json")),
        "refresh" => Some(include_str!("../assets/useanimations/refresh.json")),
        "zoomIn" => Some(include_str!("../assets/useanimations/zoomIn.json")),
        "crosshair" => Some(include_str!("../assets/useanimations/crosshair.json")),
        "monitor" => Some(include_str!("../assets/useanimations/monitor.json")),
        "film" => Some(include_str!("../assets/useanimations/film.json")),
        "grid" => Some(include_str!("../assets/useanimations/grid.json")),
        "xSquare" => Some(include_str!("../assets/useanimations/xSquare.json")),
        _ => None,
    }
}

fn static_svg(icon: &str) -> Option<egui::ImageSource<'static>> {
    match icon {
        "camera" => Some(egui::include_image!("../assets/useanimations/camera.svg")),
        "video" => Some(egui::include_image!("../assets/useanimations/video.svg")),
        "crop" => Some(egui::include_image!("../assets/useanimations/crop.svg")),
        "copy" => Some(egui::include_image!("../assets/useanimations/copy.svg")),
        "save" => Some(egui::include_image!("../assets/useanimations/save.svg")),
        "edit" => Some(egui::include_image!("../assets/useanimations/edit.svg")),
        "settings" => Some(egui::include_image!("../assets/useanimations/settings.svg")),
        "sun" => Some(egui::include_image!("../assets/useanimations/sun.svg")),
        "moon" => Some(egui::include_image!("../assets/useanimations/moon.svg")),
        "checkCircle" => Some(egui::include_image!(
            "../assets/useanimations/checkCircle.svg"
        )),
        "stopCircle" => Some(egui::include_image!(
            "../assets/useanimations/stopCircle.svg"
        )),
        "playPause" => Some(egui::include_image!(
            "../assets/useanimations/playPause.svg"
        )),
        "menu" => Some(egui::include_image!("../assets/useanimations/menu.svg")),
        "scissors" => Some(egui::include_image!("../assets/useanimations/scissors.svg")),
        "trash" => Some(egui::include_image!("../assets/useanimations/trash.svg")),
        "arrowRight" => Some(egui::include_image!(
            "../assets/useanimations/arrowRight.svg"
        )),
        "image" => Some(egui::include_image!("../assets/useanimations/image.svg")),
        "penTool" => Some(egui::include_image!("../assets/useanimations/penTool.svg")),
        "refresh" => Some(egui::include_image!("../assets/useanimations/refresh.svg")),
        "grid" => Some(egui::include_image!("../assets/useanimations/grid.svg")),
        "xSquare" => Some(egui::include_image!("../assets/useanimations/xSquare.svg")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{animation_json, static_svg};

    #[test]
    fn bundled_animation_json_is_valid() {
        for icon in [
            "camera",
            "video",
            "crop",
            "copy",
            "save",
            "edit",
            "settings",
            "sun",
            "moon",
            "checkCircle",
            "stopCircle",
            "playPause",
            "menu",
            "scissors",
            "trash",
            "arrowRight",
            "image",
            "penTool",
            "refresh",
            "zoomIn",
            "crosshair",
            "monitor",
            "film",
            "grid",
            "xSquare",
        ] {
            let source = animation_json(icon).expect("icon asset should be bundled");
            rasterlottie::Animation::from_json_str(source)
                .unwrap_or_else(|error| panic!("{icon} is invalid: {error}"));
        }
    }

    #[test]
    fn static_svg_fallbacks_are_available_for_interface_icons() {
        for icon in [
            "camera",
            "video",
            "crop",
            "copy",
            "save",
            "edit",
            "settings",
            "sun",
            "moon",
            "checkCircle",
            "stopCircle",
            "playPause",
            "menu",
            "scissors",
            "trash",
            "arrowRight",
            "image",
            "penTool",
            "refresh",
            "grid",
            "xSquare",
        ] {
            assert!(static_svg(icon).is_some(), "{icon} has no SVG fallback");
        }
    }
}
