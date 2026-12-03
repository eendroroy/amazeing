// ── Torch ─────────────────────────────────────────────────────────────────────

/// Radius of the torch-light effect in grid-cell units.
pub(crate) const LIGHT_RADIUS: f32 = 15.0;
/// Minimum brightness for cells far from the torch frontier (0 = black, 1 = full brightness).
pub(crate) const LIGHT_AMBIENT: f32 = 0.62;

// ── Fish-eye ──────────────────────────────────────────────────────────────────

/// Radius of the fish-eye zoom effect in grid-cell units.
pub(crate) const FISHEYE_RADIUS: f32 = 5.0;
/// Zoom strength of the fish-eye zoom effect (fraction of cell size pushed outward at peak).
pub(crate) const ZOOM_STRENGTH: f32 = 0.16;

// ── Glow ──────────────────────────────────────────────────────────────────────

/// Radius of the glow colour-bleed effect in grid-cell units.
pub(crate) const COLOR_SOURCE_RADIUS: f32 = 3.0;
/// Maximum glow blend weight at the peak cell (0 = no tint, 1 = solid source colour).
pub(crate) const COLOR_SOURCE_PEAK: f32 = 0.38;

// ── Shockwave Pulse ───────────────────────────────────────────────────────────

/// Decay radius of the shockwave-pulse distortion effect in grid-cell units.
pub(crate) const SHOCKWAVE_RADIUS: f32 = 10.0;
/// Maximum pixel-space radial displacement at the wave crest.
pub(crate) const SHOCKWAVE_AMPLITUDE: f32 = 2.0;
/// Spatial frequency of the shockwave ripple (higher = more rings per cell).
pub(crate) const SHOCKWAVE_FREQUENCY: f32 = 0.58;
/// Speed at which the shockwave phase advances per second.
pub(crate) const SHOCKWAVE_SPEED: f32 = 3.2;

// ── Gravity Well ──────────────────────────────────────────────────────────────

/// Radius of the gravity-well inward-pull effect in grid-cell units.
pub(crate) const GRAVITY_WELL_RADIUS: f32 = 5.0;
/// Inward pull strength of the gravity-well effect (fraction of cell size pulled inward at peak).
pub(crate) const GRAVITY_WELL_STRENGTH: f32 = 0.10;

// ── Chromatic Wave ────────────────────────────────────────────────────────────

/// Decay radius of the chromatic-wave brightness-ring effect in grid-cell units.
pub(crate) const CHROMATIC_WAVE_RADIUS: f32 = 10.0;
/// Peak brightness modulation amplitude (0 = no wave, 1 = ±100 % luminance swing).
pub(crate) const CHROMATIC_WAVE_AMPLITUDE: f32 = 0.18;
/// Spatial frequency of the chromatic-wave rings (higher = more rings per cell).
pub(crate) const CHROMATIC_WAVE_FREQUENCY: f32 = 0.58;
/// Speed at which the chromatic-wave phase advances per second.
pub(crate) const CHROMATIC_WAVE_SPEED: f32 = 3.2;

const DEFORMATION_SCALE_MIN: f32 = 0.90;
const DEFORMATION_SCALE_MAX: f32 = 1.10;

