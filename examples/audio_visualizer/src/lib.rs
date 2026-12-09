//! Audio Visualizer Example - Real-time waveform visualization
//!
//! This example demonstrates:
//! - `Waveform` component for real-time audio visualization
//! - GPU-accelerated rendering using microphone input
//! - Theme switching between cyber, recorder, and oscilloscope styles
//! - Interactive sensitivity control
//!
//! The visualizer captures audio from the device microphone and renders
//! a stylized waveform display with customizable visual effects.

use waterkit_permission::{Permission, PermissionStatus, check, request};
use waterui::app::{App, Windows};
use waterui::color::Srgb;
use waterui::graphics::color::Color;
use waterui::prelude::slider::slider;
use waterui::prelude::*;
use waterui::preview;
use waterui::reactive::binding;
use waterui::shape::{Rectangle, ShapeExt};
use waterui_visualizer::{
    AudioCapture, RadialSpectrum, SAMPLES_COUNT, Samples, SpectrumBars, VisualizerTheme, Waveform,
};

#[preview]
pub fn demo() -> impl View {
    let permission_granted = Binding::container(false);
    let permission_status = Binding::container(Str::from_static(
        "Microphone access is required to start the live waveform.",
    ));
    let prompt_granted = permission_granted.clone();
    let prompt_status = permission_status.clone();

    Dynamic::watch(permission_granted, move |granted| {
        if granted {
            AnyView::new(visualizer())
        } else {
            AnyView::new(microphone_permission_prompt(
                prompt_granted.clone(),
                prompt_status.clone(),
            ))
        }
    })
}

fn microphone_permission_prompt(
    permission_granted: Binding<bool>,
    permission_status: Binding<Str>,
) -> impl View {
    zstack((
        Rectangle.fill(Srgb::BLACK),
        vstack((
            text("WaterUI Audio Visualizer")
                .title()
                .bold(true)
                .foreground(Srgb::WHITE),
            text!("{permission_status}").foreground(Srgb::WHITE),
            button("Enable Microphone")
                .action_async(
                    |State(granted): State<Binding<bool>>,
                     State(status): State<Binding<Str>>| async move {
                        if check(Permission::Microphone).await == PermissionStatus::Granted {
                            granted.set(true);
                            return;
                        }
                        match request(Permission::Microphone).await {
                            Ok(PermissionStatus::Granted) => granted.set(true),
                            Ok(_) => status.set(Str::from_static(
                                "Approve the system permission dialog, then tap Enable Microphone again.",
                            )),
                            Err(error) => {
                                status.set(
                                    format!("Microphone permission request failed: {error}").into(),
                                );
                            }
                        }
                    },
                )
                .state(&permission_granted)
                .state(&permission_status),
        ))
        .spacing(16.0)
        .padding_with(24.0),
    ))
    .ignore_safe_area(EdgeSet::ALL)
}

fn visualizer() -> impl View {
    // State for theme (directly as Binding<VisualizerTheme>)
    let theme = binding(VisualizerTheme::cyber());

    // State for theme index (for the label display)
    let theme_index = Binding::container(0_usize);

    // State for sensitivity
    let sensitivity = Binding::container(1.2_f64);

    // Waveform visualizer with reactive bindings
    let capture = AudioCapture::new();
    let waveform = Waveform::new(capture)
        .theme(theme.clone())
        .sensitivity(sensitivity.clone());

    // Mode text from theme index
    let mode_text = theme_index.clone().map(|idx| match idx {
        0 => "Waveform Mode: Cyber",
        1 => "Waveform Mode: Recorder",
        2 => "Waveform Mode: Oscilloscope",
        _ => "Waveform Mode",
    });

    // Controls overlay at bottom
    let controls_overlay = vstack((
        spacer(),
        // Bottom control panel
        vstack((
            text("WaterUI Audio Visualizer")
                .bold(true)
                .foreground(Srgb::WHITE),
            spacer_min(16.0),
            text("Theme").foreground(Srgb::WHITE),
            hstack((
                button("Cyber")
                    .action(
                        |State(t): State<Binding<VisualizerTheme>>,
                         State(i): State<Binding<usize>>| {
                            t.set(VisualizerTheme::cyber());
                            i.set(0);
                        },
                    )
                    .state(&theme)
                    .state(&theme_index),
                button("Recorder")
                    .action(
                        |State(t): State<Binding<VisualizerTheme>>,
                         State(i): State<Binding<usize>>| {
                            t.set(VisualizerTheme::recorder());
                            i.set(1);
                        },
                    )
                    .state(&theme)
                    .state(&theme_index),
                button("Oscilloscope")
                    .action(
                        |State(t): State<Binding<VisualizerTheme>>,
                         State(i): State<Binding<usize>>| {
                            t.set(VisualizerTheme::oscilloscope());
                            i.set(2);
                        },
                    )
                    .state(&theme)
                    .state(&theme_index),
            ))
            .spacing(12.0),
            spacer_min(16.0),
            text("Sensitivity").foreground(Srgb::WHITE),
            slider("Sensitivity", &sensitivity)
                .range(0.5..=3.0)
                .hide_label(),
            spacer_min(8.0),
            text!("{mode_text}").foreground(Srgb::WHITE),
        ))
        .padding_with(EdgeInsets::all(24.0))
        .background(Srgb::BLACK.with_opacity(0.7)),
    ));

    // Stack waveform with controls overlay
    zstack((waveform, controls_overlay)).ignore_safe_area(EdgeSet::ALL)
}

