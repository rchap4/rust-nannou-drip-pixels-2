// SPDX-License-Identifier: CC-BY-NC-SA-4.0
// Copyright 2026 RChapman

// Nannou 0.20.0 application boilerplate
use config::{Config, ConfigError, File};
use core::ops::Range;
use log::{debug, info};
use nannou::rand::prelude::IteratorRandom;
use nannou::{
    noise::{NoiseFn, OpenSimplex},
    prelude::*,
    rand::rngs,
};
use serde::Deserialize;
use std::collections::VecDeque;
use std::fmt;

// Stucts for configuration
#[derive(Debug, Deserialize)]
#[allow(unused)]
struct Settings {
    debug: bool,
    update_frequency: f32,
    background_file: String,
    pixel_config: PixelConfig,
    drip_config: DripConfig,
}

impl Settings {
    pub(crate) fn new() -> Result<Self, ConfigError> {
        let s = Config::builder()
            // Start off by merging in the "default" configuration file
            .add_source(File::with_name("config/default"))
            .add_source(File::with_name(&"config/settings".to_string()).required(false))
            .build()?;

        // Now that we're done, let's access our configuration
        println!("debug: {:?}", s.get_bool("debug"));
        println!("pixel config: {:?}", s.get::<f32>("pixel_config.radius"));

        // You can deserialize (and thus freeze) the entire configuration as
        s.try_deserialize()
    }
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
struct PixelConfig {
    radius: f32,
    new_radius_min: f32,
    new_radius_max: f32,
    velocity: f32,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
struct DripConfig {
    lifetime_decay_factor: f32,
    drip_lifetime: f32,
    max_drips_length: i32,
    new_drip_lifetime_min: f32,
    new_drip_lifetime_max: f32,
}

// The model containing our application state
struct Model {
    _window: Entity,
    drips: VecDeque<Drip>,
    noise: nannou::noise::OpenSimplex,
    settings: Settings,
    background_texture: Handle<Image>,
}

#[derive(Debug)]
struct Blur {
    color: Hsva,
    origin: Point2,
    radius: f32,
}

#[derive(Debug)]
struct Pixel {
    origin: Point2,
    color: Hsva,
    velocity: f32,
    radius: f32,
    blurs: Option<Vec<Blur>>,
}

impl Pixel {
    fn generate_blurs(&self) -> Option<Vec<Blur>> {
        let blur_steps = 32;
        let blurs = (1..blur_steps)
            .rev()
            .map(|b| {
                let alpha = 1.0 - clamp(1.0 / blur_steps as f32 * b as f32, 0.0, 1.0);

                // self.radius is pixels radius
                let radius = clamp(self.radius / blur_steps as f32 * b as f32, 1.0, self.radius);
                // let radius = 3.0 - (b as f32 / 32.0 + 1.0);
                // println!("radius: {}, alpha: {}", radius, alpha);

                // self.color = pixels color
                let blur_color = self.color.with_alpha(alpha);
                Blur {
                    origin: self.origin,
                    radius: radius + 2.0,
                    color: blur_color,
                }
            })
            .collect();
        Some(blurs)
    }

    // fn generate_pixel(&self) - > Pixel or Vec<Pixel> // <- TODO
}
impl fmt::Display for Pixel {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.