#[inline]
pub(crate) fn smooth_falloff(distance: f32, radius: f32) -> f32 {
    let t = (distance / radius).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

pub(crate) fn geometry_deformation(
    distance: f32,
    elapsed_secs: f32,
    fisheye: bool,
    gravity_well: bool,
    shockwave: bool,
) -> (f32, f32) {
    let mut scale = 1.0;
    if fisheye {
        let falloff = smooth_falloff(distance, FISHEYE_RADIUS);
        scale += ZOOM_STRENGTH * falloff;
    }
    if gravity_well {
        let falloff = smooth_falloff(distance, GRAVITY_WELL_RADIUS);
        scale -= GRAVITY_WELL_STRENGTH * falloff;
    }
    scale = scale.clamp(DEFORMATION_SCALE_MIN, DEFORMATION_SCALE_MAX);

    let ripple = if shockwave {
        let envelope = (-distance / SHOCKWAVE_RADIUS).exp();
        let phase = distance * SHOCKWAVE_FREQUENCY - elapsed_secs * SHOCKWAVE_SPEED;
        (phase.sin() * SHOCKWAVE_AMPLITUDE * envelope).clamp(-SHOCKWAVE_AMPLITUDE, SHOCKWAVE_AMPLITUDE)
    } else {
        0.0
    };

    (scale, ripple)
}

pub(crate) fn color_effect(
    base: [u8; 4],
    source: [u8; 3],
    distance: f32,
    elapsed_secs: f32,
    torch: bool,
    glow: bool,
    chromatic_wave: bool,
) -> [u8; 4] {
    let tint = if glow {
        COLOR_SOURCE_PEAK * smooth_falloff(distance, COLOR_SOURCE_RADIUS)
    } else {
        0.0
    };
    let brightness = if torch {
        LIGHT_AMBIENT + (1.0 - LIGHT_AMBIENT) * smooth_falloff(distance, LIGHT_RADIUS)
    } else {
        1.0
    };
    let wave = if chromatic_wave {
        let envelope = smooth_falloff(distance, CHROMATIC_WAVE_RADIUS);
        let phase = distance * CHROMATIC_WAVE_FREQUENCY - elapsed_secs * CHROMATIC_WAVE_SPEED;
        1.0 + CHROMATIC_WAVE_AMPLITUDE * phase.sin() * envelope
    } else {
        1.0
    };
    let factor = brightness * wave;
    [
        ((base[0] as f32 * (1.0 - tint) + source[0] as f32 * tint) * factor).clamp(0.0, 255.0) as u8,
        ((base[1] as f32 * (1.0 - tint) + source[1] as f32 * tint) * factor).clamp(0.0, 255.0) as u8,
        ((base[2] as f32 * (1.0 - tint) + source[2] as f32 * tint) * factor).clamp(0.0, 255.0) as u8,
        base[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_effects_compose_and_stay_bounded() {
        let combined = geometry_deformation(0.0, 0.5, true, true, true);
        assert_eq!(combined.0, 1.0 + ZOOM_STRENGTH - GRAVITY_WELL_STRENGTH);
        assert!(combined.1.abs() <= SHOCKWAVE_AMPLITUDE);

        for distance in [0.0, 1.0, 5.0, 10.0, 100.0] {
            for elapsed in [0.0, 1.0, 10.0] {
                let (scale, ripple) = geometry_deformation(distance, elapsed, true, true, true);
                assert!((DEFORMATION_SCALE_MIN..=DEFORMATION_SCALE_MAX).contains(&scale));
                assert!(ripple.abs() <= SHOCKWAVE_AMPLITUDE);
            }
        }
    }

    #[test]
    fn geometry_effects_are_stable_from_frame_to_frame() {
        let first = geometry_deformation(2.5, 1.25, true, false, true);
        let second = geometry_deformation(2.5, 1.25, true, false, true);
        assert_eq!(first, second);
        assert_eq!(geometry_deformation(0.0, 0.0, false, false, false), (1.0, 0.0));
    }

    #[test]
    fn smooth_falloff_has_flat_ends() {
        assert_eq!(smooth_falloff(0.0, 5.0), 1.0);
        assert_eq!(smooth_falloff(5.0, 5.0), 0.0);
        assert_eq!(smooth_falloff(10.0, 5.0), 0.0);
    }

    #[test]
    fn color_effects_preserve_base_when_disabled_and_alpha_when_enabled() {
        let base = [80, 120, 200, 255];
        let source = [255, 220, 160];
        assert_eq!(color_effect(base, source, 2.0, 0.0, false, false, false), base);

        let tinted = color_effect(base, source, 0.0, 0.5, false, true, false);
        assert_eq!(
            tinted[0],
            (base[0] as f32 * (1.0 - COLOR_SOURCE_PEAK) + source[0] as f32 * COLOR_SOURCE_PEAK) as u8
        );
        assert_eq!(tinted[3], base[3]);

        assert_eq!(color_effect(base, source, CHROMATIC_WAVE_RADIUS, 0.5, false, false, true), base);
    }
}
