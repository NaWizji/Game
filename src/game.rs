use macroquad::prelude::*;
use macroquad::math::Vec2;
use rand::Rng;

const SCREEN_W: f32 = 1280.0;
const SCREEN_H: f32 = 720.0;

const DEEP_SLATE: Color = Color { r: 0.0588, g: 0.0902, b: 0.1647, a: 1.0 };
const NEON_CYAN: Color = Color { r: 0.2196, g: 0.7412, b: 0.9725, a: 1.0 };
const NEON_MAGENTA: Color = Color { r: 0.9255, g: 0.2824, b: 0.6000, a: 1.0 };
const NEON_EMERALD: Color = Color { r: 0.2039, g: 0.8275, b: 0.6000, a: 1.0 };

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    MainMenu,
    Playing,
    Paused,
    GameOver,
    LevelUp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    Beetle,
    Bat,
    Brute,
}

#[derive(Clone, Copy)]
pub enum Upgrade {
    BladeDamage,
    AttackSpeed,
    DashCooldown,
    MaxHp,
    MoveSpeed,
    MagnetRange,
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub dash_duration: f32,
    pub dash_dir: Vec2,
    pub is_dashing: bool,
    pub invuln_timer: f32,
    pub attack_timer: f32,
    pub attack_cooldown: f32,
    pub blade_level: i32,
    pub blade_damage: f32,
    pub xp: i32,
    pub xp_to_next: i32,
    pub level: i32,
    pub magnet_range: f32,
    pub trail: Vec<Vec2>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            pos: vec2(SCREEN_W * 0.5, SCREEN_H * 0.5),
            vel: vec2(0.0, 0.0),
            radius: 12.0,
            hp: 100.0,
            max_hp: 100.0,
            speed: 300.0,
            dash_timer: 0.0,
            dash_cooldown: 1.5,
            dash_duration: 0.2,
            dash_dir: vec2(1.0, 0.0),
            is_dashing: false,
            invuln_timer: 0.0,
            attack_timer: 0.0,
            attack_cooldown: 0.5,
            blade_level: 1,
            blade_damage: 25.0,
            xp: 0,
            xp_to_next: 50,
            level: 1,
            magnet_range: 140.0,
            trail: Vec::new(),
        }
    }
}

pub struct Enemy {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub damage: f32,
    pub speed: f32,
    pub etype: EnemyType,
    pub alive: bool,
    pub hit_flash: f32,
    pub wander_angle: f32,
    pub wander_timer: f32,
}

impl Enemy {
    pub fn new(etype: EnemyType, pos: Vec2, wave: i32) -> Self {
        let wave_f = wave as f32;
        match etype {
            EnemyType::Beetle => Self {
                pos,
                vel: vec2(0.0, 0.0),
                radius: 14.0,
                hp: 40.0 + 8.0 * wave_f,
                max_hp: 40.0 + 8.0 * wave_f,
                damage: 12.0 + 2.0 * wave_f,
                speed: 90.0 + 5.0 * wave_f,
                etype,
                alive: true,
                hit_flash: 0.0,
                wander_angle: 0.0,
                wander_timer: 0.0,
            },
            EnemyType::Bat => Self {
                pos,
                vel: vec2(0.0, 0.0),
                radius: 10.0,
                hp: 18.0 + 4.0 * wave_f,
                max_hp: 18.0 + 4.0 * wave_f,
                damage: 8.0 + 1.0 * wave_f,
                speed: 160.0 + 8.0 * wave_f,
                etype,
                alive: true,
                hit_flash: 0.0,
                wander_angle: 0.0,
                wander_timer: 0.0,
            },
            EnemyType::Brute => Self {
                pos,
                vel: vec2(0.0, 0.0),
                radius: 20.0,
                hp: 120.0 + 20.0 * wave_f,
                max_hp: 120.0 + 20.0 * wave_f,
                damage: 20.0 + 4.0 * wave_f,
                speed: 55.0 + 3.0 * wave_f,
                etype,
                alive: true,
                hit_flash: 0.0,
                wander_angle: 0.0,
                wander_timer: 0.0,
            },
        }
    }

    pub fn color(&self) -> Color {
        match self.etype {
            EnemyType::Beetle => NEON_CYAN,
            EnemyType::Bat => NEON_MAGENTA,
            EnemyType::Brute => Color { r: 1.0, g: 0.2, b: 0.2, a: 1.0 },
        }
    }
}

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub size: f32,
}