pub fn app(mut env: Environment) -> App<impl Windows> {
    env.install(Theme::new().color_scheme(ColorScheme::Dark));
    App::new(env).window(Window::new("", demo))
}

fn synthetic_sweep(len: usize, start: f64, end: f64) -> Samples {
    let last = (len - 1) as f64;
    (0..len)
        .map(|index| {
            let position = index as f64 / last;
            let cycles = start.mul_add(position, (end - start) * position * position / 2.0);
            (core::f64::consts::TAU * cycles).sin() as f32
        })
        .collect::<Vec<f32>>()
        .into()
}

fn synthetic_spectrum_signal() -> Samples {
    let tones = [
        (3.0, 0.50),
        (11.0, 0.30),
        (37.0, 0.18),
        (96.0, 0.10),
        (240.0, 0.05),
    ];
    let last = (SAMPLES_COUNT - 1) as f64;
    (0..SAMPLES_COUNT)
        .map(|index| {
            let position = index as f64 / last;
            let value: f64 = tones
                .iter()
                .map(|(cycles, gain)| gain * (core::f64::consts::TAU * cycles * position).sin())
                .sum();
            value.clamp(-1.0, 1.0) as f32
        })
        .collect::<Vec<f32>>()
        .into()
}

#[preview(width = 480, height = 240)]
fn waveform_oscilloscope_preview() -> impl View {
    Waveform::new(Computed::constant(synthetic_sweep(
        SAMPLES_COUNT,
        2.0,
        24.0,
    )))
    .theme(VisualizerTheme::oscilloscope())
    .line_width(2.0)
}

#[preview(width = 480, height = 240)]
fn waveform_cyber_preview() -> impl View {
    Waveform::new(Computed::constant(synthetic_sweep(
        SAMPLES_COUNT,
        2.0,
        24.0,
    )))
    .theme(VisualizerTheme::cyber())
    .sensitivity(1.2)
}

#[preview(width = 480, height = 240)]
fn waveform_recorder_preview() -> impl View {
    Waveform::new(Computed::constant(synthetic_sweep(
        SAMPLES_COUNT,
        2.0,
        24.0,
    )))
    .theme(VisualizerTheme::recorder())
    .sensitivity(1.2)
}

#[preview(width = 480, height = 240)]
fn spectrum_bars_preview() -> impl View {
    SpectrumBars::new(Computed::constant(synthetic_spectrum_signal())).bands(24)
}

#[preview(width = 360, height = 360)]
fn radial_spectrum_preview() -> impl View {
    RadialSpectrum::new(Computed::constant(synthetic_spectrum_signal()))
        .bands(48)
        .inner_radius(0.4)
        .line_color(Color::from(Srgb::new(1.0, 0.45, 0.15)))
        .glow_color(Color::from(Srgb::new(1.0, 0.2, 0.0)))
        .glow(0.9)
        .line_width(3.0)
}
