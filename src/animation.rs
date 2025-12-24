//! Animation system for game juice effects
//!
//! Provides tweening, easing, and various visual effects like
//! pulsing, shaking, and flashing.

#![allow(dead_code)] // Many utilities are provided for future use

use bevy::prelude::*;

// =============================================================================
// Easing Functions
// =============================================================================

/// Easing function types for animations
#[derive(Clone, Copy, Debug, Default)]
pub enum Easing {
    #[default]
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseOutBack,
    EaseOutElastic,
    EaseOutBounce,
}

impl Easing {
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::EaseOutBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            Easing::EaseOutElastic => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    let c4 = (2.0 * std::f32::consts::PI) / 3.0;
                    2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
                }
            }
            Easing::EaseOutBounce => {
                let n1 = 7.5625;
                let d1 = 2.75;
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t = t - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    let t = t - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / d1;
                    n1 * t * t + 0.984375
                }
            }
        }
    }
}

// =============================================================================
// Tween Components
// =============================================================================

/// Tween a floating point value from start to end
#[derive(Component)]
pub struct TweenFloat {
    pub start: f32,
    pub end: f32,
    pub current: f32,
    pub timer: Timer,
    pub easing: Easing,
    pub on_complete: TweenComplete,
}

impl TweenFloat {
    pub fn new(start: f32, end: f32, duration: f32, easing: Easing) -> Self {
        Self {
            start,
            end,
            current: start,
            timer: Timer::from_seconds(duration, TimerMode::Once),
            easing,
            on_complete: TweenComplete::Remove,
        }
    }

    pub fn with_on_complete(mut self, on_complete: TweenComplete) -> Self {
        self.on_complete = on_complete;
        self
    }
}

/// Tween a color value
#[derive(Component)]
pub struct TweenColor {
    pub start: Color,
    pub end: Color,
    pub current: Color,
    pub timer: Timer,
    pub easing: Easing,
    pub on_complete: TweenComplete,
}

impl TweenColor {
    pub fn new(start: Color, end: Color, duration: f32, easing: Easing) -> Self {
        Self {
            start,
            end,
            current: start,
            timer: Timer::from_seconds(duration, TimerMode::Once),
            easing,
            on_complete: TweenComplete::Remove,
        }
    }
}

/// What to do when a tween completes
#[derive(Clone, Copy, Debug, Default)]
pub enum TweenComplete {
    #[default]
    Remove,
    Hold,
    Loop,
    PingPong,
}

// =============================================================================
// Effect Components
// =============================================================================

/// Makes an element pulse (scale up and down)
#[derive(Component)]
pub struct PulseEffect {
    pub base_scale: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub elapsed: f32,
}

impl PulseEffect {
    pub fn new(base_scale: f32, amplitude: f32, frequency: f32) -> Self {
        Self {
            base_scale,
            amplitude,
            frequency,
            elapsed: 0.0,
        }
    }

    pub fn current_scale(&self) -> f32 {
        self.base_scale + self.amplitude * (self.elapsed * self.frequency * std::f32::consts::TAU).sin()
    }
}

/// Makes an element shake
#[derive(Component)]
pub struct ShakeEffect {
    pub intensity: f32,
    pub decay: f32,
    pub elapsed: f32,
    pub duration: f32,
    pub original_position: Vec2,
}

impl ShakeEffect {
    pub fn new(intensity: f32, duration: f32, original_position: Vec2) -> Self {
        Self {
            intensity,
            decay: 1.0 / duration,
            elapsed: 0.0,
            duration,
            original_position,
        }
    }

    pub fn current_offset(&self) -> Vec2 {
        let remaining = 1.0 - (self.elapsed * self.decay).min(1.0);
        let shake = self.intensity * remaining;
        let seed = self.elapsed * 50.0;
        Vec2::new(
            shake * (seed * 13.37).sin(),
            shake * (seed * 17.31).cos(),
        )
    }

    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }
}

