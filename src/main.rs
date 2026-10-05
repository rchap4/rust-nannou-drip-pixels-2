// Nannou 0.20.0 application boilerplate
use nannou::{ noise::{NoiseFn, OpenSimplex}, prelude::*};
use std::collections::VecDeque;


// The model containing our application state
struct Model {
    _window: Entity,
    drips: VecDeque<Drip>,
    noise: nannou::noise::OpenSimplex,
}

struct Pixel {
    origin: Point2,
    color: Hsva,
    velocity: f32,
    radius: f32,

}

struct Drip {
    pixels: Vec<Pixel>,
    lifetime: f32,
}

fn model(app: &App) -> Model {
    let _window = app.new_window()
        .view(view)
        // .clear_color(WHITE)
        .size(800, 600)
        .build();

    app.set_update_rate(30.0);
    //app.draw_for_window(_window).background().hsl(40.0, 1.0, 0.5);
    let win_width = app.window(_window).rect().w();
    let win_height = app.window(_window).rect().h();
    
    let pixel_color = Hsva::new(170.0, 0.8, 0.5, 0.70);
    let horizontal_origins = (win_width / -2.0) as i32..(win_width / 2.0) as i32;
    let drips = horizontal_origins.into_iter()
    .filter(|i|{ i % 50 == 0})
    .map(|x|{
        let p = Pixel {origin: pt2(x as f32, 200.0), color: pixel_color, velocity: 6.0, radius: 2.0 };
        let pixels = vec!(p);

        Drip { pixels: pixels, lifetime: 100.0 }
    
    }).collect();

    let noise = OpenSimplex::new(random_f32().round() as u32);

    Model { _window, drips, noise }
}

// The update function called every frame
fn update(app: &App, model: &mut Model) {
    let elasped_frames = app.elapsed_frames() / 10;
    
    let updated_drips: VecDeque<Drip> = model.drips.iter().clone()
        // .filter(|p|{ p.radius <= 15.0 })
        .map(|d|{
            let noise_value = map_range(model.noise.get([d.pixels[0].origin.x as f64, d.pixels[0].origin.y as f64, elasped_frames as f64]), -1.0, 1.0, -0.5,0.5);
            
            // Scale the radius while perserving the sign of the noise value.
            let updated_pixels = d.pixels.iter().clone().map(|p|{
                let new_radius = clamp(p.radius + (p.velocity / 1000.0), 1.0, 15.0);
            
                let new_origin = pt2(p.origin.x + (noise_value),
                    (p.origin.y  - (p.velocity * abs(noise_value as f32)))
                    .clamp(-300.0,290.0));
                // Want hue 170 - 245
                let updated_hue = clamp((p.color.hue + (noise_value * 10.0)) % 245.0, 170.0, 245.0);
                Pixel { 
                    origin: new_origin,
                    color: Hsva::new(updated_hue, p.color.saturation, p.color.value, p.color.alpha),
                    velocity: p.velocity,
                    radius: new_radius,
                }
                
            }).collect();
            
            Drip { pixels: updated_pixels, lifetime: d.lifetime - 0.166 }

        }).collect();

    model.drips = updated_drips.into_iter().filter(|i|{
        i.lifetime > 0.0
    }).collect();

    if model.drips.len() < 30 {
        let win_width = app.window(model._window).rect().w();
        let win_height = app.window(model._window).rect().h();
   
        let pixel_color = Hsva::new(170.0, 0.8, 0.5, 0.70);
        let horizontal_origins = (win_width / -2.0) as i32..(win_width / 2.0) as i32;
        let x_origins:Vec<i32> = horizontal_origins.into_iter()
            .filter(|i|{ i % 50 == 0}).collect();

        for o in x_origins {
            let p = Pixel { origin: pt2(o as f32, 200.0), color: pixel_color, velocity: 6.0, radius: 2.0 };
            model.drips.push_back(Drip{ pixels: vec!(p), lifetime: random_range(100.0, 500.0) });
        }

    }

}

// Implement the View trait to define the application view
fn view(app: &App, model: &Model) {
    // Get the drawing context
    let draw = app.draw();

    // Force the background to orange on the first frame
    if app.elapsed_frames() == 0 {
        // draw.background().color(WHITE);
        draw.background().color(Hsla::new(190.0, 1.0, 0.8, 0.20));

    }
    // draw.background().color(Hsla::new(190.0, 1.0, 0.8, 0.20));
    


    // for d in &model.drips {
    //     draw.ellipse()
    //         .x_y(d.pixels.origin.x + 2.0, p.origin.y + 1.0)
    //         .color(Hsla::new(200.0,1.0, 0.8, 0.10))
    //         .radius(p.radius);
    //     draw.ellipse()
    //         .xy(p.origin)
    //         .color(p.color)
    //         //.stroke_color(Hsla::new(190.0, 0.30, 0.80, 0.10))
    //         //.stroke_weight(2.0)
    //         .radius(p.radius);
    // }

    for d in &model.drips {
        for p in d.pixels.iter().clone() {
            draw.ellipse()
                .xy(p.origin)
                .color(p.color)
                //.stroke_color(Hsla::new(190.0, 0.30, 0.80, 0.10))
                //.stroke_weight(2.0)
                .radius(p.radius);
        }
    }

}

fn main() {
    // Set up the application
    nannou::app(model)
        .update(update)
        .run();
}