        if let Some(b) = &self.blurs {
            b.iter()
                .map(|i| write!(f, "Color: {:#?}\nBlur color: {:#?}\n", self.color, i.color))
                .collect()
        } else {
            write!(f, "Color: {:#?}\n", self.color)
        }
    }
}

struct Drip {
    pixels: Vec<Pixel>,
    lifetime: f32,
}

fn generate_drips(
    horizontal_origins: Range<i32>,
    pixel_color: Hsva,
    drip_lifetime: f32,
    velocity: f32,
    radius: f32,
    win_height: f32,
) -> VecDeque<Drip> {
    horizontal_origins
        .into_iter()
        .filter(|i| i % 50 == 0)
        .map(|x| {
            let y_jitter = random_range(-50.0, 30.0);

            // 1/4 forth Window height > 0 is 150
            // Shift this by the y jitter for the initial y value
            let initial_pixel_y = (win_height / (2.0 * 2.0)) + y_jitter;
            info!("Initial Ys: {}", initial_pixel_y);
            // Pixel radius and velocity for model and initial pixels, using configuration
            let mut p = Pixel {
                origin: pt2(x as f32, initial_pixel_y),
                color: pixel_color,
                velocity,
                radius,
                blurs: None,
            };

            let blurs = Pixel::generate_blurs(&p);
            p.blurs = blurs;
            let pixels = vec![p];
            Drip {
                pixels,
                lifetime: drip_lifetime,
            }
        })
        .collect()
}

fn model(app: &App) -> Model {
    let _window = app
        .new_window()
        .view(view)
        // .clear_color(WHITE)
        .size(800, 600)
        .build();

    // Update with a default settings struct
    let settings = Settings::new().unwrap();
    let background_texture = app.asset_server().load(&settings.background_file);
    // Move to configuration file
    app.set_update_rate(settings.update_frequency.into());
    //app.draw_for_window(_window).background().hsl(40.0, 1.0, 0.5);
    let win_width = app.window(_window).rect().w();
    let win_height = app.window(_window).rect().h();

    let pixel_color = Hsva::new(170.0, 0.8, 0.3, 0.70);
    let horizontal_origins = (win_width / -2.0) as i32..(win_width / 2.0) as i32;

    // Need one y cordinate for each drip in random range

    // Use modulo to space the drip origins every 50 pixels
    let drips = generate_drips(
        horizontal_origins,
        pixel_color,
        settings.drip_config.drip_lifetime,
        settings.pixel_config.velocity,
        settings.pixel_config.radius,
        win_height,
    );

    let noise = OpenSimplex::new(random_f32().round() as u32);

    Model {
        _window,
        drips,
        noise,
        settings,
        background_texture,
    }
}

// The update function called every frame
fn update(app: &App, model: &mut Model) {
    let elasped_frames = app.elapsed_frames() / 10;

    let updated_drips: VecDeque<Drip> = model
        .drips
        .iter()
        .clone()
        // .filter(|p|{ p.radius <= 15.0 }) // Filter out small pixels
        .map(|d| {
            let noise_value = map_range(
                model.noise.get([
                    d.pixels[0].origin.x as f64,
                    d.pixels[0].origin.y as f64,
                    elasped_frames as f64,
                ]),
                -1.0,
                1.0,
                -0.5,
                0.5,
            );

            // Scale the radius while perserving the sign of the noise value.
            let updated_pixels = d
                .pixels
                .iter()
                .clone()
                .map(|p| {
                    // New pixels have a variable radius 10.0 to 25.0 move to configuration
                    let new_radius = clamp(
                        p.radius + (p.velocity / 1000.0),
                        model.settings.pixel_config.new_radius_min,
                        model.settings.pixel_config.new_radius_max,
                    );

                    let new_origin = pt2(
                        p.origin.x + (noise_value),
                        (p.origin.y - (p.velocity * abs(noise_value as f32))).clamp(-300.0, 290.0),
                    );
                    // Want hue 170 - 245 WIth the clamp is the modulo 245 needed?
                    let updated_hue =
                        clamp((p.color.hue + (noise_value * 10.0)) % 245.0, 170.0, 245.0);

                    let updated_value = clamp(p.color.value + 0.05, p.color.value, 0.85);
                    let mut p = Pixel {
                        origin: new_origin,
                        color: Hsva::new(
                            updated_hue,
                            p.color.saturation,
                            updated_value,
                            p.color.alpha,
                        ),
                        velocity: p.velocity,
                        radius: new_radius,
                        blurs: None,
                    };
                    let updated_blurs = Pixel::generate_blurs(&p);
                    p.blurs = updated_blurs;
                    info!("Updated colors: {}", p);
                    p
                })
                .collect();

            // Lifetime decay factor move to config
            Drip {
                pixels: updated_pixels,
                lifetime: d.lifetime - (0.166 * 1.0),
            }
        })
        .collect();

    model.drips = updated_drips
        .into_iter()
        .filter(|i| i.lifetime > 0.0)
        .collect();

    // Move to configuration the max number of pixels in a drip
    if model.drips.len() < 30 {
        let win_width = app.window(model._window).rect().w();
        let win_height = app.window(model._window).rect().h();

        // Move pixel color generation to a function
        let pixel_color = Hsva::new(170.0, 0.8, 0.3, 0.50);

        // Move horizontal origins to a function
        let horizontal_origins = (win_width / -2.0) as i32..(win_width / 2.0) as i32;
        let mut sample_generator = rngs::ThreadRng::default();

        // Move x_origins generation to a function
        let x_origins: Vec<i32> = horizontal_origins
            .into_iter()
            .sample(
                &mut sample_generator,
                random_range((win_width / -2.0) as usize, (win_width / 2.0) as usize),
            )
            .into_iter()
            .filter(|i| i % 50 == 0)
            .collect();

        let y_jitter = random_range(-50.0, 30.0);

        // 1/4 forth Window height > 0 is 150
        // Shift this by the y jitter for the initial y value
        let initial_pixel_y = (win_height / (2.0 * 2.0)) + y_jitter;
        info!("Update pixel Ys: {}", initial_pixel_y);

        // Pixel radius and velocity for model and initial pixels, using configuration
        // Move lifetime range to configuraiton file and update pixel radius
        for o in x_origins {
            let mut p = Pixel {
                origin: pt2(o as f32, initial_pixel_y),
                color: pixel_color,
                velocity: model.settings.pixel_config.velocity,
                radius: model.settings.pixel_config.radius,
                blurs: None,
            };
            let new_blurs = p.generate_blurs();
            p.blurs = new_blurs;
            model.drips.push_back(Drip {
                pixels: vec![p],
                lifetime: random_range(
                    model.settings.drip_config.new_drip_lifetime_min,
                    model.settings.drip_config.new_drip_lifetime_max,
                ),
            });
        }
    }
}

// Implement the View trait to define the application view
fn view(app: &App, model: &Model) {
    // Get the drawing context
    let draw = app.draw();
    // draw.alpha_blend(BLEND_SUBTRACT);

    // Force the background to orange on the first frame
    if app.elapsed_frames() == 0 {
        // draw.background().color(WHITE);
        // draw.background().color(Hsla::new(190.0, 1.0, 0.8, 0.20));
        draw.rect()
            .w_h(
                app.window(model._window).rect().w(),
                app.window(model._window).rect().h(),
            )
            .texture(&model.background_texture);
    }
    //draw.background().color(Hsla::new(190.0, 1.0, 0.8, 0.20));

    for d in &model.drips {
        for p in d.pixels.iter() {
            // Main ellipse drawn on top (full color, sharp)
            draw.ellipse().xy(p.origin).color(p.color).radius(p.radius);
            // Draw blur
            p.blurs.iter().for_each(|blur| {
                for b in blur {
                    draw.ellipse().xy(b.origin).radius(b.radius).color(b.color);
                }
            });
        }
    }
}

fn main() {
    // Setup logging
    // env_logger::Builder::new().target(Target::Stdout).init();

    // Set up the application
    nannou::app(model)
        .update(update)
        .set_run_mode(RunMode::UntilExit)
        .run();
}
