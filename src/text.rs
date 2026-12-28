use cosmic_text::{Attrs, Buffer, Color, FontSystem, Metrics, Shaping, SwashCache};

use crate::api::ApiReply;

pub const TEXT_WIDTH: u32 = 1920;
pub const TEXT_HEIGHT: u32 = 1080;

pub enum ApiView {
    Idle,
    Loading,
    Ready(ApiReply),
    Failed(String),
}

pub struct TextPainter {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

impl TextPainter {
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        }
    }

    pub fn paint(
        &mut self,
        api: &ApiView,
        api_url: &str,
        selected_action: usize,
        diagnostics_open: bool,
        adapter_description: &str,
    ) -> Vec<u8> {
        let mut pixels = vec![0_u8; (TEXT_WIDTH * TEXT_HEIGHT * 4) as usize];

        self.draw_label(&mut pixels, "MYSTIFY TV PROBE", 142, 135, 72.0, 1680, [242, 246, 255]);
        self.draw_label(
            &mut pixels,
            "A native Rust graphics and input experiment for Google TV",
            148,
            242,
            30.0,
            1600,
            [174, 190, 219],
        );

        self.draw_label(&mut pixels, "RENDERER", 150, 390, 22.0, 420, [129, 157, 209]);
        self.draw_label(&mut pixels, "wgpu 30  /  Vulkan", 150, 432, 34.0, 680, [234, 240, 255]);
        self.draw_label(&mut pixels, "TEXT", 720, 390, 22.0, 420, [129, 157, 209]);
        self.draw_label(&mut pixels, "cosmic-text 0.19", 720, 432, 34.0, 680, [234, 240, 255]);
        self.draw_label(&mut pixels, "INPUT", 1290, 390, 22.0, 420, [129, 157, 209]);
        self.draw_label(&mut pixels, "winit 0.30", 1290, 432, 34.0, 500, [234, 240, 255]);

        self.draw_label(&mut pixels, "LOCAL HTTP API", 150, 570, 24.0, 700, [129, 157, 209]);

        match api {
            ApiView::Idle => {
                self.draw_label(&mut pixels, "Waiting to request the local API…", 150, 626, 36.0, 1500, [231, 236, 249]);
            }
            ApiView::Loading => {
                self.draw_label(&mut pixels, "Connecting to the local API…", 150, 626, 36.0, 1500, [231, 236, 249]);
            }
            ApiView::Ready(reply) => {
                self.draw_label(&mut pixels, "CONNECTED", 150, 626, 34.0, 520, [105, 226, 169]);
                self.draw_label(&mut pixels, &reply.message, 150, 690, 42.0, 1500, [248, 250, 255]);
                self.draw_label(
                    &mut pixels,
                    &format!("Server: {}    ·    {}", reply.server, reply.timestamp),
                    150,
                    754,
                    25.0,
                    1500,
                    [174, 190, 219],
                );
            }
            ApiView::Failed(error) => {
                self.draw_label(&mut pixels, "CONNECTION FAILED", 150, 626, 34.0, 800, [255, 142, 149]);
                self.draw_label(&mut pixels, error, 150, 690, 27.0, 1500, [231, 203, 210]);
            }
        }

        if diagnostics_open {
            self.draw_label(&mut pixels, "GPU ADAPTER", 150, 820, 22.0, 400, [129, 157, 209]);
            self.draw_label(&mut pixels, adapter_description, 150, 860, 26.0, 1500, [231, 236, 249]);
            self.draw_label(&mut pixels, "API endpoint:", 150, 906, 22.0, 280, [129, 157, 209]);
            self.draw_label(&mut pixels, api_url, 390, 906, 22.0, 1400, [174, 190, 219]);
        } else {
            self.draw_label(&mut pixels, api_url, 150, 820, 22.0, 1500, [174, 190, 219]);
        }

        let refresh = if selected_action == 0 {
            ">  REFRESH LOCAL API"
        } else {
            "   REFRESH LOCAL API"
        };
        let details = if selected_action == 1 {
            ">  GPU DETAILS"
        } else {
            "   GPU DETAILS"
        };
        self.draw_label(&mut pixels, refresh, 190, 972, 25.0, 640, [242, 246, 255]);
        self.draw_label(&mut pixels, details, 1120, 972, 25.0, 640, [242, 246, 255]);
        self.draw_label(
            &mut pixels,
            "D-PAD: move  ·  OK / ENTER: select  ·  BACK / ESC: exit",
            150,
            1030,
            20.0,
            1600,
            [139, 154, 183],
        );

        pixels
    }

    fn draw_label(
        &mut self,
        pixels: &mut [u8],
        text: &str,
        x: i32,
        y: i32,
        font_size: f32,
        max_width: u32,
        rgb: [u8; 3],
    ) {
        let mut buffer = Buffer::new_empty(Metrics::new(font_size, font_size * 1.35));
        buffer.set_size(Some(max_width as f32), Some(font_size * 1.8));
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer.draw(
            &mut self.font_system,
            &mut self.swash_cache,
            Color::rgb(rgb[0], rgb[1], rgb[2]),
            |glyph_x, glyph_y, glyph_width, glyph_height, color| {
                let [red, green, blue, alpha] = color.as_rgba();
                let source_alpha = alpha as f32 / 255.0;

                for row in 0..glyph_height {
                    for column in 0..glyph_width {
                        let target_x = x + glyph_x + column as i32;
                        let target_y = y + glyph_y + row as i32;
                        if target_x < 0
                            || target_y < 0
                            || target_x >= TEXT_WIDTH as i32
                            || target_y >= TEXT_HEIGHT as i32
                        {
                            continue;
                        }

                        let index = ((target_y as u32 * TEXT_WIDTH + target_x as u32) * 4) as usize;
                        let destination_alpha = pixels[index + 3] as f32 / 255.0;
                        let output_alpha = source_alpha + destination_alpha * (1.0 - source_alpha);

                        for (channel, source) in [red, green, blue].into_iter().enumerate() {
                            let destination = pixels[index + channel] as f32;
                            let output = if output_alpha > 0.0 {
                                (source as f32 * source_alpha
                                    + destination * destination_alpha * (1.0 - source_alpha))
                                    / output_alpha
                            } else {
                                0.0
                            };
                            pixels[index + channel] = output.round().clamp(0.0, 255.0) as u8;
                        }
                        pixels[index + 3] = (output_alpha * 255.0).round() as u8;
                    }
                }
            },
        );
    }
}
