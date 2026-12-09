//! Colors and stroke widths shared by every visualizer.

use waterui_core::{Computed, Environment, IntoSignal, SignalExt as _, impl_constant};
use waterui_graphics::color::{Color, WorkingColor};
use waterui_signal::flatten_signal;

/// Theme configuration shared by every visualizer.
///
/// A theme names the four things a visualizer paints with — a background, the
/// ink its geometry is drawn in, the glow around that ink, and how wide and how
/// strong those two are. Which shape they end up on is the visualizer's
/// business, not the theme's.
#[derive(Debug, Clone)]
pub struct VisualizerTheme {
    /// Background color.
    pub(crate) background: Color,
    /// Color of the drawn geometry.
    pub(crate) line: Color,
    /// Color of the halo around the drawn geometry.
    pub(crate) glow: Color,
    /// Stroke width in points.
    pub(crate) line_width: f32,
    /// Glow intensity, `0.0` to `1.0`.
    pub(crate) glow_intensity: f32,
}

impl_constant!(VisualizerTheme);

impl Default for VisualizerTheme {
    fn default() -> Self {
        Self::cyber()
    }
}

impl VisualizerTheme {
    /// Creates a reusable visualizer theme.
    #[must_use]
    pub fn new(
        background: impl Into<Color>,
        line: impl Into<Color>,
        glow: impl Into<Color>,
        line_width: f32,
        glow_intensity: f32,
    ) -> Self {
        Self {
            background: background.into(),
            line: line.into(),
            glow: glow.into(),
            line_width,
            glow_intensity,
        }
    }

    /// Replaces the background color.
    #[must_use]
    pub fn background(mut self, color: impl Into<Color>) -> Self {
        self.background = color.into();
        self
    }

    /// Replaces the color the geometry is drawn in.
    #[must_use]
    pub fn line(mut self, color: impl Into<Color>) -> Self {
        self.line = color.into();
        self
    }

    /// Replaces the glow color.
    #[must_use]
    pub fn glow_color(mut self, color: impl Into<Color>) -> Self {
        self.glow = color.into();
        self
    }

    /// Replaces the stroke width in points.
    #[must_use]
    pub const fn line_width(mut self, width: f32) -> Self {
        self.line_width = width;
        self
    }

    /// Replaces the glow intensity.
    #[must_use]
    pub const fn glow(mut self, intensity: f32) -> Self {
        self.glow_intensity = intensity;
        self
    }

    /// Cyberpunk-style theme with cyan glow.
    #[must_use]
    pub fn cyber() -> Self {
        Self::new(
            Color::srgb_f32(0.05, 0.05, 0.1),
            Color::srgb_f32(0.0, 1.0, 0.8),
            Color::srgb_f32(0.0, 0.8, 1.0),
            2.0,
            0.6,
        )
    }

    /// Voice recorder style with red bars.
    #[must_use]
    pub fn recorder() -> Self {
        Self::new(
            Color::srgb_f32(0.05, 0.05, 0.05),
            Color::srgb_f32(1.0, 0.2, 0.2),
            Color::srgb_f32(1.0, 0.1, 0.1),
            3.0,
            0.3,
        )
    }

    /// Minimal green oscilloscope.
    #[must_use]
    pub fn oscilloscope() -> Self {
        Self::new(
            Color::srgb_f32(0.0, 0.02, 0.0),
            Color::srgb_f32(0.0, 1.0, 0.0),
            Color::srgb_f32(0.0, 0.8, 0.0),
            1.5,
            0.5,
        )
    }
}

/// Per-view overrides of the theme; `None` keeps whatever the theme says.
#[derive(Debug, Clone, Default)]
pub struct StyleOverrides {
    pub background: Option<Computed<Color>>,
    pub line: Option<Computed<Color>>,
    pub glow: Option<Computed<Color>>,
    pub line_width: Option<Computed<f32>>,
    pub glow_intensity: Option<Computed<f32>>,
}