pub struct XpOrb {
    pub pos: Vec2,
    pub vel: Vec2,
    pub value: i32,
    pub radius: f32,
    pub alive: bool,
    pub magnetized: bool,
    pub angle: f32,
}

pub struct DamageNumber {
    pub pos: Vec2,
    pub vel: Vec2,
    pub text: String,
    pub life: f32,
    pub color: Color,
}

pub struct Crystal {
    pub pos: Vec2,
    pub radius: f32,
    pub color: Color,
    pub angle: f32,
}

pub struct Game {
    pub state: GameState,
    pub wave: i32,
    pub wave_timer: f32,
    pub enemies_spawned: i32,
    pub enemies_to_spawn: i32,
    pub score: i32,
    pub high_score: i32,
    pub combo: i32,
    pub combo_timer: f32,
    pub combo_multiplier: f32,
    pub time: f32,
    pub shake: Vec2,
    pub shake_decay: f32,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub particles: Vec<Particle>,
    pub xp_orbs: Vec<XpOrb>,
    pub damage_numbers: Vec<DamageNumber>,
    pub crystals: Vec<Crystal>,
    pub volume: f32,
    pub screen_shake: bool,
    pub level_up_options: [Upgrade; 3],
}

impl Game {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let mut crystals = Vec::new();
        for _ in 0..24 {
            crystals.push(Crystal {
                pos: vec2(
                    rng.gen_range(80.0..SCREEN_W - 80.0),
                    rng.gen_range(80.0..SCREEN_H - 80.0),
                ),
                radius: rng.gen_range(6.0..14.0),
                color: if rng.gen_bool(0.5) { NEON_CYAN } else { NEON_MAGENTA },
                angle: rng.gen_range(0.0..std::f32::consts::TAU),
            });
        }

