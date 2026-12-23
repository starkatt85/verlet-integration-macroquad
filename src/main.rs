use macroquad::color;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const ACOLOR: Color = Color::from_rgba(0x88, 0xFF, 0x77, 0xBB);
const BCOLOR: Color = Color::from_rgba(0x11, 0x11, 0x11, 0xFF);
const FCOLOR: Color = Color::from_rgba(245, 245, 245, 255);
const PARTICLE_RADIUS: i32 = 10;
const PARTICLE_COUNT: i32 = 0;
const GRAVITY: Vec2 = vec2(0.0, 981.0);

fn generate_spawn(x_limit: f32, y_limit: f32) -> Vec2 {
    vec2(gen_range(20.0, x_limit + 20.0), gen_range(20.0, y_limit + 20.0))
}

fn generate_color() -> Color {
    color::hsl_to_rgb(gen_range(0.0, 1.0), 0.7, 0.7)
}

struct VerletObject {
    current_position: Vec2,
    old_position: Vec2,
    acceleration: Vec2,
    radius: f32,
    color: Color,
}

impl VerletObject {
    fn new(spawn_point: Vec2, gn_radius: f32, gn_color: Color) -> Self {
        Self {
            current_position: spawn_point,
            old_position: spawn_point,
            acceleration: Vec2::new(0.0, 0.0),
            radius: gn_radius,
            color: gn_color,
        }
    }

    fn update_position(&mut self, dt: f32) {
        let velocity: Vec2 = self.current_position - self.old_position;
        self.old_position = self.current_position;
        self.current_position += velocity + (self.acceleration * dt * dt);
        self.acceleration = Vec2::new(0.0, 0.0);
    }

    // fn accelerate(&mut self, acceleration: Vec2) {
    //     self.acceleration += acceleration;
    // }

    fn draw(&self) {
        draw_circle(self.current_position.x, self.current_position.y, self.radius, self.color);
    }

    fn apply_gravity(&mut self) {
        self.acceleration += GRAVITY;
    }

    fn apply_window_constraints(&mut self) {
        let position: Vec2 = self.current_position;

        if (position.x - self.radius) < 0.0 {
            self.current_position.x = self.radius;
        } else if (position.x + self.radius) > screen_width() {
            self.current_position.x = screen_width() - (self.radius);
        }

        if (position.y - self.radius) < 0.0 {
            self.current_position.y = self.radius;
        } else if (position.y + self.radius) > screen_height() {
            self.current_position.y = screen_height() - (self.radius);
        }
    }
}

fn solve_collisions(object_array: &mut Vec<VerletObject>) {
    let object_count = object_array.len();
    for i in 0..object_count {
        for j in (i + 1)..object_count {
            let collision_axis = object_array[j].current_position - object_array[i].current_position;
            let dist = collision_axis.length();
            let min_dist = object_array[i].radius + object_array[j].radius;
            if dist < min_dist && dist > 0.0 {
                let n = collision_axis / dist; // Faster than .normalize() since you already have dist
                let delta = 0.5 * (min_dist - dist);
                object_array[i].current_position -= n * delta;
                object_array[j].current_position += n * delta;
            }
        }
    }
}

fn spawn_particles(particle_array: &mut Vec<VerletObject>) {
    let mut spawn_point = generate_spawn(screen_width() - 40.0, screen_height() - 40.0);
    let mut obj = VerletObject::new(spawn_point, gen_range(5.0, 15.0), generate_color());
    let mut overlap = true;
    while overlap {
        spawn_point = generate_spawn(screen_width() - 40.0, screen_height() - 40.0);
        overlap = false;
        for other_obj in particle_array.iter() {
            let dist = spawn_point.distance(other_obj.current_position);
            if dist < (obj.radius + other_obj.radius) {
                overlap = true;
                break;
            }
        }
    }
    obj.acceleration = Vec2::new(0.0, 0.0);
    // obj.radius = gen_range(5.0, 15.0);
    obj.current_position = spawn_point;
    obj.old_position = spawn_point;
    // obj.color = generate_color();
    particle_array.push(obj);
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Verlet Integration".to_owned(),
        window_width: 1600,
        window_height: 900,
        ..Default::default()
    }
}

fn update(verlet_objects: &mut Vec<VerletObject>, dt: f32) {
    for obj in verlet_objects.iter_mut() {
        obj.apply_gravity();
        obj.update_position(dt);
        obj.apply_window_constraints();
    }
    solve_collisions(verlet_objects);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut verlet_objects: Vec<VerletObject> = Vec::new();

    let mut index = 0;
    while index < PARTICLE_COUNT {
        let mut spawn_point: Vec2 = generate_spawn(screen_width() - 40.0, screen_height() - 40.0);
        let mut obj = VerletObject::new(spawn_point, gen_range(5.0, 15.0), generate_color());
        let mut overlap: bool = true;
        while overlap {
            spawn_point = generate_spawn(screen_width() - 40.0, screen_height() - 40.0);
            overlap = false;
            for other_obj in verlet_objects.iter() {
                let dist = spawn_point.distance(other_obj.current_position);
                if dist < (obj.radius + other_obj.radius) {
                    overlap = true;
                    break;
                }
            }
        }
        obj.acceleration = Vec2::new(0.0, 0.0);
        // obj.radius = gen_range(5.0, 15.0);
        obj.current_position = spawn_point;
        obj.old_position = spawn_point;
        // obj.color = generate_color();
        verlet_objects.push(obj);
        index += 1;
    }

    loop {
        if is_key_pressed(KeyCode::Space) {
            spawn_particles(&mut verlet_objects);
        }

        clear_background(BCOLOR);

        let substeps = 10;
        let sub_dt = get_frame_time() / substeps as f32;
        for _ in 0..substeps {
            update(&mut verlet_objects, sub_dt);
        }

        draw_text(&format!("FPS: {}", get_fps()), 10.0, 25.0, 20.0, ACOLOR);
        draw_text(
            &format!("Particles: {}", verlet_objects.len()),
            10.0,
            45.0,
            20.0,
            ACOLOR,
        );

        for obj in &verlet_objects {
            obj.draw();
        }

        if get_fps() > 60 {
            spawn_particles(&mut verlet_objects);
        }

        next_frame().await;
    }
}