/// Flash effect - quick color pulse
#[derive(Component)]
pub struct FlashEffect {
    pub flash_color: Color,
    pub original_color: Color,
    pub timer: Timer,
    pub flash_in: bool, // true = fading to flash color, false = fading back
}

impl FlashEffect {
    pub fn new(flash_color: Color, original_color: Color, duration: f32) -> Self {
        Self {
            flash_color,
            original_color,
            timer: Timer::from_seconds(duration / 2.0, TimerMode::Once),
            flash_in: true,
        }
    }

    pub fn current_color(&self) -> Color {
        let progress = self.timer.fraction();
        let t = if self.flash_in { progress } else { 1.0 - progress };
        lerp_color(self.original_color, self.flash_color, t)
    }
}

/// Glow effect for highlighting
#[derive(Component)]
pub struct GlowEffect {
    pub color: Color,
    pub intensity: f32,
    pub timer: Timer,
    pub fade_out: bool,
}

impl GlowEffect {
    pub fn new(color: Color, intensity: f32, duration: f32) -> Self {
        Self {
            color,
            intensity,
            timer: Timer::from_seconds(duration, TimerMode::Once),
            fade_out: true,
        }
    }

    pub fn current_intensity(&self) -> f32 {
        if self.fade_out {
            self.intensity * (1.0 - self.timer.fraction())
        } else {
            self.intensity
        }
    }
}

// =============================================================================
// Animated Value Components (for smooth number display)
// =============================================================================

/// Animated integer value that smoothly transitions between values
#[derive(Component)]
pub struct AnimatedValue {
    pub current: f32,
    pub target: u32,
    pub speed: f32, // units per second
}

impl AnimatedValue {
    pub fn new(initial: u32, speed: f32) -> Self {
        Self {
            current: initial as f32,
            target: initial,
            speed,
        }
    }

    pub fn set_target(&mut self, target: u32) {
        self.target = target;
    }

    pub fn display_value(&self) -> u32 {
        self.current.round() as u32
    }
}

// =============================================================================
// UI-specific Animation Components
// =============================================================================

/// Tracks the countdown timer's visual state
#[derive(Component)]
pub struct CountdownAnimation {
    pub last_second: i32,
    pub pulse_timer: Timer,
}

impl Default for CountdownAnimation {
    fn default() -> Self {
        Self {
            last_second: -1,
            pulse_timer: Timer::from_seconds(0.15, TimerMode::Once),
        }
    }
}

/// Marker for elements that should shake on results
#[derive(Component)]
pub struct ShakeOnLoss;

/// Tracks which square is currently "losing" for danger indication
#[derive(Resource, Default)]
pub struct DangerState {
    pub losing_square: Option<u8>,
    pub pulse_timer: f32,
}

// =============================================================================
// Helper Functions
// =============================================================================

/// Linear interpolation between two colors
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let a = a.to_linear();
    let b = b.to_linear();
    let t = t.clamp(0.0, 1.0);
    Color::linear_rgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    )
}

/// Get timer urgency color based on remaining time
pub fn get_timer_color(remaining_secs: f32) -> Color {
    if remaining_secs > 1.5 {
        Color::WHITE
    } else if remaining_secs > 0.75 {
        // Transition from white to yellow
        let t = (1.5 - remaining_secs) / 0.75;
        lerp_color(Color::WHITE, Color::srgb(1.0, 0.9, 0.2), t)
    } else if remaining_secs > 0.0 {
        // Transition from yellow to red
        let t = (0.75 - remaining_secs) / 0.75;
        lerp_color(Color::srgb(1.0, 0.9, 0.2), Color::srgb(1.0, 0.3, 0.2), t)
    } else {
        Color::srgb(1.0, 0.3, 0.2)
    }
}

/// Get timer pulse scale based on remaining time
pub fn get_timer_pulse_scale(remaining_secs: f32, elapsed_in_pulse: f32) -> f32 {
    let base_scale = 1.0;
    
    if remaining_secs > 1.5 {
        base_scale
    } else if remaining_secs > 0.5 {
        // Gentle pulse
        let pulse = (elapsed_in_pulse * 8.0).sin().abs() * 0.1;
        base_scale + pulse
    } else {
        // Aggressive pulse
        let pulse = (elapsed_in_pulse * 16.0).sin().abs() * 0.2;
        base_scale + pulse
    }
}