        Self {
            state: GameState::MainMenu,
            wave: 1,
            wave_timer: 0.0,
            enemies_spawned: 0,
            enemies_to_spawn: 0,
            score: 0,
            high_score: 0,
            combo: 0,
            combo_timer: 0.0,
            combo_multiplier: 1.0,
            time: 0.0,
            shake: vec2(0.0, 0.0),
            shake_decay: 0.0,
            player: Player::new(),
            enemies: Vec::new(),
            particles: Vec::new(),
            xp_orbs: Vec::new(),
            damage_numbers: Vec::new(),
            crystals,
            volume: 1.0,
            screen_shake: true,
            level_up_options: [Upgrade::BladeDamage, Upgrade::AttackSpeed, Upgrade::DashCooldown],
        }
    }

    pub fn reset(&mut self) {
        self.wave = 1;
        self.wave_timer = 0.0;
        self.enemies_spawned = 0;
        self.enemies_to_spawn = 0;
        self.score = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.combo_multiplier = 1.0;
        self.time = 0.0;
        self.player = Player::new();
        self.enemies.clear();
        self.particles.clear();
        self.xp_orbs.clear();
        self.damage_numbers.clear();
        self.state = GameState::Playing;
    }

    pub fn start_wave(&mut self) {
        self.enemies_to_spawn = (self.wave * 3 + 4) as i32;
        self.enemies_spawned = 0;
        self.wave_timer = 0.0;
    }

    pub fn add_xp(&mut self, amount: i32) {
        self.player.xp += amount;
        while self.player.xp >= self.player.xp_to_next {
            self.player.xp -= self.player.xp_to_next;
            self.player.level += 1;
            self.player.xp_to_next = (50.0 * (1.4f32.powi(self.player.level - 1))) as i32;
            self.state = GameState::LevelUp;
            self.pick_level_up_options();
        }
    }

    fn pick_level_up_options(&mut self) {
        let mut rng = rand::thread_rng();
        let all = [
            Upgrade::BladeDamage,
            Upgrade::AttackSpeed,
            Upgrade::DashCooldown,
            Upgrade::MaxHp,
            Upgrade::MoveSpeed,
            Upgrade::MagnetRange,
        ];
        for i in 0..3 {
            let idx = rng.gen_range(0..all.len());
            self.level_up_options[i] = all[idx];
        }
    }

    pub fn apply_upgrade(&mut self, choice: Upgrade) {
        match choice {
            Upgrade::BladeDamage => {
                self.player.blade_damage *= 1.3;
                self.player.blade_level += 1;
            }
            Upgrade::AttackSpeed => {
                self.player.attack_cooldown *= 0.85;
            }
            Upgrade::DashCooldown => {
                self.player.dash_cooldown *= 0.85;
            }
            Upgrade::MaxHp => {
                self.player.max_hp *= 1.25;
                self.player.hp = self.player.max_hp;
            }
            Upgrade::MoveSpeed => {
                self.player.speed *= 1.15;
            }
            Upgrade::MagnetRange => {
                self.player.magnet_range *= 1.25;
            }
        }
        self.state = GameState::Playing;
        self.start_wave();
    }

    pub fn spawn_enemy(&mut self) {
        let mut rng = rand::thread_rng();
        let etype = match rng.gen_range(0..3) {
            0 => EnemyType::Beetle,
            1 => EnemyType::Bat,
            _ => EnemyType::Brute,
        };
        // spawn outside screen, random edge
        let pos = if rng.gen_bool(0.5) {
            vec2(
                rng.gen_range(0.0..SCREEN_W),
                if rng.gen_bool(0.5) { -60.0 } else { SCREEN_H + 60.0 },
            )
        } else {
            vec2(
                if rng.gen_bool(0.5) { -60.0 } else { SCREEN_W + 60.0 },
                rng.gen_range(0.0..SCREEN_H),
            )
        };
        self.enemies.push(Enemy::new(etype, pos, self.wave));
        self.enemies_spawned += 1;
    }

    pub fn update(&mut self) {
        let dt = get_frame_time();
        self.time += dt;

        // screen shake decay
        if self.shake.length() > 0.01 {
            self.shake = self.shake.lerp(vec2(0.0, 0.0), dt * 8.0);
        } else {
            self.shake = vec2(0.0, 0.0);
        }

        match self.state {
            GameState::Playing => self.update_playing(dt),
            GameState::LevelUp => {}
            GameState::Paused => {}
            GameState::MainMenu => {}
            GameState::GameOver => {}
        }

        // update entities regardless of pause? Keep particles alive always.
        self.update_particles(dt);
        self.update_xp_orbs(dt);
        self.update_damage_numbers(dt);
    }

    fn update_playing(&mut self, dt: f32) {
        // player input
        let mut move_dir = vec2(0.0, 0.0);
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            move_dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            move_dir.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            move_dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_dir.x += 1.0;
        }
        if move_dir.length() > 0.0 {
            move_dir = move_dir.normalize();
        }

        // dash
        if self.player.dash_timer > 0.0 {
            self.player.dash_timer -= dt;
            if self.player.dash_timer <= 0.0 {
                self.player.is_dashing = false;
            }
        }
        if self.player.dash_cooldown > 0.0 {
            self.player.dash_cooldown -= dt;
        }

        let dash_requested = is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift)
            || is_mouse_button_pressed(MouseButton::Right);
        if dash_requested && !self.player.is_dashing && self.player.dash_cooldown <= 0.0 {
            let dir = if move_dir.length_sqr() > 0.0 {
                move_dir
            } else {
                self.player.dash_dir
            };
            self.player.dash_dir = dir;
            self.player.is_dashing = true;
            self.player.dash_timer = self.player.dash_duration;
            self.player.dash_cooldown = self.player.dash_cooldown.max(0.8);
            self.add_shake(4.0);
        }

        let move_speed = if self.player.is_dashing {
            self.player.speed * 2.2
        } else {
            self.player.speed
        };

        self.player.vel = move_dir * move_speed;
        if self.player.vel.length_sqr() > 0.0 {
            self.player.dash_dir = self.player.vel.normalize();
        }

        // trail
        if self.time % 0.05 < dt {
            self.player.trail.push(self.player.pos);
            if self.player.trail.len() > 12 {
                self.player.trail.remove(0);
            }
        }

        self.player.pos += self.player.vel * dt;

        // clamp to screen
        self.player.pos.x = self.player.pos.x.clamp(self.player.radius, SCREEN_W - self.player.radius);
        self.player.pos.y = self.player.pos.y.clamp(self.player.radius, SCREEN_H - self.player.radius);

        // attack
        if self.player.attack_timer > 0.0 {
            self.player.attack_timer -= dt;
        }
        let attack_requested = is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Space);
        if attack_requested && self.player.attack_timer <= 0.0 {
            self.do_attack();
            self.player.attack_timer = self.player.attack_cooldown;
        }

        // invulnerability
        if self.player.invuln_timer > 0.0 {
            self.player.invuln_timer -= dt;
        }

        // wave spawning
        if self.enemies_spawned < self.enemies_to_spawn {
            self.wave_timer += dt;
            let spawn_rate = (0.4 / (1.0 + self.wave as f32 * 0.1)).clamp(0.05, 0.4);
            if self.wave_timer >= spawn_rate {
                self.wave_timer = 0.0;
                self.spawn_enemy();
            }
        }

        // enemies
        let player_pos = self.player.pos;
        for enemy in self.enemies.iter_mut() {
            if !enemy.alive {
                continue;
            }
            if enemy.hit_flash > 0.0 {
                enemy.hit_flash -= dt;
            }

            let to_player = player_pos - enemy.pos;
            let dist = to_player.length();

            match enemy.etype {
                EnemyType::Beetle => {
                    if dist > 0.0 {
                        enemy.vel = to_player.normalize() * enemy.speed;
                    }
                }
                EnemyType::Bat => {
                    enemy.wander_timer += dt;
                    if enemy.wander_timer > 0.5 {
                        enemy.wander_timer = 0.0;
                        enemy.wander_angle = rand::thread_rng().gen_range(0.0..std::f32::consts::TAU);
                    }
                    let wander = Vec2::from_angle(enemy.wander_angle) * 40.0;
                    let desired = (to_player.normalize_or_zero() * enemy.speed) + wander;
                    enemy.vel = enemy.vel.lerp(desired, dt * 4.0);
                }
                EnemyType::Brute => {
                    if dist > 40.0 {
                        enemy.vel = to_player.normalize() * enemy.speed;
                    } else {
                        enemy.vel = vec2(0.0, 0.0);
                    }
                }
            }
            enemy.pos += enemy.vel * dt;

            // contact damage
            if dist < self.player.radius + enemy.radius && self.player.invuln_timer <= 0.0 && !self.player.is_dashing {
                self.player.hp -= enemy.damage * dt * 2.0;
                self.player.invuln_timer = 0.4;
                self.add_shake(6.0);
                self.spawn_hit_particles(enemy.pos, enemy.color(), 4);
                if self.player.hp <= 0.0 {
                    self.player.hp = 0.0;
                    self.game_over();
                }
            }
        }

        // remove dead enemies and drop xp
        self.enemies.retain(|e| e.alive || e.hp > 0.0);
        // Actually we mark dead below in attack; here we drop xp for enemies that died this frame.
        // We'll handle drops in do_attack / contact death instead.

        // check wave clear
        let alive_count = self.enemies.iter().filter(|e| e.alive).count();
        if self.enemies_spawned >= self.enemies_to_spawn && alive_count == 0 {
            self.state = GameState::LevelUp;
            self.pick_level_up_options();
        }
    }

    fn do_attack(&mut self) {
        let mut rng = rand::thread_rng();
        let (mx, my) = mouse_position();
        let aim = vec2(mx, my) - self.player.pos;
        let aim = if aim.length_sqr() > 0.0 { aim.normalize() } else { vec2(1.0, 0.0) };
        let range = 90.0 + (self.player.blade_level as f32) * 10.0;
        let angle = aim.angle();

        self.add_shake(3.0);

        // slash visual handled in draw via attack timer? We'll just mark attack happened.
        // Damage enemies in cone
        let half_angle = 0.7; // ~40 degrees
        for enemy in self.enemies.iter_mut() {
            if !enemy.alive {
                continue;
            }
            let to_enemy = enemy.pos - self.player.pos;
            let dist = to_enemy.length();
            if dist > range {
                continue;
            }
            let to_angle = to_enemy.angle();
            let mut diff = to_angle - angle;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            if diff.abs() > half_angle {
                continue;
            }

            enemy.hp -= self.player.blade_damage;
            enemy.hit_flash = 0.2;
            let knockback = to_enemy.normalize_or_zero() * 120.0;
            enemy.vel += knockback;
            self.spawn_hit_particles(enemy.pos, enemy.color(), 6);

            if enemy.hp <= 0.0 {
                enemy.alive = false;
                self.on_enemy_death(enemy);
            }
        }

        // combo
        self.combo_timer = 1.0;
        if self.combo > 0 {
            self.combo += 1;
        } else {
            self.combo = 1;
        }
        self.combo_multiplier = 1.0 + (self.combo as f32 * 0.1).min(2.0);
    }

    fn on_enemy_death(&mut self, enemy: &Enemy) {
        let mut rng = rand::thread_rng();
        let base = match enemy.etype {
            EnemyType::Beetle => 20,
            EnemyType::Bat => 15,
            EnemyType::Brute => 40,
        };
        let points = (base as f32 * self.combo_multiplier) as i32;
        self.score += points;
        if self.score > self.high_score {
            self.high_score = self.score;
        }

        // particles
        self.spawn_hit_particles(enemy.pos, enemy.color(), 14);

        // xp orb
        self.xp_orbs.push(XpOrb {
            pos: enemy.pos,
            vel: vec2(0.0, 0.0),
            value: 5 + self.wave,
            radius: 6.0,
            alive: true,
            magnetized: false,
            angle: rng.gen_range(0.0..std::f32::consts::TAU),
        });

        // damage number
        self.damage_numbers.push(DamageNumber {
            pos: enemy.pos,
            vel: vec2(rng.gen_range(-20.0..20.0), -60.0),
            text: format!("+{}", points),
            life: 1.0,
            color: NEON_EMERALD,
        });
    }

    fn spawn_hit_particles(&mut self, pos: Vec2, color: Color, count: i32) {
        let mut rng = rand::thread_rng();
        for _ in 0..count {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let speed = rng.gen_range(40.0..180.0);
            self.particles.push(Particle {
                pos,
                vel: Vec2::from_angle(angle) * speed,
                life: 1.0,
                max_life: 1.0,
                color,
                size: rng.gen_range(2.0..5.0),
            });
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in self.particles.iter_mut() {
            p.pos += p.vel * dt;
            p.vel *= 0.92;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn update_xp_orbs(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let magnet = self.player.magnet_range;
        for orb in self.xp_orbs.iter_mut() {
            if !orb.alive {
                continue;
            }
            let to_player = player_pos - orb.pos;
            let dist = to_player.length();
            if dist < magnet {
                orb.magnetized = true;
            }
            if orb.magnetized {
                let dir = if dist > 0.0 { to_player.normalize() } else { vec2(0.0, 0.0) };
                orb.vel = dir * 320.0;
                if dist < 14.0 {
                    orb.alive = false;
                    self.add_xp(orb.value);
                }
            } else {
                // float
                orb.angle += dt * 2.0;
                orb.pos.y += (orb.angle.sin() * 0.5);
            }
            orb.pos += orb.vel * dt;
        }
        self.xp_orbs.retain(|o| o.alive);
    }

    fn update_damage_numbers(&mut self, dt: f32) {
        for d in self.damage_numbers.iter_mut() {
            d.pos += d.vel * dt;
            d.life -= dt;
        }
        self.damage_numbers.retain(|d| d.life > 0.0);
    }

    fn add_shake(&mut self, amount: f32) {
        if !self.screen_shake {
            return;
        }
        let mut rng = rand::thread_rng();
        self.shake += vec2(
            rng.gen_range(-amount..amount),
            rng.gen_range(-amount..amount),
        );
    }

    pub fn game_over(&mut self) {
        self.state = GameState::GameOver;
    }

    pub fn draw(&self, i18n: &crate::i18n::I18n) {
        let shake = self.shake;

        // background grid
        draw_grid(shake);

        // crystals
        let t = self.time;
        for c in &self.crystals {
            let pulse = (t * 2.0 + c.angle).sin() * 0.3 + 0.7;
            let r = c.radius * pulse;
            draw_circle(c.pos.x + shake.x, c.pos.y + shake.y, r, c.color);
            draw_circle_lines(c.pos.x + shake.x, c.pos.y + shake.y, r + 2.0, 1.0, Color { r: 1.0, g: 1.0, b: 1.0, a: 0.2 });
        }

        // xp orbs
        for orb in &self.xp_orbs {
            if !orb.alive {
                continue;
            }
            draw_circle(orb.pos.x + shake.x, orb.pos.y + shake.y, orb.radius, NEON_EMERALD);
            draw_circle_lines(orb.pos.x + shake.x, orb.pos.y + shake.y, orb.radius + 1.0, 1.0, WHITE);
        }

        // player trail
        for (i, p) in self.player.trail.iter().enumerate() {
            let alpha = (i as f32 / self.player.trail.len() as f32) * 0.5;
            draw_circle(p.x + shake.x, p.y + shake.y, self.player.radius * 0.6, Color { r: 0.2, g: 0.7, b: 1.0, a: alpha });
        }

        // player
        if self.player.invuln_timer > 0.0 && (self.time * 10.0) as i32 % 2 == 0 {
            // blink
        } else {
            draw_circle(self.player.pos.x + shake.x, self.player.pos.y + shake.y, self.player.radius, NEON_CYAN);
            draw_circle_lines(self.player.pos.x + shake.x, self.player.pos.y + shake.y, self.player.radius + 1.0, 1.0, WHITE);
        }

        // aim blade line
        let (mx, my) = mouse_position();
        let aim = vec2(mx, my) - self.player.pos;
        let aim = if aim.length_sqr() > 0.0 { aim.normalize() } else { vec2(1.0, 0.0) };
        let blade_tip = self.player.pos + aim * (self.player.radius + 18.0);
        draw_line(
            self.player.pos.x + shake.x,
            self.player.pos.y + shake.y,
            blade_tip.x + shake.x,
            blade_tip.y + shake.y,
            3.0,
            NEON_MAGENTA,
        );

        // slash arc when attacking
        if self.player.attack_timer > 0.0 && self.player.attack_timer > self.player.attack_cooldown - 0.15 {
            let angle = aim.angle();
            let half = 0.7;
            let steps = 12;
            let range = 90.0 + (self.player.blade_level as f32) * 10.0;
            for i in 0..steps {
                let t = i as f32 / (steps - 1) as f32;
                let a1 = angle - half + half * t * 2.0;
                let a2 = angle - half + half * (t + 1.0 / (steps - 1) as f32) * 2.0;
                if t > 0.95 { break; }
                let p1 = self.player.pos + Vec2::from_angle(a1) * range;
                let p2 = self.player.pos + Vec2::from_angle(a2) * range;
                draw_line(p1.x + shake.x, p1.y + shake.y, p2.x + shake.x, p2.y + shake.y, 4.0, NEON_MAGENTA);
            }
        }

        // dash afterimage
        if self.player.is_dashing {
            draw_circle(self.player.pos.x + shake.x, self.player.pos.y + shake.y, self.player.radius * 1.3, Color { r: 0.2, g: 0.7, b: 1.0, a: 0.35 });
        }

        // enemies
        for e in &self.enemies {
            if !e.alive {
                continue;
            }
            let col = if e.hit_flash > 0.0 { WHITE } else { e.color() };
            draw_circle(e.pos.x + shake.x, e.pos.y + shake.y, e.radius, col);
            draw_circle_lines(e.pos.x + shake.x, e.pos.y + shake.y, e.radius + 1.0, 1.0, Color { r: 0.0, g: 0.0, b: 0.0, a: 0.4 });

            // enemy hp bar
            if e.hp < e.max_hp {
                let pct = e.hp / e.max_hp;
                draw_rectangle(
                    e.pos.x + shake.x - e.radius,
                    e.pos.y + shake.y - e.radius - 6.0,
                    e.radius * 2.0 * pct,
                    4.0,
                    Color { r: 1.0, g: 0.1, b: 0.1, a: 0.9 },
                );
            }
        }

        // particles
        for p in &self.particles {
            draw_rectangle(
                p.pos.x + shake.x,
                p.pos.y + shake.y,
                p.size,
                p.size,
                Color { r: p.color.r, g: p.color.g, b: p.color.b, a: p.life.clamp(0.0, 1.0) },
            );
        }

        // damage numbers
        for d in &self.damage_numbers {
            let alpha = d.life.clamp(0.0, 1.0);
            draw_text_ex(
                &d.text,
                d.pos.x + shake.x,
                d.pos.y + shake.y,
                TextParams {
                    font_size: 20,
                    color: Color { r: d.color.r, g: d.color.g, b: d.color.b, a: alpha },
                    ..Default::default()
                },
            );
        }

        // HUD
        self.draw_hud(i18n);
    }

    fn draw_hud(&self, i18n: &crate::i18n::I18n) {
        let pad = 16.0;
        let y = pad;

        // wave
        draw_text_ex(
            &format!("{} {}", i18n.t("wave"), self.wave),
            pad,
            y,
            TextParams { font_size: 24, color: NEON_CYAN, ..Default::default() },
        );

        // score
        draw_text_ex(
            &format!("{}: {}", i18n.t("score"), self.score),
            SCREEN_W - 220.0,
            y,
            TextParams { font_size: 24, color: WHITE, ..Default::default() },
        );
        draw_text_ex(
            &format!("{}: {}", i18n.t("high_score"), self.high_score),
            SCREEN_W - 220.0,
            y + 26.0,
            TextParams { font_size: 18, color: NEON_MAGENTA, ..Default::default() },
        );

        // hp bar
        let hp_w = 160.0;
        let hp_h = 10.0;
        let hp_pct = self.player.hp / self.player.max_hp;
        draw_rectangle(pad, SCREEN_H - pad - hp_h - 60.0, hp_w, hp_h, Color { r: 0.2, g: 0.2, b: 0.2, a: 0.7 });
        draw_rectangle(pad, SCREEN_H - pad - hp_h - 60.0, hp_w * hp_pct, hp_h, NEON_MAGENTA);
        draw_rectangle_lines(pad, SCREEN_H - pad - hp_h - 60.0, hp_w, hp_h, 1.0, WHITE);
        draw_text_ex(
            &format!("{} {:.0}/{}", i18n.t("hp"), self.player.hp, self.player.max_hp),
            pad,
            SCREEN_H - pad - hp_h - 72.0,
            TextParams { font_size: 16, color: WHITE, ..Default::default() },
        );

        // dash bar
        let dash_w = 120.0;
        let dash_h = 8.0;
        let dash_pct = if self.player.is_dashing {
            1.0 - (self.player.dash_timer / self.player.dash_duration)
        } else {
            (self.player.dash_cooldown.max(0.0) / self.player.dash_cooldown.max(0.1)).clamp(0.0, 1.0)
        };
        let dash_color = if self.player.is_dashing { NEON_CYAN } else { NEON_EMERALD };
        draw_rectangle(pad, SCREEN_H - pad - dash_h - 20.0, dash_w, dash_h, Color { r: 0.2, g: 0.2, b: 0.2, a: 0.7 });
        draw_rectangle(pad, SCREEN_H - pad - dash_h - 20.0, dash_w * dash_pct, dash_h, dash_color);
        draw_rectangle_lines(pad, SCREEN_H - pad - dash_h - 20.0, dash_w, dash_h, 1.0, WHITE);
        draw_text_ex(
            i18n.t("dash"),
            pad,
            SCREEN_H - pad - dash_h - 32.0,
            TextParams { font_size: 16, color: WHITE, ..Default::default() },
        );

        // multiplier
        if self.combo > 1 {
            draw_text_ex(
                &format!("{}x COMBO", self.combo),
                SCREEN_W / 2.0 - 60.0,
                pad,
                TextParams { font_size: 28, color: NEON_EMERALD, ..Default::default() },
            );
        }

        // level
        draw_text_ex(
            &format!("{} {}", i18n.t("blade"), self.player.blade_level),
            pad,
            SCREEN_H - pad - 60.0,
            TextParams { font_size: 18, color: NEON_CYAN, ..Default::default() },
        );

        // xp bar
        let xp_pct = self.player.xp as f32 / self.player.xp_to_next as f32;
        draw_rectangle(pad, SCREEN_H - pad - 8.0, 120.0, 6.0, Color { r: 0.2, g: 0.2, b: 0.2, a: 0.7 });
        draw_rectangle(pad, SCREEN_H - pad - 8.0, 120.0 * xp_pct, 6.0, NEON_EMERALD);
    }
}

fn draw_grid(shake: Vec2) {
    let t = get_time();
    let size = 40.0;
    let color = Color { r: 0.12, g: 0.16, b: 0.24, a: 1.0 };
    let offset_x = (t * 10.0) % size;
    let offset_y = (t * 10.0) % size;

    let mut x = -size + offset_x + shake.x;
    while x < SCREEN_W {
        draw_line(x, 0.0 + shake.y, x, SCREEN_H + shake.y, 1.0, color);
        x += size;
    }
    let mut y = -size + offset_y + shake.y;
    while y < SCREEN_H {
        draw_line(0.0 + shake.x, y, SCREEN_W + shake.x, y, 1.0, color);
        y += size;
    }
}