/// A visualizer's style, resolved against an environment and still reactive.
///
/// Every field stays a signal for the canvas's lifetime. The canvas binds each
/// one as a live operand of the command that paints with it, so a theme or
/// color change updates that operand in place without the view being rebuilt
/// or the canvas recorded again.
#[derive(Debug, Clone)]
pub struct Style {
    background: Computed<WorkingColor>,
    line: Computed<WorkingColor>,
    glow: Computed<WorkingColor>,
    line_width: Computed<f32>,
    glow_intensity: Computed<f32>,
}

impl Style {
    /// Resolves `theme` against `env`, with `overrides` taking precedence.
    pub fn new(
        theme: &Computed<VisualizerTheme>,
        overrides: StyleOverrides,
        env: &Environment,
    ) -> Self {
        let background = overrides
            .background
            .unwrap_or_else(|| theme.map(|theme| theme.background).computed());
        let line = overrides
            .line
            .unwrap_or_else(|| theme.map(|theme| theme.line).computed());
        let glow = overrides
            .glow
            .unwrap_or_else(|| theme.map(|theme| theme.glow).computed());
        Self {
            background: resolve_color(background, env),
            line: resolve_color(line, env),
            glow: resolve_color(glow, env),
            line_width: overrides
                .line_width
                .unwrap_or_else(|| theme.map(|theme| theme.line_width).computed()),
            glow_intensity: overrides
                .glow_intensity
                .unwrap_or_else(|| theme.map(|theme| theme.glow_intensity).computed()),
        }
    }

    /// The background color.
    pub const fn background(&self) -> &Computed<WorkingColor> {
        &self.background
    }

    /// The color of the drawn geometry.
    pub const fn line(&self) -> &Computed<WorkingColor> {
        &self.line
    }

    /// The color of the halo around the drawn geometry.
    pub const fn glow(&self) -> &Computed<WorkingColor> {
        &self.glow
    }

    /// The stroke width, in points.
    pub const fn line_width(&self) -> &Computed<f32> {
        &self.line_width
    }

    /// The glow intensity, `0.0` for none to `1.0` for full.
    pub const fn glow_intensity(&self) -> &Computed<f32> {
        &self.glow_intensity
    }
}

/// Resolves `color` against `env`, keeping the result reactive.
fn resolve_color(color: impl IntoSignal<Color>, env: &Environment) -> Computed<WorkingColor> {
    let env = env.clone();
    flatten_signal(color.into_signal().map(move |color| color.resolve(&env)))
}

/// Emits the style builder methods every visualizer view shares.
///
/// `ink` names what the visualizer draws, so each view's documentation talks
/// about its own geometry while the methods behind them stay one definition.
macro_rules! style_methods {
    (ink = $ink:literal) => {
        /// Sets the visual theme.
        pub fn theme(mut self, theme: impl IntoSignal<VisualizerTheme>) -> Self {
            self.theme = theme.into_signal().computed();
            self
        }

        /// Sets the sensitivity, the multiplier applied to the analyzed level.
        pub fn sensitivity(mut self, sensitivity: impl IntoSignal<f64>) -> Self {
            self.sensitivity = sensitivity.into_signal().computed();
            self
        }

        /// Sets the background color.
        pub fn bg_color(mut self, color: impl IntoSignal<Color>) -> Self {
            self.style.background = Some(color.into_signal().computed());
            self
        }

        #[doc = concat!("Sets the color of ", $ink, ".")]
        pub fn line_color(mut self, color: impl IntoSignal<Color>) -> Self {
            self.style.line = Some(color.into_signal().computed());
            self
        }

        #[doc = concat!("Sets the color of the glow around ", $ink, ".")]
        pub fn glow_color(mut self, color: impl IntoSignal<Color>) -> Self {
            self.style.glow = Some(color.into_signal().computed());
            self
        }

        #[doc = concat!("Sets the stroke width of ", $ink, ", in points.")]
        pub fn line_width(mut self, width: impl IntoSignalF32 + 'static) -> Self {
            self.style.line_width = Some(width.into_signal_f32().computed());
            self
        }

        /// Sets the glow intensity, from `0.0` for none to `1.0` for full.
        pub fn glow(mut self, intensity: impl IntoSignalF32 + 'static) -> Self {
            self.style.glow_intensity = Some(intensity.into_signal_f32().computed());
            self
        }
    };
}

pub(crate) use style_methods;