// =============================================================================
// Plugin & Systems
// =============================================================================

pub fn plugin(app: &mut App) {
    app.init_resource::<DangerState>()
        .add_systems(
            Update,
            (
                update_tween_floats,
                update_tween_colors,
                update_pulse_effects,
                update_shake_effects,
                update_flash_effects,
                update_glow_effects,
                update_animated_values,
            ),
        );
}

fn update_tween_floats(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut TweenFloat)>,
) {
    for (entity, mut tween) in query.iter_mut() {
        tween.timer.tick(time.delta());
        let t = tween.easing.apply(tween.timer.fraction());
        tween.current = tween.start + (tween.end - tween.start) * t;

        if tween.timer.just_finished() {
            match tween.on_complete {
                TweenComplete::Remove => {
                    commands.entity(entity).remove::<TweenFloat>();
                }
                TweenComplete::Hold => {}
                TweenComplete::Loop => {
                    tween.timer.reset();
                }
                TweenComplete::PingPong => {
                    let temp = tween.start;
                    tween.start = tween.end;
                    tween.end = temp;
                    tween.timer.reset();
                }
            }
        }
    }
}

fn update_tween_colors(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut TweenColor)>,
) {
    for (entity, mut tween) in query.iter_mut() {
        tween.timer.tick(time.delta());
        let t = tween.easing.apply(tween.timer.fraction());
        tween.current = lerp_color(tween.start, tween.end, t);

        if tween.timer.just_finished() {
            match tween.on_complete {
                TweenComplete::Remove => {
                    commands.entity(entity).remove::<TweenColor>();
                }
                TweenComplete::Hold => {}
                TweenComplete::Loop => {
                    tween.timer.reset();
                }
                TweenComplete::PingPong => {
                    let temp = tween.start;
                    tween.start = tween.end;
                    tween.end = temp;
                    tween.timer.reset();
                }
            }
        }
    }
}

fn update_pulse_effects(time: Res<Time>, mut query: Query<&mut PulseEffect>) {
    for mut pulse in query.iter_mut() {
        pulse.elapsed += time.delta_secs();
    }
}

fn update_shake_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut ShakeEffect)>,
) {
    for (entity, mut shake) in query.iter_mut() {
        shake.elapsed += time.delta_secs();
        if shake.is_finished() {
            commands.entity(entity).remove::<ShakeEffect>();
        }
    }
}

fn update_flash_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut FlashEffect)>,
) {
    for (entity, mut flash) in query.iter_mut() {
        flash.timer.tick(time.delta());
        
        if flash.timer.just_finished() {
            if flash.flash_in {
                // Switch to fading back
                flash.flash_in = false;
                flash.timer.reset();
            } else {
                // Effect complete
                commands.entity(entity).remove::<FlashEffect>();
            }
        }
    }
}

fn update_glow_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut GlowEffect)>,
) {
    for (entity, mut glow) in query.iter_mut() {
        glow.timer.tick(time.delta());
        if glow.timer.just_finished() && glow.fade_out {
            commands.entity(entity).remove::<GlowEffect>();
        }
    }
}

fn update_animated_values(time: Res<Time>, mut query: Query<&mut AnimatedValue>) {
    for mut anim in query.iter_mut() {
        let target = anim.target as f32;
        let diff = target - anim.current;
        
        if diff.abs() < 0.5 {
            anim.current = target;
        } else {
            // Move towards target, faster when further away
            let speed_multiplier = (diff.abs() / 100.0).max(1.0).min(10.0);
            let delta = diff.signum() * anim.speed * speed_multiplier * time.delta_secs();
            
            if diff.abs() < delta.abs() {
                anim.current = target;
            } else {
                anim.current += delta;
            }
        }
    }
}
