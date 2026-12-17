use macroquad::prelude::*;

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 600.0;
const PADDLE_W: f32 = 16.0;
const PADDLE_H: f32 = 110.0;
const BALL_RADIUS: f32 = 10.0;
const WINNING_SCORE: u32 = 5;

struct Game {
    ball: Vec2,
    ball_velocity: Vec2,
    player_y: f32,
    cpu_y: f32,
    player_score: u32,
    cpu_score: u32,
    finished: bool,
}

impl Game {
    fn new() -> Self {
        Self {
            ball: vec2(WIDTH / 2.0, HEIGHT / 2.0),
            ball_velocity: vec2(360.0, 190.0),
            player_y: HEIGHT / 2.0 - PADDLE_H / 2.0,
            cpu_y: HEIGHT / 2.0 - PADDLE_H / 2.0,
            player_score: 0,
            cpu_score: 0,
            finished: false,
        }
    }

    fn reset_ball(&mut self, direction: f32) {
        self.ball = vec2(WIDTH / 2.0, HEIGHT / 2.0);
        self.ball_velocity = vec2(direction * 360.0, if rand::gen_range(0, 2) == 0 { -190.0 } else { 190.0 });
    }

    fn update(&mut self, dt: f32) {
        let paddle_speed = 470.0;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { self.player_y -= paddle_speed * dt; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { self.player_y += paddle_speed * dt; }
        self.player_y = self.player_y.clamp(20.0, HEIGHT - PADDLE_H - 20.0);

        // Keep the CPU beatable by limiting its paddle speed.
        let cpu_center = self.cpu_y + PADDLE_H / 2.0;
        self.cpu_y += (self.ball.y - cpu_center).clamp(-300.0 * dt, 300.0 * dt);
        self.cpu_y = self.cpu_y.clamp(20.0, HEIGHT - PADDLE_H - 20.0);

        self.ball += self.ball_velocity * dt;
        if self.ball.y - BALL_RADIUS <= 20.0 || self.ball.y + BALL_RADIUS >= HEIGHT - 20.0 {
            self.ball_velocity.y *= -1.0;
            self.ball.y = self.ball.y.clamp(20.0 + BALL_RADIUS, HEIGHT - 20.0 - BALL_RADIUS);
        }

        let player_x = 48.0;
        let cpu_x = WIDTH - 48.0 - PADDLE_W;
        if self.ball_velocity.x < 0.0
            && self.ball.x - BALL_RADIUS <= player_x + PADDLE_W
            && self.ball.x > player_x
            && (self.player_y - BALL_RADIUS..=self.player_y + PADDLE_H + BALL_RADIUS).contains(&self.ball.y)
        {
            self.ball.x = player_x + PADDLE_W + BALL_RADIUS;
            self.bounce(self.player_y, 1.0);
        } else if self.ball_velocity.x > 0.0
            && self.ball.x + BALL_RADIUS >= cpu_x
            && self.ball.x < cpu_x + PADDLE_W
            && (self.cpu_y - BALL_RADIUS..=self.cpu_y + PADDLE_H + BALL_RADIUS).contains(&self.ball.y)
        {
            self.ball.x = cpu_x - BALL_RADIUS;
            self.bounce(self.cpu_y, -1.0);
        }

        if self.ball.x < 0.0 {
            self.cpu_score += 1;
            self.reset_ball(1.0);
        } else if self.ball.x > WIDTH {
            self.player_score += 1;
            self.reset_ball(-1.0);
        }
        self.finished = self.player_score >= WINNING_SCORE || self.cpu_score >= WINNING_SCORE;
    }

    fn bounce(&mut self, paddle_y: f32, horizontal_direction: f32) {
        let offset = ((self.ball.y - (paddle_y + PADDLE_H / 2.0)) / (PADDLE_H / 2.0)).clamp(-1.0, 1.0);
        let speed = (self.ball_velocity.length() * 1.06).min(760.0);
        let angle = offset * 0.95;
        self.ball_velocity = vec2(horizontal_direction * speed * angle.cos(), speed * angle.sin());
    }

    fn draw(&self) {
        clear_background(Color::from_rgba(10, 17, 30, 255));
        draw_text("PING PONG", WIDTH / 2.0 - 72.0, 52.0, 28.0, LIGHTGRAY);
        draw_text(&self.player_score.to_string(), WIDTH / 2.0 - 80.0, 126.0, 64.0, WHITE);
        draw_text(&self.cpu_score.to_string(), WIDTH / 2.0 + 42.0, 126.0, 64.0, WHITE);

        for y in (20..HEIGHT as i32 - 20).step_by(28) {
            draw_rectangle(WIDTH / 2.0 - 2.0, y as f32, 4.0, 14.0, Color::from_rgba(90, 110, 135, 170));
        }
        draw_rectangle(0.0, 18.0, WIDTH, 3.0, Color::from_rgba(90, 110, 135, 170));
        draw_rectangle(0.0, HEIGHT - 21.0, WIDTH, 3.0, Color::from_rgba(90, 110, 135, 170));
        draw_rectangle(48.0, self.player_y, PADDLE_W, PADDLE_H, SKYBLUE);
        draw_rectangle(WIDTH - 48.0 - PADDLE_W, self.cpu_y, PADDLE_W, PADDLE_H, ORANGE);
        draw_circle(self.ball.x, self.ball.y, BALL_RADIUS, WHITE);

        draw_text("W / S or arrows to move", 28.0, HEIGHT - 35.0, 20.0, LIGHTGRAY);
        draw_text("First to five", WIDTH - 145.0, HEIGHT - 35.0, 20.0, LIGHTGRAY);
        if self.finished {
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::from_rgba(0, 0, 0, 170));
            let message = if self.player_score > self.cpu_score { "YOU WIN!" } else { "CPU WINS" };
            draw_text(message, WIDTH / 2.0 - 120.0, HEIGHT / 2.0, 56.0, WHITE);
            draw_text("Press Enter to play again  |  Esc to quit", WIDTH / 2.0 - 205.0, HEIGHT / 2.0 + 52.0, 24.0, LIGHTGRAY);
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Ping Pong".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    loop {
        if game.finished {
            if is_key_pressed(KeyCode::Enter) { game = Game::new(); }
        } else {
            game.update(get_frame_time().min(0.033));
        }
        game.draw();
        if is_key_pressed(KeyCode::Escape) { break; }
        next_frame().await;
    }
}
